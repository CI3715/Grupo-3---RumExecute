use std::collections::HashSet;

use crate::dominio::categoria::{catalogo_categorias, esta_archivada, Categoria};
use crate::dominio::evento::EventoLibro;

/// Reconstruye el catálogo actual de categorías (fábrica + creadas + renombradas + archivadas - eliminadas)
/// mediante replay determinista de todos los eventos del libro (E9-M2.1).
pub(crate) fn proyectar_categorias(eventos: &[EventoLibro]) -> Vec<Categoria> {
    let mut categorias = catalogo_categorias();
    let mut ids_eventos_vistos = HashSet::new();
    let mut archivadas: HashSet<String> = HashSet::new();

    for evento in EventoLibro::ordenar_determinista(eventos) {
        if !ids_eventos_vistos.insert(evento.id()) {
            continue;
        }
        match evento {
            EventoLibro::CategoriaCreada { datos, .. } => {
                if !categorias.iter().any(|c| c.id == datos.id_categoria) {
                    categorias.push(Categoria {
                        id: datos.id_categoria.clone(),
                        nombre: datos.nombre.clone(),
                        tipo: datos.tipo,
                        id_padre: datos.id_padre.clone(),
                        archivada: false,
                    });
                }
            }
            EventoLibro::CategoriaRenombrada { datos, .. } => {
                if let Some(cat) = categorias.iter_mut().find(|c| c.id == datos.id_categoria) {
                    cat.nombre = datos.nombre_nuevo.clone();
                }
            }
            EventoLibro::CategoriaArchivada { datos, .. } => {
                archivadas.insert(datos.id_categoria.clone());
            }
            EventoLibro::CategoriaEliminada { datos, .. } => {
                categorias.retain(|c| c.id != datos.id_categoria);
            }
            _ => {}
        }
    }

    for cat in &mut categorias {
        if archivadas.contains(&cat.id) {
            cat.archivada = true;
        }
    }

    categorias
}

/// Devuelve solo las categorías activas (no archivadas ni con padre archivado).
pub(crate) fn categorias_activas(eventos: &[EventoLibro]) -> Vec<Categoria> {
    let todas = proyectar_categorias(eventos);
    todas
        .iter()
        .filter(|c| !esta_archivada(c, &todas))
        .cloned()
        .collect()
}

/// Verifica si una categoría (o cualquiera de sus subcategorías) ha sido usada en movimientos
/// o presupuestos en algún evento histórico del libro.
pub(crate) fn categoria_esta_en_uso(
    id_categoria: &str,
    categorias: &[Categoria],
    eventos: &[EventoLibro],
) -> bool {
    let mut ids_relacionados: HashSet<&str> = HashSet::new();
    ids_relacionados.insert(id_categoria);
    for cat in categorias {
        if cat.id_padre.as_deref() == Some(id_categoria) {
            ids_relacionados.insert(cat.id.as_str());
        }
    }

    for evento in eventos {
        match evento {
            EventoLibro::MovimientoRegistrado { datos, .. } => {
                if let Some(cat) = &datos.categoria {
                    if ids_relacionados.contains(cat.id.as_str()) {
                        return true;
                    }
                }
            }
            EventoLibro::PresupuestoDefinido { datos, .. } => {
                if ids_relacionados.contains(datos.id_categoria.as_str()) {
                    return true;
                }
            }
            _ => {}
        }
    }

    false
}
