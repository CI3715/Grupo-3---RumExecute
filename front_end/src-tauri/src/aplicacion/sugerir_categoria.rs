use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::aplicacion::proyeccion_categorias::proyectar_categorias;
use crate::aplicacion::puertos::{ErrorRepositorio, RepositorioLibro};
use crate::dominio::evento::EventoLibro;
use crate::dominio::movimiento::TipoMovimiento;
use crate::dominio::sugerencia::{
    EntradaHistorialSugerencia, IndiceSugerencias, SugerenciaCategoria,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaSugerirCategoria {
    pub texto: String,
}

#[derive(Debug)]
pub enum ErrorSugerirCategoria {
    Repositorio(ErrorRepositorio),
}

impl From<ErrorRepositorio> for ErrorSugerirCategoria {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Repositorio(e)
    }
}

/// Construye el índice de sugerencias en memoria a partir únicamente de los gastos manuales
/// del historial (excluyendo gastos de grupo y categorías archivadas).
pub fn construir_indice_sugerencias(eventos: &[EventoLibro]) -> IndiceSugerencias {
    let categorias = proyectar_categorias(eventos);
    let mut historial = Vec::new();
    let mut ids_vistos = HashSet::new();

    for (orden, evento) in EventoLibro::ordenar_determinista(eventos).into_iter().enumerate() {
        if !ids_vistos.insert(evento.id()) {
            continue;
        }
        if let EventoLibro::MovimientoRegistrado { datos, .. } = evento {
            if datos.tipo == TipoMovimiento::Gasto {
                if let Some(cat) = &datos.categoria {
                    historial.push(EntradaHistorialSugerencia {
                        descripcion: datos.descripcion.clone(),
                        id_categoria: cat.id.clone(),
                        fecha: datos.fecha,
                        orden,
                    });
                }
            }
        }
    }

    IndiceSugerencias::construir(&historial, &categorias)
}

pub fn sugerir_categoria_con_indice(
    indice: &IndiceSugerencias,
    texto: &str,
) -> Option<SugerenciaCategoria> {
    indice.sugerir(texto)
}

pub fn sugerir_categoria(
    repo: &dyn RepositorioLibro,
    entrada: EntradaSugerirCategoria,
) -> Result<Option<SugerenciaCategoria>, ErrorSugerirCategoria> {
    let eventos = repo.listar_eventos()?;
    let indice = construir_indice_sugerencias(&eventos);
    Ok(sugerir_categoria_con_indice(&indice, &entrada.texto))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aplicacion::gestionar_categorias::{
        archivar_categoria, crear_subcategoria, EntradaArchivarCategoria, EntradaCrearSubcategoria,
    };
    use crate::aplicacion::puertos::{GeneradorId, Reloj};
    use crate::aplicacion::registrar_movimiento::{
        registrar_movimiento, EntradaRegistrarMovimiento,
    };
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::{DatosCuentaCreada, DatosGastoDeGrupoAplicado};
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::dominio::sugerencia::OrigenSugerencia;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{DateTime, NaiveDate, TimeZone, Utc};
    use rust_decimal::Decimal;
    use std::time::Instant;

    struct RelojFijo(DateTime<Utc>);
    impl Reloj for RelojFijo {
        fn ahora(&self) -> DateTime<Utc> {
            self.0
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

    #[test]
    fn cascada_completa_historial_palabras_diccionario_archivadas_y_vacio() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).single().unwrap());
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        let mut ids = IdsSecuenciales { contador: 0 };

        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-1",
            reloj.ahora(),
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-1".to_string(),
                nombre: "Efectivo".to_string(),
                tipo: TipoCuenta::Efectivo,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(500000, 2), CodigoMoneda::USD),
            },
        ))
        .unwrap();

        let sub_gasolina = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "transporte".to_string(),
                nombre: "Gasolina".to_string(),
            },
        )
        .unwrap();

        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "25,00".to_string(),
                categoria: "alimentacion".to_string(),
                fecha: "2026-12-01".to_string(),
                descripcion: "Mercado del sábado".to_string(),
            },
        )
        .unwrap();

        // Gasto de grupo no contamina sugerencias
        repo.guardar(
            EventoLibro::nuevo_gasto_de_grupo_aplicado(
                reloj.ahora(),
                "disp-a",
                DatosGastoDeGrupoAplicado {
                    id_evento_servidor: "srv-1".to_string(),
                    id_movimiento: EventoLibro::id_movimiento_gasto_grupo("srv-1"),
                    id_cuenta: "cta-1".to_string(),
                    grupo_id: "grp-1".to_string(),
                    nombre_grupo: "Viaje".to_string(),
                    gasto_id: "g-1".to_string(),
                    concepto: "Regalo para ana".to_string(),
                    monto: Monto::new(Decimal::new(1500, 2), CodigoMoneda::USD),
                    fecha: reloj.ahora(),
                },
            )
            .unwrap(),
        )
        .unwrap();

        // 1. Coincidencia exacta normalizada
        let exact = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "MERCADO DEL SÁBADO".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(exact.id_categoria, "alimentacion");
        assert_eq!(exact.origen, OrigenSugerencia::CoincidenciaExacta);

        // 2. Palabra significativa en común
        let palabra = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "mercado".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(palabra.id_categoria, "alimentacion");
        assert_eq!(palabra.origen, OrigenSugerencia::PalabrasEnComun);

        // 3. Diccionario de fábrica ("farmacia" -> salud, "gasolina" -> subcategoría Gasolina)
        let farmacia = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "Compra en farmacia".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(farmacia.id_categoria, "salud");
        assert_eq!(farmacia.origen, OrigenSugerencia::DiccionarioFabrica);

        let gasolina = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "Llenar tanque gasolina".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(gasolina.id_categoria, sub_gasolina.id);

        // 4. Sin sugerencia -> None (nunca adivina Otros gastos)
        let vacio = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "regalo para ana".to_string(),
            },
        )
        .unwrap();
        assert!(vacio.is_none());

        // Excluir archivadas
        archivar_categoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaArchivarCategoria {
                id_categoria: "salud".to_string(),
            },
        )
        .unwrap();
        assert!(sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "Compra en farmacia".to_string(),
            },
        )
        .unwrap()
        .is_none());
    }

    #[test]
    fn rendimiento_indice_50000_movimientos_menor_a_200_ms() {
        let fecha = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let categorias = crate::dominio::categoria::catalogo_categorias();
        let historial: Vec<EntradaHistorialSugerencia> = (0..50_000)
            .map(|i| EntradaHistorialSugerencia {
                descripcion: format!("Compra comercio numero {}", i % 500),
                id_categoria: "alimentacion".to_string(),
                fecha,
                orden: i,
            })
            .collect();

        let indice = IndiceSugerencias::construir(&historial, &categorias);
        let inicio = Instant::now();
        let sug = sugerir_categoria_con_indice(&indice, "Compra comercio numero 42");
        let duracion = inicio.elapsed();

        assert!(sug.is_some());
        assert!(
            duracion.as_millis() < 200,
            "Se esperaba < 200 ms para 50.000 movimientos, tardó {} ms",
            duracion.as_millis()
        );
    }

    #[test]
    fn aprendizaje_cuando_usuario_corrige_sugerencia_del_diccionario() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 2, 12, 0, 0).single().unwrap());
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        let mut ids = IdsSecuenciales { contador: 0 };

        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-1",
            reloj.ahora(),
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

        // Inicialmente "farmacia" propone "salud" por diccionario de fábrica
        let inicial = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "farmacia".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(inicial.id_categoria, "salud");
        assert_eq!(inicial.origen, OrigenSugerencia::DiccionarioFabrica);

        // El usuario decide cambiar la categoría a "servicios" antes de confirmar el gasto
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-1".to_string(),
                tipo: "gasto".to_string(),
                monto: "10,00".to_string(),
                categoria: "servicios".to_string(),
                fecha: "2026-12-01".to_string(),
                descripcion: "Farmacia".to_string(),
            },
        )
        .unwrap();

        // La próxima vez gana la elección del usuario sobre el diccionario
        let posterior = sugerir_categoria(
            &repo,
            EntradaSugerirCategoria {
                texto: "farmacia".to_string(),
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(posterior.id_categoria, "servicios");
        assert_eq!(posterior.origen, OrigenSugerencia::CoincidenciaExacta);
    }
}
