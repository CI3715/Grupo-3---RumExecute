use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use super::categoria::{esta_archivada, normalizar_para_comparacion, Categoria, TipoCategoria};

/// Palabras vacías de 3 o más letras (las de < 3 letras se filtran por longitud).
const PALABRAS_VACIAS: &[&str] = &[
    "con", "del", "las", "los", "para", "por", "que", "sin", "una", "uno", "unos", "unas", "como",
    "mas", "pero", "sus", "este", "esta", "esto", "ese", "esa", "eso", "todo", "toda",
];

/// Diccionario de fábrica: `(palabra_clave, id_categoria_raiz, subcategoria_opcional)`.
/// Si existe una subcategoría activa con ese nombre bajo la raíz, la prefiere; si no, usa la raíz.
const DICCIONARIO_FABRICA: &[(&str, &str, Option<&str>)] = &[
    ("farmacia", "salud", None),
    ("medicina", "salud", None),
    ("medicamento", "salud", None),
    ("doctor", "salud", None),
    ("clinica", "salud", None),
    ("consulta", "salud", None),
    ("gasolina", "transporte", Some("gasolina")),
    ("combustible", "transporte", Some("gasolina")),
    ("taxi", "transporte", Some("taxi")),
    ("uber", "transporte", None),
    ("ridery", "transporte", None),
    ("yummy", "transporte", None),
    ("pasaje", "transporte", None),
    ("metro", "transporte", None),
    ("mercado", "alimentacion", Some("mercado")),
    ("supermercado", "alimentacion", Some("mercado")),
    ("restaurante", "alimentacion", Some("restaurantes")),
    ("almuerzo", "alimentacion", Some("restaurantes")),
    ("cena", "alimentacion", Some("restaurantes")),
    ("pizza", "alimentacion", Some("restaurantes")),
    ("delivery", "alimentacion", Some("delivery")),
    ("electricidad", "servicios", None),
    ("internet", "servicios", None),
    ("agua", "servicios", None),
    ("telefono", "servicios", None),
    ("alquiler", "servicios", None),
    ("universidad", "educacion", None),
    ("curso", "educacion", None),
    ("libro", "educacion", None),
    ("cine", "entretenimiento", None),
    ("netflix", "entretenimiento", None),
];

/// Registro mínimo del historial de gastos manuales para alimentar el índice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntradaHistorialSugerencia {
    pub descripcion: String,
    pub id_categoria: String,
    pub fecha: NaiveDate,
    /// Posición cronológica determinista (para desempatar gastos en la misma fecha).
    pub orden: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrigenSugerencia {
    CoincidenciaExacta,
    PalabrasEnComun,
    DiccionarioFabrica,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SugerenciaCategoria {
    pub id_categoria: String,
    pub origen: OrigenSugerencia,
    pub motivo: String,
}

#[derive(Debug, Clone)]
struct EstadisticaCategoria {
    conteo: usize,
    ultima_fecha: NaiveDate,
    ultimo_orden: usize,
    ultimo_ejemplo: String,
}

/// Índice en memoria para sugerir categorías en tiempo constante (< 200 ms incluso con 50k movimientos).
#[derive(Debug, Clone, Default)]
pub struct IndiceSugerencias {
    por_texto_exacto: HashMap<String, HashMap<String, EstadisticaCategoria>>,
    por_token: HashMap<String, HashMap<String, EstadisticaCategoria>>,
    categorias_activas: Vec<Categoria>,
}

/// Normaliza un texto reutilizando la regla única de la entrega:
/// minúsculas, sin acentos ni signos y espacios simples.
pub fn normalizar_texto(texto: &str) -> String {
    normalizar_para_comparacion(texto)
}

fn tokenizar_desde_normalizado(norm: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    for palabra in norm.split_whitespace() {
        if palabra.chars().count() >= 3
            && !PALABRAS_VACIAS.contains(&palabra)
            && !tokens.iter().any(|t| t == palabra)
        {
            tokens.push(palabra.to_string());
        }
    }
    tokens
}

/// Extrae tokens significativos únicos (>= 3 caracteres y fuera de `PALABRAS_VACIAS`).
pub fn tokenizar_significativas(texto: &str) -> Vec<String> {
    tokenizar_desde_normalizado(&normalizar_texto(texto))
}

impl IndiceSugerencias {
    /// Construye el índice a partir del historial de gastos manuales y el catálogo actual.
    /// Excluye categorías archivadas (incluyendo subcategorías con padre archivado) y de ingreso.
    pub fn construir(
        historial: &[EntradaHistorialSugerencia],
        todas_categorias: &[Categoria],
    ) -> Self {
        let categorias_activas: Vec<Categoria> = todas_categorias
            .iter()
            .filter(|c| c.tipo == TipoCategoria::Gasto && !esta_archivada(c, todas_categorias))
            .cloned()
            .collect();

        let ids_activas: HashSet<&str> = categorias_activas.iter().map(|c| c.id.as_str()).collect();

        let mut por_texto_exacto: HashMap<String, HashMap<String, EstadisticaCategoria>> =
            HashMap::new();
        let mut por_token: HashMap<String, HashMap<String, EstadisticaCategoria>> = HashMap::new();

        for entrada in historial {
            if !ids_activas.contains(entrada.id_categoria.as_str()) {
                continue;
            }

            let norm = normalizar_texto(&entrada.descripcion);
            if norm.is_empty() {
                continue;
            }

            let ejemplo = entrada.descripcion.trim().to_string();
            for token in tokenizar_desde_normalizado(&norm) {
                Self::registrar_en_mapa(
                    por_token.entry(token).or_default(),
                    &entrada.id_categoria,
                    entrada.fecha,
                    entrada.orden,
                    &ejemplo,
                );
            }

            Self::registrar_en_mapa(
                por_texto_exacto.entry(norm).or_default(),
                &entrada.id_categoria,
                entrada.fecha,
                entrada.orden,
                &ejemplo,
            );
        }

        Self {
            por_texto_exacto,
            por_token,
            categorias_activas,
        }
    }

    fn registrar_en_mapa(
        por_cat: &mut HashMap<String, EstadisticaCategoria>,
        id_categoria: &str,
        fecha: NaiveDate,
        orden: usize,
        ejemplo: &str,
    ) {
        por_cat
            .entry(id_categoria.to_string())
            .and_modify(|est| {
                est.conteo += 1;
                if (fecha, orden) >= (est.ultima_fecha, est.ultimo_orden) {
                    est.ultima_fecha = fecha;
                    est.ultimo_orden = orden;
                    est.ultimo_ejemplo = ejemplo.to_string();
                }
            })
            .or_insert_with(|| EstadisticaCategoria {
                conteo: 1,
                ultima_fecha: fecha,
                ultimo_orden: orden,
                ultimo_ejemplo: ejemplo.to_string(),
            });
    }

    /// Ejecuta la cascada determinista de 4 niveles para sugerir una categoría.
    pub fn sugerir(&self, texto: &str) -> Option<SugerenciaCategoria> {
        let norm = normalizar_texto(texto);
        if norm.is_empty() {
            return None;
        }

        // Nivel 1: Historial, coincidencia exacta tras normalizar.
        if let Some(candidatos) = self.por_texto_exacto.get(&norm) {
            if let Some((id_cat, est)) = Self::elegir_mejor_determinista(candidatos) {
                return Some(SugerenciaCategoria {
                    id_categoria: id_cat,
                    origen: OrigenSugerencia::CoincidenciaExacta,
                    motivo: format!("La usaste en '{}'", est.ultimo_ejemplo),
                });
            }
        }

        // Nivel 2: Historial, palabras significativas en común.
        let tokens = tokenizar_significativas(texto);
        if !tokens.is_empty() {
            let mut acumulados: HashMap<String, EstadisticaCategoria> = HashMap::new();
            for token in &tokens {
                if let Some(candidatos) = self.por_token.get(token) {
                    for (id_cat, est) in candidatos {
                        acumulados
                            .entry(id_cat.clone())
                            .and_modify(|acc| {
                                acc.conteo += est.conteo;
                                if (est.ultima_fecha, est.ultimo_orden)
                                    >= (acc.ultima_fecha, acc.ultimo_orden)
                                {
                                    acc.ultima_fecha = est.ultima_fecha;
                                    acc.ultimo_orden = est.ultimo_orden;
                                    acc.ultimo_ejemplo = est.ultimo_ejemplo.clone();
                                }
                            })
                            .or_insert_with(|| est.clone());
                    }
                }
            }

            if let Some((id_cat, est)) = Self::elegir_mejor_determinista(&acumulados) {
                return Some(SugerenciaCategoria {
                    id_categoria: id_cat,
                    origen: OrigenSugerencia::PalabrasEnComun,
                    motivo: format!("Similar a '{}'", est.ultimo_ejemplo),
                });
            }
        }

        // Nivel 3: Diccionario de fábrica por palabras clave.
        for token in &tokens {
            for &(clave, id_raiz, sub_opt) in DICCIONARIO_FABRICA {
                if token == clave {
                    if let Some(id_cat) = self.resolver_categoria_fabrica(id_raiz, sub_opt) {
                        return Some(SugerenciaCategoria {
                            id_categoria: id_cat,
                            origen: OrigenSugerencia::DiccionarioFabrica,
                            motivo: format!("Sugerida por '{}'", clave),
                        });
                    }
                }
            }
        }

        // Nivel 4: Sin sugerencia (nunca adivinar "Otros gastos").
        None
    }

    /// Desempata determinísticamente por: mayor conteo -> fecha/orden más reciente -> id_categoria.
    fn elegir_mejor_determinista(
        candidatos: &HashMap<String, EstadisticaCategoria>,
    ) -> Option<(String, &EstadisticaCategoria)> {
        candidatos
            .iter()
            .max_by(|(id_a, est_a), (id_b, est_b)| {
                (est_a.conteo, est_a.ultima_fecha, est_a.ultimo_orden)
                    .cmp(&(est_b.conteo, est_b.ultima_fecha, est_b.ultimo_orden))
                    .then_with(|| id_b.cmp(id_a))
            })
            .map(|(id, est)| (id.clone(), est))
    }

    fn resolver_categoria_fabrica(&self, id_raiz: &str, sub_opt: Option<&str>) -> Option<String> {
        if let Some(sub_norm) = sub_opt {
            if let Some(sub) = self.categorias_activas.iter().find(|c| {
                c.id_padre.as_deref() == Some(id_raiz) && normalizar_texto(&c.nombre) == sub_norm
            }) {
                return Some(sub.id.clone());
            }
        }

        self.categorias_activas
            .iter()
            .find(|c| c.id == id_raiz)
            .map(|c| c.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::categoria::catalogo_categorias;
    use std::time::Instant;

    fn fecha(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }

    fn catalogo_con_subcategorias() -> Vec<Categoria> {
        let mut cats = catalogo_categorias();
        let alim = cats
            .iter()
            .find(|c| c.id == "alimentacion")
            .unwrap()
            .clone();
        let transp = cats.iter().find(|c| c.id == "transporte").unwrap().clone();

        let mercado =
            Categoria::nueva_subcategoria("sub_mercado", "Mercado", &alim, &cats).unwrap();
        cats.push(mercado);
        let rest = Categoria::nueva_subcategoria("sub_rest", "Restaurantes", &alim, &cats).unwrap();
        cats.push(rest);
        let gas =
            Categoria::nueva_subcategoria("sub_gasolina", "Gasolina", &transp, &cats).unwrap();
        cats.push(gas);
        cats
    }

    fn entrada(desc: &str, id_cat: &str, dia: u32, orden: usize) -> EntradaHistorialSugerencia {
        EntradaHistorialSugerencia {
            descripcion: desc.to_string(),
            id_categoria: id_cat.to_string(),
            fecha: fecha(dia),
            orden,
        }
    }

    #[test]
    fn normaliza_y_filtra_palabras_vacias_y_cortas() {
        assert_eq!(
            normalizar_texto("  Mercado del Sábado! "),
            "mercado del sabado"
        );
        assert_eq!(
            tokenizar_significativas("Regalo de cumpleaños para Ana en la tienda"),
            vec!["regalo", "cumpleaños", "ana", "tienda"]
        );
    }

    #[test]
    fn tabla_completa_del_ejemplo_funciona_determinista() {
        let cats = catalogo_con_subcategorias();
        let historial = vec![
            entrada("Mercado del sábado", "sub_mercado", 3, 1),
            entrada("Gasolina bomba Las Mercedes", "sub_gasolina", 5, 2),
            entrada("Pizza con amigos", "sub_rest", 10, 3),
        ];
        let indice = IndiceSugerencias::construir(&historial, &cats);

        let r1 = indice.sugerir("MERCADO DEL SÁBADO").unwrap();
        assert_eq!(r1.id_categoria, "sub_mercado");
        assert_eq!(r1.origen, OrigenSugerencia::CoincidenciaExacta);

        let r2 = indice.sugerir("mercado").unwrap();
        assert_eq!(r2.id_categoria, "sub_mercado");
        assert_eq!(r2.origen, OrigenSugerencia::PalabrasEnComun);

        let r3 = indice.sugerir("gasolina").unwrap();
        assert_eq!(r3.id_categoria, "sub_gasolina");
        assert_eq!(r3.origen, OrigenSugerencia::PalabrasEnComun);

        let r4 = indice.sugerir("farmacia").unwrap();
        assert_eq!(r4.id_categoria, "salud");
        assert_eq!(r4.origen, OrigenSugerencia::DiccionarioFabrica);

        assert_eq!(indice.sugerir("regalo para ana"), None);
    }

    #[test]
    fn desempate_favorece_categoria_mas_reciente_y_aprendizaje_gana_a_diccionario() {
        let cats = catalogo_con_subcategorias();
        let historial = vec![
            entrada("Farmacia Locatel", "salud", 1, 1),
            entrada("Farmacia Locatel", "sub_mercado", 20, 2),
        ];
        let indice = IndiceSugerencias::construir(&historial, &cats);

        // Empate 1 vs 1 -> gana la usada el día 20 (sub_mercado) sobre el día 1 y sobre el diccionario.
        let r = indice.sugerir("farmacia locatel").unwrap();
        assert_eq!(r.id_categoria, "sub_mercado");
        assert_eq!(r.origen, OrigenSugerencia::CoincidenciaExacta);
    }

    #[test]
    fn excluye_categorias_archivadas_directas_y_por_padre() {
        let mut cats = catalogo_con_subcategorias();
        // Archivamos "alimentacion" -> "sub_mercado" hereda archivado.
        cats.iter_mut()
            .find(|c| c.id == "alimentacion")
            .unwrap()
            .archivada = true;

        let historial = vec![entrada("Mercado del sábado", "sub_mercado", 3, 1)];
        let indice = IndiceSugerencias::construir(&historial, &cats);

        assert_eq!(indice.sugerir("Mercado del sábado"), None);
        assert_eq!(indice.sugerir("mercado"), None);
    }

    #[test]
    fn responde_en_menos_de_200ms_con_50000_movimientos() {
        let cats = catalogo_con_subcategorias();
        let historial: Vec<EntradaHistorialSugerencia> = (0..50_000)
            .map(|i| match i % 3 {
                0 => entrada("Mercado semanal", "sub_mercado", 1 + (i % 28) as u32, i),
                1 => entrada("Gasolina carro", "sub_gasolina", 1 + (i % 28) as u32, i),
                _ => entrada("Pizza cena", "sub_rest", 1 + (i % 28) as u32, i),
            })
            .collect();

        let indice = IndiceSugerencias::construir(&historial, &cats);

        let inicio = Instant::now();
        let sug = indice.sugerir("mercado");
        let duracion = inicio.elapsed();

        assert_eq!(sug.unwrap().id_categoria, "sub_mercado");
        assert!(
            duracion.as_millis() < 200,
            "tardó {:?} (límite 200ms)",
            duracion
        );
    }
}
