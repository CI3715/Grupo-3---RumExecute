use chrono::{Datelike, NaiveDate};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::aplicacion::proyeccion_categorias::proyectar_categorias;
use crate::aplicacion::proyeccion_gastos::{
    construir_contexto_conversion, proyectar_gastos_efectivos, sumar_gastos_en_moneda,
    TasaFaltanteDto,
};
use crate::aplicacion::proyeccion_monedas::moneda_base_desde_eventos;
use crate::aplicacion::puertos::{ErrorRepositorio, GeneradorId, Reloj, RepositorioLibro};
use crate::dominio::categoria::{esta_archivada, Categoria};
use crate::dominio::errores::ErrorDominio;
use crate::dominio::evento::{DatosPresupuestoDefinido, DatosPresupuestoEliminado, EventoLibro};
use crate::dominio::monto::Monto;
use crate::dominio::presupuesto::{EstadoPresupuesto, PresupuestoMensual};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaDefinirPresupuesto {
    pub id_categoria: String,
    pub monto_limite: Decimal,
    pub umbral_porcentaje: Option<u8>,
    /// Formato opcional `YYYY-MM` o `YYYY-MM-DD`; si es `None`, aplica desde el mes en curso.
    pub mes_inicio: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaQuitarPresupuesto {
    pub id_categoria: String,
    /// Formato opcional `YYYY-MM` o `YYYY-MM-DD`; si es `None`, quita desde el mes en curso.
    pub mes_inicio: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaConsultarPresupuestosMes {
    /// Formato opcional `YYYY-MM` o `YYYY-MM-DD`; si es `None`, consulta el mes en curso.
    pub mes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumenPresupuestoDto {
    pub id_categoria: String,
    pub nombre_categoria: String,
    pub id_padre: Option<String>,
    pub moneda_base: String,
    pub monto_limite: Decimal,
    pub umbral_porcentaje: u8,
    pub mes_inicio: NaiveDate,
    pub gastado: Option<Decimal>,
    pub porcentaje_consumido: Option<i64>,
    pub estado: Option<EstadoPresupuesto>,
    pub tasas_faltantes: Vec<TasaFaltanteDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAvisoPresupuesto {
    UmbralAlcanzado,
    LimiteExcedido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvisoPresupuestoDto {
    pub id_categoria: String,
    pub nombre_categoria: String,
    pub tipo_aviso: TipoAvisoPresupuesto,
    pub moneda_base: String,
    pub monto_limite: Decimal,
    pub monto_gastado: Decimal,
    pub umbral_porcentaje: u8,
    pub porcentaje_consumido: i64,
    pub monto_excedido: Option<Decimal>,
    pub mensaje: String,
}

#[derive(Debug)]
pub enum ErrorPresupuesto {
    Validacion(ErrorDominio),
    Repositorio(ErrorRepositorio),
}

impl From<ErrorDominio> for ErrorPresupuesto {
    fn from(e: ErrorDominio) -> Self {
        Self::Validacion(e)
    }
}

impl From<ErrorRepositorio> for ErrorPresupuesto {
    fn from(e: ErrorRepositorio) -> Self {
        Self::Repositorio(e)
    }
}

pub(crate) fn parsear_mes(mes_opt: Option<&str>, defecto: NaiveDate) -> Result<NaiveDate, ErrorDominio> {
    match mes_opt.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(NaiveDate::from_ymd_opt(defecto.year(), defecto.month(), 1).unwrap_or(defecto)),
        Some(texto) => {
            if let Ok(fecha) = NaiveDate::parse_from_str(texto, "%Y-%m-%d") {
                return Ok(NaiveDate::from_ymd_opt(fecha.year(), fecha.month(), 1).unwrap_or(fecha));
            }
            let con_dia = format!("{texto}-01");
            let fecha = NaiveDate::parse_from_str(&con_dia, "%Y-%m-%d").map_err(|_| {
                ErrorDominio::new("mes_inicio", "El mes debe tener formato YYYY-MM válido.")
            })?;
            Ok(fecha)
        }
    }
}

pub(crate) fn proyectar_presupuestos_para_mes(
    eventos: &[EventoLibro],
    mes: NaiveDate,
    categorias: &[Categoria],
) -> HashMap<String, PresupuestoMensual> {
    let mut por_categoria: HashMap<String, PresupuestoMensual> = HashMap::new();
    let mut ids_eventos_vistos = HashSet::new();
    let clave_mes = (mes.year(), mes.month());

    for evento in EventoLibro::ordenar_determinista(eventos) {
        if !ids_eventos_vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::PresupuestoDefinido { datos, .. } => {
                if clave_mes >= (datos.mes_inicio.year(), datos.mes_inicio.month()) {
                    let mes_inicio = NaiveDate::from_ymd_opt(
                        datos.mes_inicio.year(),
                        datos.mes_inicio.month(),
                        1,
                    )
                    .unwrap_or(datos.mes_inicio);
                    por_categoria.insert(
                        datos.id_categoria.clone(),
                        PresupuestoMensual {
                            id_categoria: datos.id_categoria.clone(),
                            monto_limite: datos.monto_limite,
                            umbral_porcentaje: datos.umbral_porcentaje,
                            mes_inicio,
                        },
                    );
                }
            }
            EventoLibro::PresupuestoEliminado { datos, .. } => {
                if clave_mes >= (datos.mes_inicio.year(), datos.mes_inicio.month()) {
                    por_categoria.remove(&datos.id_categoria);
                }
            }
            _ => {}
        }
    }

    // Excluir presupuestos sobre categorías eliminadas
    let ids_existentes: HashSet<&str> = categorias.iter().map(|c| c.id.as_str()).collect();
    por_categoria.retain(|id_cat, _| ids_existentes.contains(id_cat.as_str()));
    por_categoria
}

pub fn definir_presupuesto(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaDefinirPresupuesto,
) -> Result<PresupuestoMensual, ErrorPresupuesto> {
    let eventos = repo.listar_eventos()?;
    let categorias = proyectar_categorias(&eventos);
    let ahora = reloj.ahora();
    let mes_inicio = parsear_mes(entrada.mes_inicio.as_deref(), ahora.date_naive())?;

    let categoria = categorias
        .iter()
        .find(|c| c.id == entrada.id_categoria.trim())
        .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría indicada no existe."))?;

    if esta_archivada(categoria, &categorias) {
        return Err(ErrorDominio::categoria_invalida(format!(
            "La categoría '{}' está archivada y no admite presupuestos nuevos.",
            categoria.nombre
        ))
        .into());
    }

    let moneda_base = moneda_base_desde_eventos(&eventos);
    let presupuesto = PresupuestoMensual::nuevo(
        categoria,
        Monto::new(entrada.monto_limite, moneda_base),
        entrada.umbral_porcentaje,
        mes_inicio,
    )?;

    let id_evento = ids.nuevo_id();
    let dispositivo = repo.dispositivo_id()?;
    let evento = EventoLibro::nuevo_presupuesto_definido(
        id_evento,
        ahora,
        dispositivo,
        DatosPresupuestoDefinido {
            id_categoria: presupuesto.id_categoria.clone(),
            monto_limite: presupuesto.monto_limite,
            umbral_porcentaje: presupuesto.umbral_porcentaje,
            mes_inicio: presupuesto.mes_inicio,
        },
    );

    repo.guardar(evento)?;
    Ok(presupuesto)
}

pub fn quitar_presupuesto(
    repo: &mut dyn RepositorioLibro,
    reloj: &dyn Reloj,
    ids: &mut dyn GeneradorId,
    entrada: EntradaQuitarPresupuesto,
) -> Result<(), ErrorPresupuesto> {
    let eventos = repo.listar_eventos()?;
    let categorias = proyectar_categorias(&eventos);
    let ahora = reloj.ahora();
    let mes_inicio = parsear_mes(entrada.mes_inicio.as_deref(), ahora.date_naive())?;

    let id_categoria = entrada.id_categoria.trim();
    if !categorias.iter().any(|c| c.id == id_categoria) {
        return Err(ErrorDominio::categoria_invalida("La categoría indicada no existe.").into());
    }

    let vigentes = proyectar_presupuestos_para_mes(&eventos, mes_inicio, &categorias);
    if !vigentes.contains_key(id_categoria) {
        return Err(ErrorDominio::categoria_invalida(
            "La categoría no tiene un presupuesto activo para ese mes.",
        )
        .into());
    }

    let id_evento = ids.nuevo_id();
    let dispositivo = repo.dispositivo_id()?;
    let evento = EventoLibro::nuevo_presupuesto_eliminado(
        id_evento,
        ahora,
        dispositivo,
        DatosPresupuestoEliminado {
            id_categoria: id_categoria.to_string(),
            mes_inicio,
        },
    );

    repo.guardar(evento)?;
    Ok(())
}

pub(crate) fn ids_cubiertos_por_categoria(
    id_categoria: &str,
    categorias: &[Categoria],
) -> HashSet<String> {
    let mut ids = HashSet::new();
    ids.insert(id_categoria.to_string());
    for c in categorias {
        if c.id_padre.as_deref() == Some(id_categoria) {
            ids.insert(c.id.clone());
        }
    }
    ids
}

pub(crate) fn calcular_porcentaje_redondeado(gastado: Decimal, limite: Decimal) -> i64 {
    if limite <= Decimal::ZERO {
        return 0;
    }
    ((gastado * Decimal::from(100)) / limite)
        .round()
        .to_i64()
        .unwrap_or(0)
}

pub fn consultar_presupuestos_mes(
    repo: &dyn RepositorioLibro,
    reloj: &dyn Reloj,
    entrada: EntradaConsultarPresupuestosMes,
) -> Result<Vec<ResumenPresupuestoDto>, ErrorPresupuesto> {
    let eventos = repo.listar_eventos()?;
    let ahora = reloj.ahora();
    let mes = parsear_mes(entrada.mes.as_deref(), ahora.date_naive())?;
    let categorias = proyectar_categorias(&eventos);
    let presupuestos = proyectar_presupuestos_para_mes(&eventos, mes, &categorias);
    let gastos = proyectar_gastos_efectivos(&eventos);
    let contexto = construir_contexto_conversion(&eventos)?;

    let clave_mes = (mes.year(), mes.month());
    let mut resumenes = Vec::new();

    for presupuesto in presupuestos.into_values() {
        let Some(cat) = categorias.iter().find(|c| c.id == presupuesto.id_categoria) else {
            continue;
        };
        let ids_cubiertos = ids_cubiertos_por_categoria(&presupuesto.id_categoria, &categorias);
        let gastos_mes = gastos.iter().filter(|g| {
            (g.fecha.year(), g.fecha.month()) == clave_mes
                && ids_cubiertos.contains(&g.id_categoria)
        });
        let moneda_limite = presupuesto.monto_limite.moneda;
        let (gastado_opt, tasas_faltantes) =
            sumar_gastos_en_moneda(gastos_mes, moneda_limite, &contexto);
        let (porcentaje_consumido, estado) = match gastado_opt {
            Some(gastado) => (
                Some(calcular_porcentaje_redondeado(
                    gastado,
                    presupuesto.monto_limite.cantidad,
                )),
                presupuesto
                    .evaluar_estado(Monto::new(gastado, moneda_limite))
                    .ok(),
            ),
            None => (None, None),
        };

        resumenes.push(ResumenPresupuestoDto {
            id_categoria: cat.id.clone(),
            nombre_categoria: cat.nombre.clone(),
            id_padre: cat.id_padre.clone(),
            moneda_base: moneda_limite.to_string(),
            monto_limite: presupuesto.monto_limite.cantidad,
            umbral_porcentaje: presupuesto.umbral_porcentaje,
            mes_inicio: presupuesto.mes_inicio,
            gastado: gastado_opt,
            porcentaje_consumido,
            estado,
            tasas_faltantes,
        });
    }

    resumenes.sort_by(|a, b| a.nombre_categoria.cmp(&b.nombre_categoria));
    Ok(resumenes)
}

/// Evalúa si un gasto recién agregado hizo cruzar por primera vez el umbral o el límite
/// de algún presupuesto aplicable (directo sobre su categoría o sobre su categoría padre).
pub fn evaluar_cruces_presupuesto_tras_gasto(
    eventos_antes: &[EventoLibro],
    eventos_despues: &[EventoLibro],
    fecha_gasto: NaiveDate,
    id_categoria_gasto: &str,
) -> Result<Vec<AvisoPresupuestoDto>, ErrorDominio> {
    let categorias = proyectar_categorias(eventos_despues);
    let mes = NaiveDate::from_ymd_opt(fecha_gasto.year(), fecha_gasto.month(), 1)
        .unwrap_or(fecha_gasto);
    let presupuestos = proyectar_presupuestos_para_mes(eventos_despues, mes, &categorias);
    if presupuestos.is_empty() {
        return Ok(Vec::new());
    }

    let mut categorias_objetivo = vec![id_categoria_gasto.to_string()];
    if let Some(cat) = categorias.iter().find(|c| c.id == id_categoria_gasto) {
        if let Some(id_padre) = &cat.id_padre {
            categorias_objetivo.push(id_padre.clone());
        }
    }

    let gastos_antes = proyectar_gastos_efectivos(eventos_antes);
    let gastos_despues = proyectar_gastos_efectivos(eventos_despues);
    let ctx_antes = construir_contexto_conversion(eventos_antes)?;
    let ctx_despues = construir_contexto_conversion(eventos_despues)?;
    let clave_mes = (mes.year(), mes.month());

    let mut avisos = Vec::new();
    for id_cat in categorias_objetivo {
        let Some(presupuesto) = presupuestos.get(&id_cat) else {
            continue;
        };
        let Some(cat) = categorias.iter().find(|c| c.id == id_cat) else {
            continue;
        };

        let ids_cubiertos = ids_cubiertos_por_categoria(&id_cat, &categorias);
        let moneda_limite = presupuesto.monto_limite.moneda;
        let (Some(gastado_antes), _) = sumar_gastos_en_moneda(
            gastos_antes
                .iter()
                .filter(|g| (g.fecha.year(), g.fecha.month()) == clave_mes && ids_cubiertos.contains(&g.id_categoria)),
            moneda_limite,
            &ctx_antes,
        ) else {
            continue;
        };
        let (Some(gastado_despues), _) = sumar_gastos_en_moneda(
            gastos_despues
                .iter()
                .filter(|g| (g.fecha.year(), g.fecha.month()) == clave_mes && ids_cubiertos.contains(&g.id_categoria)),
            moneda_limite,
            &ctx_despues,
        ) else {
            continue;
        };

        let estado_antes = presupuesto.evaluar_estado(Monto::new(gastado_antes, moneda_limite))?;
        let estado_despues = presupuesto.evaluar_estado(Monto::new(gastado_despues, moneda_limite))?;
        let porcentaje =
            calcular_porcentaje_redondeado(gastado_despues, presupuesto.monto_limite.cantidad);

        match (estado_antes, estado_despues) {
            (
                EstadoPresupuesto::EnOrden | EstadoPresupuesto::CercaDelLimite,
                EstadoPresupuesto::Excedido { monto_excedido },
            ) => {
                avisos.push(AvisoPresupuestoDto {
                    id_categoria: cat.id.clone(),
                    nombre_categoria: cat.nombre.clone(),
                    tipo_aviso: TipoAvisoPresupuesto::LimiteExcedido,
                    moneda_base: moneda_limite.to_string(),
                    monto_limite: presupuesto.monto_limite.cantidad,
                    monto_gastado: gastado_despues,
                    umbral_porcentaje: presupuesto.umbral_porcentaje,
                    porcentaje_consumido: porcentaje,
                    monto_excedido: Some(monto_excedido.cantidad),
                    mensaje: format!(
                        "Excediste el presupuesto de '{}' por {} {}.",
                        cat.nombre, monto_excedido.cantidad, moneda_limite
                    ),
                });
            }
            (EstadoPresupuesto::EnOrden, EstadoPresupuesto::CercaDelLimite) => {
                avisos.push(AvisoPresupuestoDto {
                    id_categoria: cat.id.clone(),
                    nombre_categoria: cat.nombre.clone(),
                    tipo_aviso: TipoAvisoPresupuesto::UmbralAlcanzado,
                    moneda_base: moneda_limite.to_string(),
                    monto_limite: presupuesto.monto_limite.cantidad,
                    monto_gastado: gastado_despues,
                    umbral_porcentaje: presupuesto.umbral_porcentaje,
                    porcentaje_consumido: porcentaje,
                    monto_excedido: None,
                    mensaje: format!(
                        "Alcanzaste el {}% de tu presupuesto en '{}'.",
                        porcentaje, cat.nombre
                    ),
                });
            }
            _ => {}
        }
    }

    Ok(avisos)
}

/// Evalúa cruces de umbral o límite producidos entre dos instantáneas de eventos del libro
/// (útil al aplicar lotes de partes de gastos de grupo en sincronización - RF-PRE-03).
pub fn evaluar_cruces_presupuesto_entre_estados(
    eventos_antes: &[EventoLibro],
    eventos_despues: &[EventoLibro],
) -> Result<Vec<AvisoPresupuestoDto>, ErrorDominio> {
    let ids_previos: HashSet<&str> = eventos_antes.iter().map(|e| e.id()).collect();
    let mut meses_afectados: Vec<NaiveDate> = Vec::new();
    let mut categorias_tocadas: HashSet<String> = HashSet::new();

    for ev in eventos_despues {
        if ids_previos.contains(ev.id()) {
            continue;
        }
        match ev {
            EventoLibro::MovimientoRegistrado { datos, .. } => {
                if datos.tipo == crate::dominio::movimiento::TipoMovimiento::Gasto {
                    let mes = NaiveDate::from_ymd_opt(datos.fecha.year(), datos.fecha.month(), 1)
                        .unwrap_or(datos.fecha);
                    if !meses_afectados.contains(&mes) {
                        meses_afectados.push(mes);
                    }
                    let id_cat = datos
                        .categoria
                        .as_ref()
                        .map(|c| c.id.clone())
                        .unwrap_or_else(|| "otros_gastos".to_string());
                    categorias_tocadas.insert(id_cat);
                }
            }
            EventoLibro::GastoDeGrupoAplicado { datos, .. } => {
                let f = datos.fecha.date_naive();
                let mes = NaiveDate::from_ymd_opt(f.year(), f.month(), 1).unwrap_or(f);
                if !meses_afectados.contains(&mes) {
                    meses_afectados.push(mes);
                }
                categorias_tocadas.insert("otros_gastos".to_string());
            }
            _ => {}
        }
    }

    if meses_afectados.is_empty() {
        return Ok(Vec::new());
    }

    let categorias = proyectar_categorias(eventos_despues);
    let mut ids_presupuestos_candidatos = categorias_tocadas.clone();
    for id_cat in &categorias_tocadas {
        if let Some(cat) = categorias.iter().find(|c| &c.id == id_cat) {
            if let Some(id_padre) = &cat.id_padre {
                ids_presupuestos_candidatos.insert(id_padre.clone());
            }
        }
    }

    let gastos_antes = proyectar_gastos_efectivos(eventos_antes);
    let gastos_despues = proyectar_gastos_efectivos(eventos_despues);
    let ctx_antes = construir_contexto_conversion(eventos_antes)?;
    let ctx_despues = construir_contexto_conversion(eventos_despues)?;

    let mut avisos = Vec::new();
    for mes in meses_afectados {
        let presupuestos = proyectar_presupuestos_para_mes(eventos_despues, mes, &categorias);
        let clave_mes = (mes.year(), mes.month());

        for id_cat in &ids_presupuestos_candidatos {
            let Some(presupuesto) = presupuestos.get(id_cat) else {
                continue;
            };
            let Some(cat) = categorias.iter().find(|c| &c.id == id_cat) else {
                continue;
            };

            let ids_cubiertos = ids_cubiertos_por_categoria(id_cat, &categorias);
            let moneda_limite = presupuesto.monto_limite.moneda;
            let (Some(gastado_antes), _) = sumar_gastos_en_moneda(
                gastos_antes.iter().filter(|g| {
                    (g.fecha.year(), g.fecha.month()) == clave_mes
                        && ids_cubiertos.contains(&g.id_categoria)
                }),
                moneda_limite,
                &ctx_antes,
            ) else {
                continue;
            };
            let (Some(gastado_despues), _) = sumar_gastos_en_moneda(
                gastos_despues.iter().filter(|g| {
                    (g.fecha.year(), g.fecha.month()) == clave_mes
                        && ids_cubiertos.contains(&g.id_categoria)
                }),
                moneda_limite,
                &ctx_despues,
            ) else {
                continue;
            };

            let estado_antes =
                presupuesto.evaluar_estado(Monto::new(gastado_antes, moneda_limite))?;
            let estado_despues =
                presupuesto.evaluar_estado(Monto::new(gastado_despues, moneda_limite))?;
            let porcentaje =
                calcular_porcentaje_redondeado(gastado_despues, presupuesto.monto_limite.cantidad);

            match (estado_antes, estado_despues) {
                (
                    EstadoPresupuesto::EnOrden | EstadoPresupuesto::CercaDelLimite,
                    EstadoPresupuesto::Excedido { monto_excedido },
                ) => {
                    avisos.push(AvisoPresupuestoDto {
                        id_categoria: cat.id.clone(),
                        nombre_categoria: cat.nombre.clone(),
                        tipo_aviso: TipoAvisoPresupuesto::LimiteExcedido,
                        moneda_base: moneda_limite.to_string(),
                        monto_limite: presupuesto.monto_limite.cantidad,
                        monto_gastado: gastado_despues,
                        umbral_porcentaje: presupuesto.umbral_porcentaje,
                        porcentaje_consumido: porcentaje,
                        monto_excedido: Some(monto_excedido.cantidad),
                        mensaje: format!(
                            "Excediste el presupuesto de '{}' por {} {}.",
                            cat.nombre, monto_excedido.cantidad, moneda_limite
                        ),
                    });
                }
                (EstadoPresupuesto::EnOrden, EstadoPresupuesto::CercaDelLimite) => {
                    avisos.push(AvisoPresupuestoDto {
                        id_categoria: cat.id.clone(),
                        nombre_categoria: cat.nombre.clone(),
                        tipo_aviso: TipoAvisoPresupuesto::UmbralAlcanzado,
                        moneda_base: moneda_limite.to_string(),
                        monto_limite: presupuesto.monto_limite.cantidad,
                        monto_gastado: gastado_despues,
                        umbral_porcentaje: presupuesto.umbral_porcentaje,
                        porcentaje_consumido: porcentaje,
                        monto_excedido: None,
                        mensaje: format!(
                            "Alcanzaste el {}% de tu presupuesto en '{}'.",
                            porcentaje, cat.nombre
                        ),
                    });
                }
                _ => {}
            }
        }
    }

    Ok(avisos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aplicacion::corregir_movimiento::{corregir_movimiento, EntradaCorregirMovimiento};
    use crate::aplicacion::gestionar_categorias::{crear_subcategoria, EntradaCrearSubcategoria};
    use crate::aplicacion::registrar_movimiento::{
        registrar_movimiento, registrar_movimiento_con_avisos, EntradaRegistrarMovimiento,
    };
    use crate::aplicacion::registrar_tasa::registrar_tasa;
    use crate::aplicacion::dto::RegistrarTasaDto;
    use crate::dominio::cuenta::TipoCuenta;
    use crate::dominio::evento::DatosCuentaCreada;
    use crate::dominio::moneda::CodigoMoneda;
    use crate::dominio::monto::Monto;
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{DateTime, TimeZone, Utc};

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
            format!("id-{:04}", self.contador)
        }
    }

    fn setup_con_cuentas(fecha: DateTime<Utc>) -> (RepositorioLibroEnMemoria, IdsSecuenciales) {
        let mut repo = RepositorioLibroEnMemoria::nuevo();
        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-usd",
            fecha,
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-usd".to_string(),
                nombre: "Efectivo USD".to_string(),
                tipo: TipoCuenta::Efectivo,
                moneda: CodigoMoneda::USD,
                saldo_inicial: Monto::new(Decimal::new(100000, 2), CodigoMoneda::USD),
            },
        ))
        .unwrap();
        repo.guardar(EventoLibro::nuevo_cuenta_creada(
            "evt-cta-ves",
            fecha,
            "disp-a",
            DatosCuentaCreada {
                id_cuenta: "cta-ves".to_string(),
                nombre: "Banco VES".to_string(),
                tipo: TipoCuenta::Banco,
                moneda: CodigoMoneda::VES,
                saldo_inicial: Monto::new(Decimal::new(5000000, 2), CodigoMoneda::VES),
            },
        ))
        .unwrap();
        (repo, IdsSecuenciales { contador: 0 })
    }

    #[test]
    fn subcategorias_suman_al_padre_y_ajustes_se_reflejan_en_avance() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 15, 12, 0, 0).single().unwrap());
        let (mut repo, mut ids) = setup_con_cuentas(reloj.ahora());

        let sub = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "transporte".to_string(),
                nombre: "Gasolina".to_string(),
            },
        )
        .unwrap();

        definir_presupuesto(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "transporte".to_string(),
                monto_limite: Decimal::new(100, 0),
                umbral_porcentaje: Some(80),
                mes_inicio: Some("2026-12".to_string()),
            },
        )
        .unwrap();

        // Gasto directo en Transporte = 30
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "30,00".to_string(),
                categoria: "transporte".to_string(),
                fecha: "2026-12-05".to_string(),
                descripcion: "Peaje".to_string(),
            },
        )
        .unwrap();

        // Gasto en subcategoría Gasolina = 100, luego corregido a 50 -> neto 50
        let mov_sub = registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "100,00".to_string(),
                categoria: sub.id,
                fecha: "2026-12-06".to_string(),
                descripcion: "Gasolina".to_string(),
            },
        )
        .unwrap();
        corregir_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCorregirMovimiento {
                id_movimiento_original: mov_sub.id,
                nuevo_monto: "50,00".to_string(),
                fecha: "2026-12-06".to_string(),
                descripcion: "Corrección gasolina".to_string(),
            },
        )
        .unwrap();

        let resumenes = consultar_presupuestos_mes(
            &repo,
            &reloj,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-12".to_string()),
            },
        )
        .unwrap();
        assert_eq!(resumenes.len(), 1);
        assert_eq!(resumenes[0].gastado, Some(Decimal::new(80, 0)));
        assert_eq!(resumenes[0].porcentaje_consumido, Some(80));
        assert_eq!(resumenes[0].estado, Some(EstadoPresupuesto::CercaDelLimite));
    }

    #[test]
    fn valora_cada_gasto_con_tasa_de_su_fecha_y_reporta_tasa_faltante() {
        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).single().unwrap());
        let (mut repo, mut ids) = setup_con_cuentas(reloj.ahora());

        definir_presupuesto(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "alimentacion".to_string(),
                monto_limite: Decimal::new(100, 0),
                umbral_porcentaje: None,
                mes_inicio: Some("2026-11".to_string()),
            },
        )
        .unwrap();

        // Gasto en VES el 05/11 sin tasa todavía
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-ves".to_string(),
                tipo: "gasto".to_string(),
                monto: "500,00".to_string(),
                categoria: "alimentacion".to_string(),
                fecha: "2026-11-05".to_string(),
                descripcion: "Mercado".to_string(),
            },
        )
        .unwrap();

        let sin_tasa = consultar_presupuestos_mes(
            &repo,
            &reloj,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-11".to_string()),
            },
        )
        .unwrap();
        assert_eq!(sin_tasa[0].gastado, None);
        assert_eq!(sin_tasa[0].porcentaje_consumido, None);
        assert_eq!(sin_tasa[0].tasas_faltantes.len(), 1);
        assert_eq!(sin_tasa[0].tasas_faltantes[0].moneda_origen, "VES");

        // Tasa el 01/11: 1 USD = 50 VES -> 500 VES = 10 USD
        registrar_tasa(
            &mut repo,
            &reloj,
            &mut ids,
            RegistrarTasaDto {
                origen: "USD".to_string(),
                destino: "VES".to_string(),
                valor: "50".to_string(),
                fecha_vigencia: "2026-11-01".to_string(),
                fuente: "BCV".to_string(),
            },
        )
        .unwrap();
        // Tasa posterior el 20/11: 1 USD = 100 VES (no altera el gasto del 05/11!)
        registrar_tasa(
            &mut repo,
            &reloj,
            &mut ids,
            RegistrarTasaDto {
                origen: "USD".to_string(),
                destino: "VES".to_string(),
                valor: "100".to_string(),
                fecha_vigencia: "2026-11-20".to_string(),
                fuente: "BCV".to_string(),
            },
        )
        .unwrap();
        // Nuevo gasto del 22/11 de 1000 VES -> usa tasa 20/11 -> 10 USD
        registrar_movimiento(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-ves".to_string(),
                tipo: "gasto".to_string(),
                monto: "1000,00".to_string(),
                categoria: "alimentacion".to_string(),
                fecha: "2026-11-22".to_string(),
                descripcion: "Mercado 2".to_string(),
            },
        )
        .unwrap();

        let con_tasas = consultar_presupuestos_mes(
            &repo,
            &reloj,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-11".to_string()),
            },
        )
        .unwrap();
        assert_eq!(con_tasas[0].gastado, Some(Decimal::new(2000, 2))); // 10.00 + 10.00
        assert_eq!(con_tasas[0].porcentaje_consumido, Some(20));
        assert!(con_tasas[0].tasas_faltantes.is_empty());
    }

    #[test]
    fn quitar_presupuesto_conserva_meses_pasados_y_avisa_cruce_una_sola_vez() {
        let reloj_nov = RelojFijo(Utc.with_ymd_and_hms(2026, 11, 20, 12, 0, 0).single().unwrap());
        let reloj_dic = RelojFijo(Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0).single().unwrap());
        let (mut repo, mut ids) = setup_con_cuentas(reloj_nov.ahora());

        definir_presupuesto(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "entretenimiento".to_string(),
                monto_limite: Decimal::new(100, 0),
                umbral_porcentaje: Some(80),
                mes_inicio: Some("2026-11".to_string()),
            },
        )
        .unwrap();

        // Quitar desde diciembre -> noviembre sigue existiendo, diciembre no
        quitar_presupuesto(
            &mut repo,
            &reloj_dic,
            &mut ids,
            EntradaQuitarPresupuesto {
                id_categoria: "entretenimiento".to_string(),
                mes_inicio: Some("2026-12".to_string()),
            },
        )
        .unwrap();

        assert_eq!(
            consultar_presupuestos_mes(
                &repo,
                &reloj_nov,
                EntradaConsultarPresupuestosMes {
                    mes: Some("2026-11".to_string()),
                },
            )
            .unwrap()
            .len(),
            1
        );
        assert!(consultar_presupuestos_mes(
            &repo,
            &reloj_dic,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-12".to_string()),
            },
        )
        .unwrap()
        .is_empty());

        // Probar avisos de cruce único en noviembre
        let r1 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "50,00".to_string(),
                categoria: "entretenimiento".to_string(),
                fecha: "2026-11-10".to_string(),
                descripcion: "Cine".to_string(),
            },
        )
        .unwrap();
        assert!(r1.avisos_presupuesto.is_empty());

        // Cruza el 80% -> avisa una vez
        let r2 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "35,00".to_string(),
                categoria: "entretenimiento".to_string(),
                fecha: "2026-11-11".to_string(),
                descripcion: "Concierto".to_string(),
            },
        )
        .unwrap();
        assert_eq!(r2.avisos_presupuesto.len(), 1);
        assert_eq!(
            r2.avisos_presupuesto[0].tipo_aviso,
            TipoAvisoPresupuesto::UmbralAlcanzado
        );

        // Otro gasto sin pasar de 100 -> NO repite aviso de umbral
        let r3 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "10,00".to_string(),
                categoria: "entretenimiento".to_string(),
                fecha: "2026-11-12".to_string(),
                descripcion: "Juego".to_string(),
            },
        )
        .unwrap();
        assert!(r3.avisos_presupuesto.is_empty());

        // Cruza el 100% -> avisa LimiteExcedido una vez
        let r4 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "15,00".to_string(),
                categoria: "entretenimiento".to_string(),
                fecha: "2026-11-13".to_string(),
                descripcion: "Streaming".to_string(),
            },
        )
        .unwrap();
        assert_eq!(r4.avisos_presupuesto.len(), 1);
        assert_eq!(
            r4.avisos_presupuesto[0].tipo_aviso,
            TipoAvisoPresupuesto::LimiteExcedido
        );
        assert_eq!(
            r4.avisos_presupuesto[0].monto_excedido,
            Some(Decimal::new(1000, 2))
        );

        // Sigue gastando ya excedido -> NO repite aviso
        let r5 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj_nov,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "5,00".to_string(),
                categoria: "entretenimiento".to_string(),
                fecha: "2026-11-14".to_string(),
                descripcion: "Extra".to_string(),
            },
        )
        .unwrap();
        assert!(r5.avisos_presupuesto.is_empty());
    }

    #[test]
    fn ejemplo_oficial_seccion_2_2_4_the_budget_flow() {
        use crate::aplicacion::cambiar_moneda_base::cambiar_moneda_base;
        use crate::aplicacion::dto::CambiarMonedaBaseDto;

        let reloj = RelojFijo(Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).single().unwrap());
        let (mut repo, mut ids) = setup_con_cuentas(reloj.ahora());

        // Moneda base VES y tasa 01/11: 1 USD = 887,00 VES
        cambiar_moneda_base(
            &mut repo,
            &reloj,
            &mut ids,
            CambiarMonedaBaseDto {
                nuevo_codigo: "VES".to_string(),
            },
        )
        .unwrap();
        registrar_tasa(
            &mut repo,
            &reloj,
            &mut ids,
            RegistrarTasaDto {
                origen: "USD".to_string(),
                destino: "VES".to_string(),
                valor: "887.00".to_string(),
                fecha_vigencia: "2026-11-01".to_string(),
                fuente: "BCV".to_string(),
            },
        )
        .unwrap();

        // Subcategorías de Alimentación: Mercado, Restaurantes, Delivery
        let sub_mercado = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Mercado".to_string(),
            },
        )
        .unwrap();
        let sub_rest = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Restaurantes".to_string(),
            },
        )
        .unwrap();
        let sub_delivery = crear_subcategoria(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaCrearSubcategoria {
                id_padre: "alimentacion".to_string(),
                nombre: "Delivery".to_string(),
            },
        )
        .unwrap();

        // Límite 60.000,00 Bs para Alimentación en noviembre, umbral 80%
        definir_presupuesto(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaDefinirPresupuesto {
                id_categoria: "alimentacion".to_string(),
                monto_limite: Decimal::new(6000000, 2),
                umbral_porcentaje: Some(80),
                mes_inicio: Some("2026-11".to_string()),
            },
        )
        .unwrap();

        // 03/11 Mercado del sábado: 20.000,00 Bs -> 33%, En orden, sin aviso
        let g1 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-ves".to_string(),
                tipo: "gasto".to_string(),
                monto: "20000,00".to_string(),
                categoria: sub_mercado.id.clone(),
                fecha: "2026-11-03".to_string(),
                descripcion: "Mercado del sábado".to_string(),
            },
        )
        .unwrap();
        assert!(g1.avisos_presupuesto.is_empty());

        // 10/11 Pizza con amigos: $30,00 -> 26.610,00 Bs -> Acumulado 46.610,00 (78%), En orden
        let g2 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-usd".to_string(),
                tipo: "gasto".to_string(),
                monto: "30,00".to_string(),
                categoria: sub_rest.id,
                fecha: "2026-11-10".to_string(),
                descripcion: "Pizza con amigos".to_string(),
            },
        )
        .unwrap();
        assert!(g2.avisos_presupuesto.is_empty());
        let p_10 = consultar_presupuestos_mes(
            &repo,
            &reloj,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-11".to_string()),
            },
        )
        .unwrap();
        assert_eq!(p_10[0].gastado, Some(Decimal::new(4661000, 2)));
        assert_eq!(p_10[0].porcentaje_consumido, Some(78));
        assert_eq!(p_10[0].estado, Some(EstadoPresupuesto::EnOrden));

        // 15/11 Delivery de sushi: 5.000,00 Bs -> Acumulado 51.610,00 (86%), Cerca del límite (aviso)
        let g3 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-ves".to_string(),
                tipo: "gasto".to_string(),
                monto: "5000,00".to_string(),
                categoria: sub_delivery.id,
                fecha: "2026-11-15".to_string(),
                descripcion: "Delivery de sushi".to_string(),
            },
        )
        .unwrap();
        assert_eq!(g3.avisos_presupuesto.len(), 1);
        assert_eq!(
            g3.avisos_presupuesto[0].tipo_aviso,
            TipoAvisoPresupuesto::UmbralAlcanzado
        );
        assert_eq!(g3.avisos_presupuesto[0].porcentaje_consumido, 86);

        // 20/11 Se registra tasa nueva 1 USD = 900,00 VES -> el avance NO cambia (sigue 51.610,00)
        registrar_tasa(
            &mut repo,
            &reloj,
            &mut ids,
            RegistrarTasaDto {
                origen: "USD".to_string(),
                destino: "VES".to_string(),
                valor: "900.00".to_string(),
                fecha_vigencia: "2026-11-20".to_string(),
                fuente: "BCV".to_string(),
            },
        )
        .unwrap();
        let p_20 = consultar_presupuestos_mes(
            &repo,
            &reloj,
            EntradaConsultarPresupuestosMes {
                mes: Some("2026-11".to_string()),
            },
        )
        .unwrap();
        assert_eq!(p_20[0].gastado, Some(Decimal::new(5161000, 2)));

        // 22/11 Mercado: 9.000,00 Bs -> Acumulado 60.610,00 (101%), Excedido por 610,00 (aviso)
        let g4 = registrar_movimiento_con_avisos(
            &mut repo,
            &reloj,
            &mut ids,
            EntradaRegistrarMovimiento {
                id_cuenta: "cta-ves".to_string(),
                tipo: "gasto".to_string(),
                monto: "9000,00".to_string(),
                categoria: sub_mercado.id,
                fecha: "2026-11-22".to_string(),
                descripcion: "Mercado".to_string(),
            },
        )
        .unwrap();
        assert_eq!(g4.avisos_presupuesto.len(), 1);
        assert_eq!(
            g4.avisos_presupuesto[0].tipo_aviso,
            TipoAvisoPresupuesto::LimiteExcedido
        );
        assert_eq!(g4.avisos_presupuesto[0].porcentaje_consumido, 101);
        assert_eq!(
            g4.avisos_presupuesto[0].monto_excedido,
            Some(Decimal::new(61000, 2))
        );
    }
}
