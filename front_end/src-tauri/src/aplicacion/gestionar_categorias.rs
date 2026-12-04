use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::aplicacion::proyeccion_categorias::{categoria_esta_en_uso, proyectar_categorias};
use crate::aplicacion::puertos::{ErrorRepositorio, GeneradorId, Reloj, RepositorioLibro};
use crate::dominio::categoria::{
    esta_archivada, grupos_hermanas_duplicadas, validar_eliminacion, validar_nombre_hermana,
    Categoria, TipoCategoria,
};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::{
    DatosCategoriaArchivada, DatosCategoriaCreada, DatosCategoriaEliminada,
    DatosCategoriaRenombrada, EventoLibro,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaCrearSubcategoria {
    pub id_padre: String,
    pub nombre: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaRenombrarCategoria {
    pub id_categoria: String,
    pub nuevo_nombre: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaArchivarCategoria {
    pub id_categoria: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaEliminarCategoria {
    pub id_categoria: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoriaNodoDto {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub id_padre: Option<String>,
    pub archivada: bool,
    pub archivada_efectiva: bool,
    pub en_conflicto_duplicado: bool,
    pub subcategorias: Vec<CategoriaNodoDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArbolCategoriasDto {
    pub categorias: Vec<CategoriaNodoDto>,
    pub grupos_hermanas_duplicadas: Vec<Vec<String>>,
}

#[derive(Debug)]
pub enum ErrorGestionCategoria {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorGestionCategoria {
    fn from(e: ErrorDominio) -> Self {
        Self::Validacion(e)
    }
}

impl From<ErrorRepositorio> for ErrorGestionCategoria {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Repositorio(e)
    }
}

pub fn listar_categorias_arbol(
    repo: &dyn RepositorioLibro,
) -> Result<ArbolCategoriasDto, ErrorGestionCategoria> {
    let eventos = repo.listar_eventos()?;
    let categorias = proyectar_categorias(&eventos);
    let grupos_duplicados = grupos_hermanas_duplicadas(&categorias);
    let ids_duplicados: HashSet<String> = grupos_duplicados.iter().flatten().cloned().collect();

    let mut nodos_raiz = Vec::new();
    for raiz in categorias.iter().filter(|c| c.id_padre.is_none()) {
        let subcategorias = categorias
            .iter()
            .filter(|sub| sub.id_padre.as_deref() == Some(raiz.id.as_str()))
            .map(|sub| CategoriaNodoDto {
                id: sub.id.clone(),
                nombre: sub.nombre.clone(),
                tipo: sub.tipo,
                id_padre: sub.id_padre.clone(),
                archivada: sub.archivada,
                archivada_efectiva: esta_archivada(sub, &categorias),
                en_conflicto_duplicado: ids_duplicados.contains(&sub.id),
                subcategorias: Vec::new(),
            })
            .collect();

        nodos_raiz.push(CategoriaNodoDto {
            id: raiz.id.clone(),
            nombre: raiz.nombre.clone(),
            tipo: raiz.tipo,
            id_padre: None,
            archivada: raiz.archivada,
            archivada_efectiva: raiz.archivada,
            en_conflicto_duplicado: ids_duplicados.contains(&raiz.id),
            subcategorias,
        });
    }

    Ok(ArbolCategoriasDto {
        categorias: nodos_raiz,
        grupos_hermanas_duplicadas: grupos_duplicados,
    })
}

pub fn crear_subcategoria(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaCrearSubcategoria,
) -> Result<Categoria, ErrorGestionCategoria> {
    let eventos = repo.listar_eventos()?;
    let existentes = proyectar_categorias(&eventos);

    let padre = existentes
        .iter()
        .find(|c| c.id == entrada.id_padre.trim())
        .cloned()
        .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría padre no existe."))?;

    let id_subcategoria = ids.nuevo_id();
    let subcategoria =
        Categoria::nueva_subcategoria(id_subcategoria, &entrada.nombre, &padre, &existentes)?;

    let id_evento = ids.nuevo_id();
    let dispositivo = repo.dispositivo_id()?;
    let evento = EventoLibro::nuevo_categoria_creada(
        id_evento,
        reloj.ahora(),
        dispositivo,
        DatosCategoriaCreada {
            id_categoria: subcategoria.id.clone(),
            nombre: subcategoria.nombre.clone(),
            tipo: subcategoria.tipo,
            id_padre: subcategoria.id_padre.clone(),
        },
    );

    repo.guardar(evento)?;
    Ok(subcategoria)
}

pub fn renombrar_categoria(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaRenombrarCategoria,
) -> Result<Categoria, ErrorGestionCategoria> {
    let eventos = repo.listar_eventos()?;
    let existentes = proyectar_categorias(&eventos);

    let indice = existentes
        .iter()
        .position(|c| c.id == entrada.id_categoria.trim())
        .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría indicada no existe."))?;

    let actual = &existentes[indice];
    let nuevo_nombre = entrada.nuevo_nombre.trim().to_string();
    if nuevo_nombre.is_empty() {
        return Err(ErrorDominio::categoria_invalida(
            "El nombre de la categoría no puede estar vacío.",
        )
        .into());
    }

    let otras: Vec<Categoria> = existentes
        .iter()
        .filter(|c| c.id != actual.id)
        .cloned()
        .collect();
    validar_nombre_hermana(&nuevo_nombre, actual.tipo, actual.id_padre.as_deref(), &otras)?;

    let mut actualizada = actual.clone();
    actualizada.nombre = nuevo_nombre.clone();

    let id_evento = ids.nuevo_id();
    let dispositivo = repo.dispositivo_id()?;
    let evento = EventoLibro::nuevo_categoria_renombrada(
        id_evento,
        reloj.ahora(),
        dispositivo,
        DatosCategoriaRenombrada {
            id_categoria: actual.id.clone(),
            nombre_nuevo: nuevo_nombre,
        },
    );

    repo.guardar(evento)?;
    Ok(actualizada)
}

pub fn archivar_categoria(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaArchivarCategoria,
) -> Result<(), ErrorGestionCategoria> {
    let eventos = repo.listar_eventos()?;
    let existentes = proyectar_categorias(&eventos);

    let cat = existentes
        .iter()
        .find(|c| c.id == entrada.id_categoria.trim())
        .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría indicada no existe."))?;

    if cat.archivada {
        return Ok(());
    }

    let id_evento = ids.nuevo_id();
    let dispositivo = repo.dispositivo_id()?;
    let evento = EventoLibro::nuevo_categoria_archivada(
        id_evento,
        reloj.ahora(),
        dispositivo,
        DatosCategoriaArchivada {
            id_categoria: cat.id.clone(),
        },
    );

    repo.guardar(evento)?;
    Ok(())
}

pub fn eliminar_categoria(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaEliminarCategoria,
) -> Result<(), ErrorGestionCategoria> {
    let eventos = repo.listar_eventos()?;
    let existentes = proyectar_categorias(&eventos);

    let cat = existentes
        .iter()
        .find(|c| c.id == entrada.id_categoria.trim())
        .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría indicada no existe."))?
        .clone();

    let en_uso = categoria_esta_en_uso(&cat.id, &existentes, &eventos);
    validar_eliminacion(&cat, en_uso)?;

    let dispositivo = repo.dispositivo_id()?;
    let ahora = reloj.ahora();

    // Si tenía subcategorías sin movimientos ni presupuesto, eliminarlas también para no dejar huérfanas.
    for hija in existentes
        .iter()
        .filter(|c| c.id_padre.as_deref() == Some(cat.id.as_str()))
    {
        let id_ev_hija = ids.nuevo_id();
        repo.guardar(EventoLibro::nuevo_categoria_eliminada(
            id_ev_hija,
            ahora,
            dispositivo.clone(),
            DatosCategoriaEliminada {
                id_categoria: hija.id.clone(),
            },
        ))?;
    }

    let id_evento = ids.nuevo_id();
    repo.guardar(EventoLibro::nuevo_categoria_eliminada(
        id_evento,
        ahora,
        dispositivo,
        DatosCategoriaEliminada {
            id_categoria: cat.id,
        },
    ))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aplicacion::registrar_movimiento::{
        registrar_movimiento, EntradaRegistrarMovimiento,
    };
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::{DatosCuentaCreada, DatosPresupuestoDefinido};
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{DateTime, NaiveDate, TimeZone, Utc};
    use rust_decimal::Decimal;

    struct RelojFijo;
    impl Reloj for RelojFijo {
        fn ahora(&self) -> DateTime<Utc> {
            Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).single().unwrap()
        }
    }

    struct IdsSecuenciales {
        contador: u32,
    }
    impl GeneradorId for IdsSecuenciales {
        fn nuevo_id(&mut self) -> String {
            self.contador += 1;
            format!("id-{}", self.contador)
        }
    }

    fn setup() -> (RepositorioLibroEnMemoria, IdsSecuenciales) {
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-1",
            RelojFijo.ahora(),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-1".to_string(),
                nombre: "Efectivo".to_string(),
                tipo: TipoCuenta::Efectivo,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(100000, 2), CodigoMoneda::USD),
            },
        ))
        .unwrap();
        (repo, IdsSecuenciales { contador: 0 })
    }

    #[test]
    fn crea_subcategoria_hereda_tipo_y_rechaza_tercer_nivel() {
        let (mut repo, mut ids) = setup();

        let sub = crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "transporte".to_string(),
                nombre: "Gasolina".to_string(),
            },
        )
        .unwrap();
        assert_eq!(sub.tipo, TipoCategoria::Gasto);
        assert_eq!(sub.id_padre.as_deref(), Some("transporte"));

        // Rechaza crear un 3er nivel dentro de una subcategoría
        let err = crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: sub.id.clone(),
                nombre: "Octanaje".to_string(),
            },
        )
        .unwrap_err();
        assert!(matches!(err, ErrorGestionCategoria::Validacion(_)));
    }

    #[test]
    fn permite_mismo_nombre_en_padres_distintos_pero_rechaza_hermanas_duplicadas() {
        let (mut repo, mut ids) = setup();

        crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Propinas".to_string(),
            },
        )
        .unwrap();

        // Mismo nombre bajo otra raíz -> permitido
        crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "transporte".to_string(),
                nombre: "Propinas".to_string(),
            },
        )
        .unwrap();

        // Hermana duplicada insensible a tildes/mayúsculas -> rechazada
        let err = crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "  propínas ".to_string(),
            },
        )
        .unwrap_err();
        assert!(matches!(err, ErrorGestionCategoria::Validacion(_)));
    }

    #[test]
    fn renombra_archiva_y_rechaza_eliminar_con_movimientos_o_presupuesto() {
        let (mut repo, mut ids) = setup();

        let sub = crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Supermercado".to_string(),
            },
        )
        .unwrap();

        let renombrada = renombrar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaRenombrarCategoria {
                id_categoria: sub.id.clone(),
                nuevo_nombre: "Mercado".to_string(),
            },
        )
        .unwrap();
        assert_eq!(renombrada.nombre, "Mercado");

        // Registrar gasto en la subcategoría
        registrar_movimiento(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "25,00".to_string(),
                categoria: sub.id.clone(),
                fecha: "2026-12-01".to_string(),
                descripcion: "Compra".to_string(),
            },
        )
        .unwrap();

        // Intentar eliminar el padre (Alimentación) o la subcategoría -> debe rechazar ofreciendo archivar
        let err_sub = eliminar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaEliminarCategoria {
                id_categoria: sub.id.clone(),
            },
        )
        .unwrap_err();
        let ErrorGestionCategoria::Validacion(e) = err_sub else {
            panic!("Se esperaba error de validación");
        };
        assert!(e.mensaje.contains("archivar"));

        let err_padre = eliminar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaEliminarCategoria {
                id_categoria: "alimentacion".to_string(),
            },
        )
        .unwrap_err();
        assert!(matches!(err_padre, ErrorGestionCategoria::Validacion(_)));

        // Presupuesto en otra categoría sin movimientos también impide eliminarla
        let sub_sin_movs = crear_subcategoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "salud".to_string(),
                nombre: "Odontología".to_string(),
            },
        )
        .unwrap();
        repo.guardar(EventoLibro::nuevo_presupuesto_definido(
            "evt-pres-1",
            RelojFijo.ahora(),
            "disp-a",
            DatosPresupuestoDefinido {
                id_categoria: sub_sin_movs.id.clone(),
                monto_limite: Monto::new(Decimal::new(100, 0), CodigoMoneda::USD),
                umbral_porcentaje: 80,
                mes_inicio: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
            },
        ))
        .unwrap();
        assert!(eliminar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaEliminarCategoria {
                id_categoria: sub_sin_movs.id.clone(),
            },
        )
        .is_err());

        // Archivar funciona
        archivar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaArchivarCategoria {
                id_categoria: sub.id.clone(),
            },
        )
        .unwrap();
        let arbol = listar_categorias_arbol(&repo).unwrap();
        let alim = arbol
            .categorias
            .iter()
            .find(|c| c.id == "alimentacion")
            .unwrap();
        let nodo_sub = alim.subcategorias.iter().find(|s| s.id == sub.id).unwrap();
        assert!(nodo_sub.archivada);
        assert!(nodo_sub.archivada_efectiva);
    }

    #[test]
    fn detecta_hermanas_duplicadas_tras_sincronizar_y_elimina_no_usadas() {
        let (mut repo, mut ids) = setup();

        // Dos dispositivos crearon offline hermanas con mismo nombre
        repo.guardar(EventoLibro::nuevo_categoria_creada(
            "evt-sync-1",
            RelojFijo.ahora(),
            "disp-a",
            DatosCategoriaCreada {
                id_categoria: "sub-disp-a".to_string(),
                nombre: "Café".to_string(),
                tipo: TipoCategoria::Gasto,
                id_padre: Some("alimentacion".to_string()),
            },
        ))
        .unwrap();
        repo.guardar(EventoLibro::nuevo_categoria_creada(
            "evt-sync-2",
            RelojFijo.ahora(),
            "disp-b",
            DatosCategoriaCreada {
                id_categoria: "sub-disp-b".to_string(),
                nombre: "Cafe".to_string(),
                tipo: TipoCategoria::Gasto,
                id_padre: Some("alimentacion".to_string()),
            },
        ))
        .unwrap();

        let arbol = listar_categorias_arbol(&repo).unwrap();
        assert_eq!(arbol.grupos_hermanas_duplicadas.len(), 1);

        // Se puede eliminar una que no tiene movimientos ni presupuesto
        eliminar_categoria(
            &mut repo,
            &RelojFijo,
            &mut ids,
            EntradaEliminarCategoria {
                id_categoria: "sub-disp-b".to_string(),
            },
        )
        .unwrap();

        let arbol2 = listar_categorias_arbol(&repo).unwrap();
        assert!(arbol2.grupos_hermanas_duplicadas.is_empty());
    }
}
