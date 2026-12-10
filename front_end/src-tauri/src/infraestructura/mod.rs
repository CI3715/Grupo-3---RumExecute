pub mod almacen_secretos_keyring;
pub mod cifrador_libro;
pub mod cliente_auth;
pub mod cliente_sync;
pub mod config_api;
pub mod gestor_libros;
pub mod memoria_repo;
pub mod serializador_libro;
pub mod servicio_sesion;
pub mod sistema;
pub mod sqlite_repo;
pub mod transporte_carpeta;
pub mod transporte_git;
pub mod transporte_memoria;

#[cfg(test)]
mod contrato_repo;

#[cfg(test)]
mod pruebas_entrega4_sqlite;
