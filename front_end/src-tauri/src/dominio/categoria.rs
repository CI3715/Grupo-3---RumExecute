use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::str::FromStr;

use super::errores::ErrorDominio;

fn es_falso(valor: &bool) -> bool {
    !*valor
}

/// Tipo de movimiento o categoría según la especificación (RF-LIB-07).
/// Las categorías están divididas estrictamente entre Gasto e Ingreso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoCategoria {
    Gasto,
    Ingreso,
}

/// Alias para compatibilidad conceptual con movimientos contables.
pub type TipoMovimiento = TipoCategoria;

impl TipoCategoria {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoCategoria::Gasto => "gasto",
            TipoCategoria::Ingreso => "ingreso",
        }
    }
}

impl fmt::Display for TipoCategoria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for TipoCategoria {
    type Err = ErrorDominio;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "gasto" => Ok(TipoCategoria::Gasto),
            "ingreso" => Ok(TipoCategoria::Ingreso),
            _ => Err(ErrorDominio::tipo_invalido(format!(
                "El tipo de categoría '{}' no es válido. Opciones permitidas: 'gasto', 'ingreso'.",
                s
            ))),
        }
    }
}

/// Entidad Categoría (RF-LIB-07). Jerarquía de dos niveles: raíz (`id_padre: None`) o subcategoría.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Categoria {
    pub id: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    /// Compatible con libros anteriores: si falta en el JSON, es una categoría raíz.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_padre: Option<String>,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub archivada: bool,
}

/// Construye una categoría raíz sin validar (uso interno del catálogo de fábrica).
fn raiz(id: &str, nombre: &str, tipo: TipoCategoria) -> Categoria {
    Categoria {
        id: id.to_string(),
        nombre: nombre.to_string(),
        tipo,
        id_padre: None,
        archivada: false,
    }
}

impl Categoria {
    /// Crea una nueva categoría validando que el nombre no esté vacío.
    pub fn nueva(
        id: impl Into<String>,
        nombre: impl Into<String>,
        tipo: TipoCategoria,
    ) -> Result<Self, ErrorDominio> {
        let id = id.into().trim().to_string();
        let nombre = nombre.into().trim().to_string();

        if nombre.is_empty() {
            return Err(ErrorDominio::categoria_invalida(
                "El nombre de la categoría no puede estar vacío ni contener solo espacios.",
            ));
        }
        if normalizar_para_comparacion(&nombre).is_empty() {
            return Err(ErrorDominio::categoria_invalida(
                "El nombre de la categoría debe contener letras o números.",
            ));
        }

        let final_id = if id.is_empty() {
            slug_de_texto(&nombre)
        } else {
            id
        };

        Ok(Self {
            id: final_id,
            nombre,
            tipo,
            id_padre: None,
            archivada: false,
        })
    }

    /// Crea una subcategoría bajo `padre`. El tipo se hereda del padre.
    /// `id` debe venir ya generado (GeneradorId): aquí no se inventa.
    pub fn nueva_subcategoria(
        id: impl Into<String>,
        nombre: impl Into<String>,
        padre: &Categoria,
        existentes: &[Categoria],
    ) -> Result<Self, ErrorDominio> {
        let id = id.into().trim().to_string();
        let nombre = nombre.into().trim().to_string();

        if id.is_empty() {
            return Err(ErrorDominio::categoria_invalida(
                "La subcategoría necesita un identificador.",
            ));
        }
        validar_alta_en_jerarquia(&id, &nombre, padre.tipo, Some(&padre.id), existentes)?;

        Ok(Self {
            id,
            nombre,
            tipo: padre.tipo,
            id_padre: Some(padre.id.clone()),
            archivada: false,
        })
    }
}

/// Una categoría está archivada si lo está ella o su categoría padre.
/// Es la única fuente de verdad: archivar un padre no emite eventos por sus hijas.
pub fn esta_archivada(categoria: &Categoria, todas: &[Categoria]) -> bool {
    if categoria.archivada {
        return true;
    }
    match &categoria.id_padre {
        Some(id_padre) => todas.iter().any(|c| &c.id == id_padre && c.archivada),
        None => false,
    }
}

/// Valida que no haya otra categoría hermana (mismo padre y mismo tipo) con el mismo
/// nombre normalizado. Las archivadas también cuentan como hermanas.
pub fn validar_nombre_hermana(
    nombre: &str,
    tipo: TipoCategoria,
    id_padre: Option<&str>,
    existentes: &[Categoria],
) -> Result<(), ErrorDominio> {
    let norm = normalizar_para_comparacion(nombre);
    if norm.is_empty() {
        return Err(ErrorDominio::categoria_invalida(
            "El nombre de la categoría debe contener letras o números.",
        ));
    }

    let choca = existentes.iter().find(|c| {
        c.id_padre.as_deref() == id_padre
            && c.tipo == tipo
            && normalizar_para_comparacion(&c.nombre) == norm
    });
    if let Some(hermana) = choca {
        return Err(ErrorDominio::categoria_invalida(format!(
            "Ya existe una categoría llamada '{}' en este nivel. Elige un nombre distinto.",
            hermana.nombre
        )));
    }
    Ok(())
}

/// Reglas de alta de una categoría (raíz si `id_padre` es `None`, subcategoría si no).
/// También se usa al aplicar un evento de categoría que llega por importación o sincronización,
/// donde el tipo viene declarado y debe coincidir con el del padre.
pub fn validar_alta_en_jerarquia(
    id: &str,
    nombre: &str,
    tipo: TipoCategoria,
    id_padre: Option<&str>,
    existentes: &[Categoria],
) -> Result<(), ErrorDominio> {
    if existentes.iter().any(|c| c.id == id) {
        return Err(ErrorDominio::categoria_invalida(
            "Ya existe una categoría con ese identificador.",
        ));
    }

    if let Some(id_padre) = id_padre {
        let padre = existentes
            .iter()
            .find(|c| c.id == id_padre)
            .ok_or_else(|| ErrorDominio::categoria_invalida("La categoría padre no existe."))?;

        if padre.id_padre.is_some() {
            return Err(ErrorDominio::categoria_invalida(
                "Una subcategoría no puede contener otra subcategoría: solo hay dos niveles.",
            ));
        }
        if padre.tipo != tipo {
            return Err(ErrorDominio::categoria_invalida(format!(
                "La subcategoría debe ser de tipo '{}', igual que su categoría '{}'.",
                padre.tipo, padre.nombre
            )));
        }
        if esta_archivada(padre, existentes) {
            return Err(ErrorDominio::categoria_invalida(format!(
                "La categoría '{}' está archivada y no admite subcategorías nuevas.",
                padre.nombre
            )));
        }
    }

    validar_nombre_hermana(nombre, tipo, id_padre, existentes)
}

/// Devuelve los grupos de ids de hermanas activas con el mismo nombre normalizado
/// (por ejemplo, creadas sin conexión en dos dispositivos). Las archivadas se excluyen,
/// de modo que archivar una hace desaparecer el aviso. Orden determinista.
pub fn grupos_hermanas_duplicadas(categorias: &[Categoria]) -> Vec<Vec<String>> {
    let mut grupos: BTreeMap<(Option<String>, &'static str, String), Vec<String>> = BTreeMap::new();

    for c in categorias.iter().filter(|c| !esta_archivada(c, categorias)) {
        let clave = (
            c.id_padre.clone(),
            c.tipo.as_str(),
            normalizar_para_comparacion(&c.nombre),
        );
        grupos.entry(clave).or_default().push(c.id.clone());
    }

    grupos
        .into_values()
        .filter(|ids| ids.len() > 1)
        .map(|mut ids| {
            ids.sort();
            ids
        })
        .collect()
}

/// Eliminar solo es posible si la categoría (y sus subcategorías) nunca tuvo movimientos
/// ni presupuesto. El dominio no ve los movimientos: `aplicacion` calcula `en_uso`.
pub fn validar_eliminacion(categoria: &Categoria, en_uso: bool) -> Result<(), ErrorDominio> {
    if en_uso {
        return Err(ErrorDominio::categoria_invalida(format!(
            "No se puede eliminar '{}' porque tiene movimientos o presupuesto. Puedes archivarla.",
            categoria.nombre
        )));
    }
    Ok(())
}

/// Normaliza una cadena eliminando espacios extras, convirtiendo a minúsculas
/// y sustituyendo tildes comunes para comparaciones insensibles a variantes ortográficas.
pub fn normalizar_para_comparacion(texto: &str) -> String {
    let limpio: String = texto
        .trim()
        .to_lowercase()
        .chars()
        //Filtra los caracteres combinantes
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            _ => c,
        })
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Genera un identificador slug simple a partir de un nombre.
fn slug_de_texto(texto: &str) -> String {
    normalizar_para_comparacion(texto)
        .replace(' ', "_")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// Catálogo oficial de categorías de fábrica (RF-LIB-07):
///
/// Gasto:
/// - Alimentación
/// - Transporte
/// - Servicios
/// - Salud
/// - Educación
/// - Entretenimiento
/// - Otros gastos
///
/// Ingreso:
/// - Salario
/// - Ventas
/// - Regalos
/// - Otros ingresos
pub fn catalogo_categorias() -> Vec<Categoria> {
    use TipoCategoria::{Gasto, Ingreso};
    vec![
        raiz("alimentacion", "Alimentación", Gasto),
        raiz("transporte", "Transporte", Gasto),
        raiz("servicios", "Servicios", Gasto),
        raiz("salud", "Salud", Gasto),
        raiz("educacion", "Educación", Gasto),
        raiz("entretenimiento", "Entretenimiento", Gasto),
        raiz("otros_gastos", "Otros gastos", Gasto),
        raiz("salario", "Salario", Ingreso),
        raiz("ventas", "Ventas", Ingreso),
        raiz("regalos", "Regalos", Ingreso),
        raiz("otros_ingresos", "Otros ingresos", Ingreso),
    ]
}

/// Retorna únicamente las categorías de gasto del catálogo de fábrica.
pub fn catalogo_gastos() -> Vec<Categoria> {
    catalogo_por_tipo(TipoCategoria::Gasto)
}

/// Retorna únicamente las categorías de ingreso del catálogo de fábrica.
pub fn catalogo_ingresos() -> Vec<Categoria> {
    catalogo_por_tipo(TipoCategoria::Ingreso)
}

/// Retorna las categorías del catálogo oficial filtradas por tipo.
pub fn catalogo_por_tipo(tipo: TipoCategoria) -> Vec<Categoria> {
    catalogo_categorias()
        .into_iter()
        .filter(|c| c.tipo == tipo)
        .collect()
}

/// Busca una categoría en un catálogo dado por id, nombre exacto o nombre normalizado
/// (sin distinguir mayúsculas, minúsculas ni acentos).
///
/// Si no existe, devuelve un `ErrorDominio` con `campo: "categoria"`.
pub fn buscar_categoria_en(
    identificador: &str,
    catalogo: &[Categoria],
) -> Result<Categoria, ErrorDominio> {
    let clean = identificador.trim();
    if clean.is_empty() {
        return Err(ErrorDominio::categoria_invalida(
            "El nombre o identificador de la categoría no puede estar vacío.",
        ));
    }

    let clean_norm = normalizar_para_comparacion(clean);

    catalogo
        .iter()
        .find(|c| {
            c.id.eq_ignore_ascii_case(clean)
                || c.nombre.trim().eq_ignore_ascii_case(clean)
                || normalizar_para_comparacion(&c.id) == clean_norm
                || normalizar_para_comparacion(&c.nombre) == clean_norm
        })
        .cloned()
        .ok_or_else(|| {
            ErrorDominio::categoria_invalida(format!(
                "La categoría '{}' no pertenece al catálogo oficial de categorías.",
                clean
            ))
        })
}

/// Valida que la categoría exista en el catálogo provisto y que coincida exactamente
/// con el tipo de movimiento esperado (Gasto o Ingreso).
pub fn validar_categoria_para_tipo_en(
    identificador: &str,
    tipo_esperado: TipoCategoria,
    catalogo: &[Categoria],
) -> Result<Categoria, ErrorDominio> {
    let categoria = buscar_categoria_en(identificador, catalogo)?;

    if categoria.tipo != tipo_esperado {
        return Err(ErrorDominio::categoria_invalida(format!(
            "La categoría '{}' corresponde al tipo '{}' y no puede ser utilizada para un movimiento de tipo '{}'.",
            categoria.nombre, categoria.tipo, tipo_esperado
        )));
    }

    Ok(categoria)
}

/// Busca una categoría en el catálogo de fábrica por id, nombre exacto o nombre normalizado.
pub fn buscar_categoria(identificador: &str) -> Result<Categoria, ErrorDominio> {
    buscar_categoria_en(identificador, &catalogo_categorias())
}

/// Valida que la categoría exista en el catálogo de fábrica y coincida con el tipo esperado.
pub fn validar_categoria_para_tipo(
    identificador: &str,
    tipo_esperado: TipoCategoria,
) -> Result<Categoria, ErrorDominio> {
    validar_categoria_para_tipo_en(identificador, tipo_esperado, &catalogo_categorias())
}

/// Valida que no exista ya una categoría del mismo tipo con el mismo nombre (RF-LIB-07).
///
/// La comparación es insensible a mayúsculas, espacios y acentos.
pub fn validar_nueva_categoria_no_duplicada(
    nombre: &str,
    tipo: TipoCategoria,
    categorias_existentes: &[Categoria],
) -> Result<(), ErrorDominio> {
    let clean = nombre.trim();
    if clean.is_empty() {
        return Err(ErrorDominio::categoria_invalida(
            "El nombre de la categoría no puede estar vacío.",
        ));
    }

    let norm = normalizar_para_comparacion(clean);
    for cat in categorias_existentes {
        if cat.id_padre.is_none()
            && cat.tipo == tipo
            && normalizar_para_comparacion(&cat.nombre) == norm
        {
            return Err(ErrorDominio::categoria_invalida(format!(
                "Ya existe una categoría de {} con el nombre '{}'. Elige un nombre distinto.",
                tipo, cat.nombre
            )));
        }
    }

    Ok(())
}

/// Valida una colección de categorías asegurando que no existan nombres duplicados
/// dentro del mismo tipo (Gasto o Ingreso).
///
/// La comparación es insensible a mayúsculas, minúsculas, espacios externos y acentos.
pub fn validar_sin_duplicados_mismo_tipo(categorias: &[Categoria]) -> Result<(), ErrorDominio> {
    let mut vistas: HashSet<(Option<String>, TipoCategoria, String)> = HashSet::new();

    for cat in categorias {
        let nombre_trim = cat.nombre.trim();
        if nombre_trim.is_empty() {
            return Err(ErrorDominio::categoria_invalida(
                "El nombre de la categoría no puede estar vacío.",
            ));
        }

        let clave = (
            cat.id_padre.clone(),
            cat.tipo,
            normalizar_para_comparacion(nombre_trim),
        );
        if !vistas.insert(clave) {
            return Err(ErrorDominio::categoria_invalida(format!(
                "No se permiten categorías duplicadas del mismo tipo: '{}' ({}) ya existe en el catálogo.",
                nombre_trim, cat.tipo
            )));
        }
    }

    Ok(())
}

/// Valida que una nueva categoría propuesta no repita el nombre de ninguna categoría existente
/// del mismo tipo.
pub fn validar_categoria_no_repetida(
    existentes: &[Categoria],
    nueva: &Categoria,
) -> Result<(), ErrorDominio> {
    let nombre_nuevo_norm = normalizar_para_comparacion(&nueva.nombre);
    if nombre_nuevo_norm.is_empty() {
        return Err(ErrorDominio::categoria_invalida(
            "El nombre de la categoría no puede estar vacío.",
        ));
    }

    for cat in existentes {
        if cat.id_padre == nueva.id_padre
            && cat.tipo == nueva.tipo
            && normalizar_para_comparacion(&cat.nombre) == nombre_nuevo_norm
        {
            return Err(ErrorDominio::categoria_invalida(format!(
                "Ya existe una categoría '{}' para movimientos de tipo '{}'.",
                cat.nombre, nueva.tipo
            )));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalogo_completo_contiene_11_categorias() {
        let catalogo = catalogo_categorias();
        assert_eq!(catalogo.len(), 11);
    }

    #[test]
    fn test_catalogo_gastos_contiene_las_7_categorias_oficiales() {
        let gastos = catalogo_gastos();
        assert_eq!(gastos.len(), 7);

        let nombres_esperados = [
            "Alimentación",
            "Transporte",
            "Servicios",
            "Salud",
            "Educación",
            "Entretenimiento",
            "Otros gastos",
        ];

        for esperado in nombres_esperados {
            assert!(
                gastos
                    .iter()
                    .any(|c| c.nombre == esperado && c.tipo == TipoCategoria::Gasto),
                "Falta la categoría de gasto '{}'",
                esperado
            );
        }
    }

    #[test]
    fn test_catalogo_ingresos_contiene_las_4_categorias_oficiales() {
        let ingresos = catalogo_ingresos();
        assert_eq!(ingresos.len(), 4);

        let nombres_esperados = ["Salario", "Ventas", "Regalos", "Otros ingresos"];

        for esperado in nombres_esperados {
            assert!(
                ingresos
                    .iter()
                    .any(|c| c.nombre == esperado && c.tipo == TipoCategoria::Ingreso),
                "Falta la categoría de ingreso '{}'",
                esperado
            );
        }
    }

    #[test]
    fn test_catalogo_de_fabrica_no_tiene_nombres_repetidos_del_mismo_tipo() {
        let catalogo = catalogo_categorias();
        assert!(validar_sin_duplicados_mismo_tipo(&catalogo).is_ok());
    }

    #[test]
    fn test_buscar_categoria_por_nombre_exacto() {
        let cat = buscar_categoria("Alimentación").expect("Debe encontrar Alimentación");
        assert_eq!(cat.id, "alimentacion");
        assert_eq!(cat.tipo, TipoCategoria::Gasto);

        let cat_ingreso = buscar_categoria("Salario").expect("Debe encontrar Salario");
        assert_eq!(cat_ingreso.id, "salario");
        assert_eq!(cat_ingreso.tipo, TipoCategoria::Ingreso);
    }

    #[test]
    fn test_buscar_categoria_por_id_slug() {
        let cat = buscar_categoria("otros_gastos").expect("Debe encontrar por slug");
        assert_eq!(cat.nombre, "Otros gastos");
        assert_eq!(cat.tipo, TipoCategoria::Gasto);

        let cat_ing = buscar_categoria("otros_ingresos").expect("Debe encontrar por slug");
        assert_eq!(cat_ing.nombre, "Otros ingresos");
        assert_eq!(cat_ing.tipo, TipoCategoria::Ingreso);
    }

    #[test]
    fn test_buscar_categoria_insensible_a_mayusculas_y_espacios() {
        let cat = buscar_categoria("  tRaNsPoRtE  ")
            .expect("Debe ser insensible a mayúsculas y espacios");
        assert_eq!(cat.nombre, "Transporte");

        let cat2 = buscar_categoria("VENTAS").expect("Debe encontrar VENTAS");
        assert_eq!(cat2.nombre, "Ventas");
    }

    #[test]
    fn test_buscar_categoria_tolerante_a_tildes() {
        let cat = buscar_categoria("alimentacion").expect("Debe tolerar falta de tilde");
        assert_eq!(cat.nombre, "Alimentación");

        let cat2 = buscar_categoria("Educacion").expect("Debe tolerar falta de tilde");
        assert_eq!(cat2.nombre, "Educación");
    }

    #[test]
    fn test_buscar_categoria_inexistente_falla_con_campo_categoria() {
        let err = buscar_categoria("Criptomonedas").expect_err("Debe fallar categoría desconocida");
        assert_eq!(err.campo, "categoria");
        assert!(err.mensaje.contains("no pertenece al catálogo oficial"));
    }

    #[test]
    fn test_buscar_categoria_vacia_falla_con_campo_categoria() {
        let err = buscar_categoria("   ").expect_err("Debe fallar cadena vacía");
        assert_eq!(err.campo, "categoria");
    }

    #[test]
    fn test_validar_categoria_para_tipo_correcto() {
        let cat = validar_categoria_para_tipo("Salud", TipoCategoria::Gasto).unwrap();
        assert_eq!(cat.nombre, "Salud");
        assert_eq!(cat.tipo, TipoCategoria::Gasto);

        let cat_ing = validar_categoria_para_tipo("Regalos", TipoCategoria::Ingreso).unwrap();
        assert_eq!(cat_ing.nombre, "Regalos");
        assert_eq!(cat_ing.tipo, TipoCategoria::Ingreso);
    }

    #[test]
    fn test_validar_categoria_tipo_equivocado_rechaza_indicando_campo_categoria() {
        // Tratar de usar una categoría de Ingreso (Salario) en un Gasto
        let err_gasto = validar_categoria_para_tipo("Salario", TipoCategoria::Gasto)
            .expect_err("Debe rechazar categoría de ingreso en gasto");
        assert_eq!(err_gasto.campo, "categoria");
        assert!(err_gasto.mensaje.contains("corresponde al tipo 'ingreso'"));

        // Tratar de usar una categoría de Gasto (Educación) en un Ingreso
        let err_ingreso = validar_categoria_para_tipo("Educación", TipoCategoria::Ingreso)
            .expect_err("Debe rechazar categoría de gasto en ingreso");
        assert_eq!(err_ingreso.campo, "categoria");
        assert!(err_ingreso.mensaje.contains("corresponde al tipo 'gasto'"));
    }

    #[test]
    fn test_validar_sin_duplicados_mismo_tipo_detecta_duplicados() {
        let mut categorias = catalogo_categorias();
        // Agregamos una categoría duplicada con diferente casing y espacios
        categorias.push(Categoria {
            id: "alimentacion_2".to_string(),
            nombre: "  alimentación  ".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: None,
            archivada: false,
        });

        let err = validar_sin_duplicados_mismo_tipo(&categorias)
            .expect_err("Debe fallar al haber categorías duplicadas del mismo tipo");
        assert_eq!(err.campo, "categoria");
        assert!(err
            .mensaje
            .contains("No se permiten categorías duplicadas del mismo tipo"));
    }

    #[test]
    fn test_validar_sin_duplicados_permite_mismo_nombre_en_distintos_tipos() {
        // En diferentes tipos (Gasto vs Ingreso) no cuenta como duplicado del mismo tipo
        let categorias = vec![
            Categoria {
                id: "otros_gasto".to_string(),
                nombre: "Otros".to_string(),
                tipo: TipoCategoria::Gasto,
                id_padre: None,
                archivada: false,
            },
            Categoria {
                id: "otros_ingreso".to_string(),
                nombre: "Otros".to_string(),
                tipo: TipoCategoria::Ingreso,
                id_padre: None,
                archivada: false,
            },
        ];

        assert!(validar_sin_duplicados_mismo_tipo(&categorias).is_ok());
    }

    #[test]
    fn test_validar_categoria_no_repetida() {
        let existentes = catalogo_categorias();

        // Intento de agregar "Transporte" de nuevo en Gasto
        let duplicada = Categoria {
            id: "transporte_nuevo".to_string(),
            nombre: "transporte".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: None,
            archivada: false,
        };
        let err = validar_categoria_no_repetida(&existentes, &duplicada)
            .expect_err("Debe rechazar categoría repetida del mismo tipo");
        assert_eq!(err.campo, "categoria");

        // Agregar una categoría con nombre nuevo en Gasto
        let valida = Categoria {
            id: "viajes".to_string(),
            nombre: "Viajes".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: None,
            archivada: false,
        };
        assert!(validar_categoria_no_repetida(&existentes, &valida).is_ok());
    }

    #[test]
    fn test_creacion_categoria_nueva_valida_nombre_no_vacio() {
        let err = Categoria::nueva("test", "   ", TipoCategoria::Gasto)
            .expect_err("Debe fallar con nombre vacío");
        assert_eq!(err.campo, "categoria");

        let ok = Categoria::nueva("", "Viajes", TipoCategoria::Gasto)
            .expect("Debe generar id a partir del nombre si id está vacío");
        assert_eq!(ok.id, "viajes");
        assert_eq!(ok.nombre, "Viajes");
    }

    #[test]
    fn test_tipo_categoria_from_str_y_display() {
        assert_eq!(
            TipoCategoria::from_str("gasto").unwrap(),
            TipoCategoria::Gasto
        );
        assert_eq!(
            TipoCategoria::from_str("GASTO").unwrap(),
            TipoCategoria::Gasto
        );
        assert_eq!(
            TipoCategoria::from_str("ingreso").unwrap(),
            TipoCategoria::Ingreso
        );
        assert_eq!(
            TipoCategoria::from_str("Ingreso").unwrap(),
            TipoCategoria::Ingreso
        );

        let err = TipoCategoria::from_str("invalido").expect_err("Debe fallar tipo desconocido");
        assert_eq!(err.campo, "tipo");

        assert_eq!(TipoCategoria::Gasto.to_string(), "gasto");
        assert_eq!(TipoCategoria::Ingreso.to_string(), "ingreso");
    }

    #[test]
    fn test_serializacion_categoria() {
        let cat = Categoria {
            id: "salud".to_string(),
            nombre: "Salud".to_string(),
            tipo: TipoCategoria::Gasto,
            id_padre: None,
            archivada: false,
        };
        let json = serde_json::to_string(&cat).unwrap();
        assert!(json.contains("\"id\":\"salud\""));
        assert!(json.contains("\"nombre\":\"Salud\""));
        assert!(json.contains("\"tipo\":\"gasto\""));

        let deserializada: Categoria = serde_json::from_str(&json).unwrap();
        assert_eq!(cat, deserializada);
    }

    #[test]
    fn normalizar_conserva_ñ_y_distingue_de_n() {
        assert_eq!(normalizar_para_comparacion("Año"), "año");
        assert_ne!(
            normalizar_para_comparacion("Año"),
            normalizar_para_comparacion("Ano")
        );
    }

    #[test]
    fn normalizar_cambia_signos_a_espacio() {
        let casos = [
            ("A-B", "a b"),
            ("pan/queso", "pan queso"),
            ("Mercado del Sabado!", "mercado del sabado"),
        ];

        for (entrada, esperado) in casos {
            assert_eq!(
                normalizar_para_comparacion(entrada),
                esperado,
                "entrada: {entrada:?}"
            );
        }
    }

    #[test]
    fn normalizar_quita_espacios_extra() {
        assert_eq!(
            normalizar_para_comparacion("   MERCADO     del sabado"),
            "mercado del sabado"
        );
    }

    #[test]
    fn normalizar_quita_nfd() {
        assert_eq!(normalizar_para_comparacion("cafe\u{0301}"), "cafe");
    }

    #[test]
    fn normalizar_texto_sin_contenido_da_cadena_vacia() {
        assert_eq!(normalizar_para_comparacion("!!!"), "");
        assert_eq!(normalizar_para_comparacion(""), "");
    }

    #[test]
    fn normalizar_trata_piso_como_separador() {
        assert_eq!(normalizar_para_comparacion("otros_gastos"), "otros gastos");
    }

    #[test]
    fn normalizar_idempotente() {
        assert_eq!(
            normalizar_para_comparacion(
                normalizar_para_comparacion("  !!!Paralelepípedo").as_str()
            ),
            normalizar_para_comparacion("  !!!Paralelepípedo")
        );
        assert_eq!(
            normalizar_para_comparacion(normalizar_para_comparacion("A -- B_c").as_str()),
            normalizar_para_comparacion("A -- B_c")
        );
    }

    #[test]
    fn categoria_rechaza_solo_signos() {
        let err = Categoria::nueva("", "!!!", TipoCategoria::Gasto)
            .expect_err("Debe fallar si tiene solo signos");
        assert_eq!(err.campo, "categoria");
        assert!(!err.mensaje.contains("INV-"), "mensaje: {:?}", err.mensaje);
        assert!(!err.mensaje.contains("RF-"), "mensaje: {:?}", err.mensaje);
    }

    fn raiz_gasto(id: &str, nombre: &str) -> Categoria {
        Categoria::nueva(id, nombre, TipoCategoria::Gasto).unwrap()
    }

    fn sub(id: &str, nombre: &str, padre: &Categoria, todas: &[Categoria]) -> Categoria {
        Categoria::nueva_subcategoria(id, nombre, padre, todas).unwrap()
    }

    #[test]
    fn subcategoria_valida_hereda_tipo_y_padre() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let s = sub("mercado", "Mercado", &alim, &[alim.clone()]);
        assert_eq!(s.id_padre.as_deref(), Some("alimentacion"));
        assert_eq!(s.tipo, TipoCategoria::Gasto);
        assert!(!s.archivada);
    }

    #[test]
    fn tercer_nivel_es_rechazado() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let merc = sub("mercado", "Mercado", &alim, &[alim.clone()]);
        let todas = vec![alim, merc.clone()];
        let err = Categoria::nueva_subcategoria("frutas", "Frutas", &merc, &todas).unwrap_err();
        assert_eq!(err.campo, "categoria");
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }

    #[test]
    fn hermanas_con_mismo_nombre_normalizado_son_rechazadas() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let merc = sub("mercado", "Mercado", &alim, &[alim.clone()]);
        let todas = vec![alim.clone(), merc];
        for nombre in ["mercado", " MERCADO ", "Mércado"] {
            let r = Categoria::nueva_subcategoria("otro", nombre, &alim, &todas);
            assert!(r.is_err(), "debía rechazar {nombre:?}");
        }
    }

    #[test]
    fn mismo_nombre_bajo_padres_distintos_es_valido() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let hogar = raiz_gasto("hogar", "Hogar");
        let merc = sub("mercado", "Mercado", &alim, &[alim.clone(), hogar.clone()]);
        let todas = vec![alim, hogar.clone(), merc];
        assert!(Categoria::nueva_subcategoria("mercado_h", "Mercado", &hogar, &todas).is_ok());
    }

    #[test]
    fn raiz_y_subcategoria_con_mismo_nombre_no_son_hermanas() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let todas = vec![alim.clone()];
        assert!(Categoria::nueva_subcategoria("alim_sub", "Alimentación", &alim, &todas).is_ok());
    }

    #[test]
    fn tipo_declarado_distinto_al_del_padre_es_rechazado() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let r = validar_alta_en_jerarquia(
            "x",
            "Extra",
            TipoCategoria::Ingreso,
            Some("alimentacion"),
            &[alim],
        );
        assert!(r.is_err());
    }

    #[test]
    fn padre_inexistente_es_rechazado() {
        let r = validar_alta_en_jerarquia("x", "Extra", TipoCategoria::Gasto, Some("nada"), &[]);
        assert!(r.is_err());
    }

    #[test]
    fn padre_archivado_no_admite_subcategorias_y_archivado_se_hereda() {
        let mut alim = raiz_gasto("alimentacion", "Alimentación");
        let merc = sub("mercado", "Mercado", &alim, &[alim.clone()]);
        alim.archivada = true;
        let todas = vec![alim.clone(), merc.clone()];
        assert!(esta_archivada(&merc, &todas));
        assert!(Categoria::nueva_subcategoria("delivery", "Delivery", &alim, &todas).is_err());
    }

    #[test]
    fn id_repetido_es_rechazado() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let r = Categoria::nueva_subcategoria("alimentacion", "Mercado", &alim, &[alim.clone()]);
        assert!(r.is_err());
    }

    #[test]
    fn json_anterior_sin_id_padre_se_lee_y_se_escribe_identico() {
        let viejo = r#"{"id":"salud","nombre":"Salud","tipo":"gasto"}"#;
        let cat: Categoria = serde_json::from_str(viejo).unwrap();
        assert_eq!(cat.id_padre, None);
        assert!(!cat.archivada);
        assert_eq!(serde_json::to_string(&cat).unwrap(), viejo);
    }

    #[test]
    fn grupos_duplicados_se_detectan_y_se_apagan_al_archivar() {
        let alim = raiz_gasto("alimentacion", "Alimentación");
        let a = sub("m_a", "Mercado", &alim, &[alim.clone()]);
        let mut b = a.clone();
        b.id = "m_b".to_string();
        let mut todas = vec![alim, a, b];
        assert_eq!(
            grupos_hermanas_duplicadas(&todas),
            vec![vec!["m_a".to_string(), "m_b".to_string()]]
        );
        todas[2].archivada = true;
        assert!(grupos_hermanas_duplicadas(&todas).is_empty());
    }

    #[test]
    fn eliminar_con_uso_se_rechaza_y_ofrece_archivar() {
        let c = raiz_gasto("delivery", "Delivery");
        assert!(validar_eliminacion(&c, false).is_ok());
        let err = validar_eliminacion(&c, true).unwrap_err();
        assert!(err.mensaje.contains("archivarla"));
        assert!(!err.mensaje.contains("INV-") && !err.mensaje.contains("RF-"));
    }
}
