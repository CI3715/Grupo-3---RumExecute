use crate::aplicacion::proyeccion_categorias::proyectar_categorias;
use crate::aplicacion::puertos::{ErrorRepositorio, RepositorioLibro};
use crate::dominio::categoria::{esta_archivada, Categoria, TipoCategoria};

#[derive(Debug)]
pub enum ErrorListarCategorias {
    Repositorio(ErrorRepositorio),
}

impl From<ErrorRepositorio> for ErrorListarCategorias {
    fn from(e: ErrorRepositorio) -> Self {
        ErrorListarCategorias::Repositorio(e)
    }
}

/// Lista todas las categorías disponibles (incluyendo las de fábrica, subcategorías y creadas por el usuario).
pub fn listar_categorias(
    repo: &dyn RepositorioLibro,
) -> Result<Vec<Categoria>, ErrorListarCategorias> {
    let eventos = repo.listar_eventos()?;
    Ok(proyectar_categorias(&eventos))
}

/// Lista únicamente las categorías activas del tipo especificado (Gasto o Ingreso).
pub fn listar_categorias_por_tipo(
    repo: &dyn RepositorioLibro,
    tipo: TipoCategoria,
) -> Result<Vec<Categoria>, ErrorListarCategorias> {
    let todas = listar_categorias(repo)?;
    Ok(todas
        .iter()
        .filter(|c| c.tipo == tipo && !esta_archivada(c, &todas))
        .cloned()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dominio::evento::{DatosCategoriaCreada, EventoLibro};
    use crate::infraestructura::memoria_repo::RepositorioLibroEnMemoria;
    use chrono::{TimeZone, Utc};

    #[test]
    fn devuelve_categorias_de_fabrica_mas_creadas() {
        let mut repo = RepositorioLibroEnMemoria::nuevo();

        // Inicialmente solo las 11 de fábrica
        let iniciales = listar_categorias(&repo).unwrap();
        assert_eq!(iniciales.len(), 11);

        // Agregamos una categoría creada
        let evento = EventoLibro::nuevo_categoria_creada(
            "evt-cat",
            Utc.with_ymd_and_hms(2026, 10, 24, 12, 0, 0)
                .single()
                .unwrap(),
            "disp-local",
            DatosCategoriaCreada {
                id_categoria: "cripto".to_string(),
                nombre: "Criptomonedas".to_string(),
                tipo: TipoCategoria::Ingreso,
                id_padre: None,
            },
        );
        repo.guardar(evento).unwrap();

        let actualizadas = listar_categorias(&repo).unwrap();
        assert_eq!(actualizadas.len(), 12);
        assert!(actualizadas.iter().any(|c| c.nombre == "Criptomonedas"));

        // Filtrado por tipo
        let ingresos = listar_categorias_por_tipo(&repo, TipoCategoria::Ingreso).unwrap();
        assert_eq!(ingresos.len(), 5); // 4 de fábrica + 1 creada
    }
}
