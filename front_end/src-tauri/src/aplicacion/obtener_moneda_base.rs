use crate::aplicacion::proyeccion_monedas::moneda_base_desde_eventos;
use crate::aplicacion::puertos::{ErrorRepositorio, RepositorioLibro};

pub fn obtener_moneda_base(
    repo: &dyn RepositorioLibro,
) -> Result<String, ErrorRepositorio> {
    let eventos = repo.listar_eventos()?;
    Ok(moneda_base_desde_eventos(&eventos).as_str().to_string())
}