use std::sync::Mutex;

use serde::Serialize;
use tauri::State;

use crate::aplicacion::cambiar_moneda_base::{
    cambiar_moneda_base as ejecutar_cambiar_moneda_base, ErrorCambiarMonedaBase,
};
use crate::aplicacion::consultar_patrimonio::{
    consultar_patrimonio as ejecutar_consultar_patrimonio, ErrorConsultarPatrimonio,
};
use crate::aplicacion::consultar_evolucion_patrimonio::{
    consultar_evolucion_patrimonio as ejecutar_consultar_evolucion_patrimonio,
    EntradaEvolucionPatrimonio, ErrorEvolucionPatrimonio, InformeEvolucionPatrimonioDto,
};
use crate::aplicacion::consultar_evolucion_mensual::{
    consultar_evolucion_mensual as ejecutar_consultar_evolucion_mensual,
    EntradaEvolucionMensual, ErrorEvolucionMensual, InformeEvolucionMensualDto,
};
use crate::aplicacion::corregir_movimiento::{
    corregir_movimiento as ejecutar_corregir_movimiento, EntradaCorregirMovimiento,
    ErrorCorregirMovimiento,
};
use crate::aplicacion::crear_categoria::{
    crear_categoria as ejecutar_crear_categoria, EntradaCrearCategoria, ErrorCrearCategoria,
};
use crate::aplicacion::crear_cuenta::{
    crear_cuenta as ejecutar_crear_cuenta, EntradaCrearCuenta, ErrorCrearCuenta,
};
use crate::aplicacion::crear_moneda::{crear_moneda as ejecutar_crear_moneda, ErrorCrearMoneda};
use crate::aplicacion::dto::{
    CambiarMonedaBaseDto, ConsultarPatrimonioEntrada, CrearMonedaDto, EliminarTasaDto,
    ListarHistorialTasasEntrada, PatrimonioDto, RegistrarTasaDto, ResultadoMonedaBaseDto,
    ResultadoMonedaDto, ResultadoOperacionDto, ResultadoTasaDto, TasaCambioDto,
};
use crate::aplicacion::eliminar_tasa::{
    eliminar_tasa as ejecutar_eliminar_tasa, ErrorEliminarTasa,
};
use crate::aplicacion::gestionar_categorias::{
    archivar_categoria as ejecutar_archivar_categoria,
    crear_subcategoria as ejecutar_crear_subcategoria,
    eliminar_categoria as ejecutar_eliminar_categoria,
    listar_categorias_arbol as ejecutar_listar_categorias_arbol,
    renombrar_categoria as ejecutar_renombrar_categoria, ArbolCategoriasDto,
    EntradaArchivarCategoria, EntradaCrearSubcategoria, EntradaEliminarCategoria,
    EntradaRenombrarCategoria, ErrorGestionCategoria,
};
use crate::aplicacion::listar_categorias::{
    listar_categorias as ejecutar_listar_categorias, ErrorListarCategorias,
};
use crate::aplicacion::listar_cuentas::{
    listar_cuentas as ejecutar_listar_cuentas, ErrorListarCuentas, ResumenCuentas,
};
use crate::aplicacion::listar_historial_tasas::{
    listar_historial_tasas as ejecutar_listar_historial_tasas, ErrorListarHistorialTasas,
};
use crate::aplicacion::listar_monedas::{self as ejecutar_listar_monedas, ErrorListarMonedas};
use crate::aplicacion::obtener_detalle_cuenta::{
    obtener_detalle_cuenta as ejecutar_obtener_detalle_cuenta, DetalleCuenta,
    ErrorObtenerDetalleCuenta,
};
use crate::aplicacion::presupuestos::{
    definir_presupuesto as ejecutar_definir_presupuesto,
    quitar_presupuesto as ejecutar_quitar_presupuesto,
    consultar_presupuestos_mes as ejecutar_consultar_presupuestos_mes,
    EntradaDefinirPresupuesto,
    EntradaQuitarPresupuesto,
    EntradaConsultarPresupuestosMes,
    ResumenPresupuestoDto,
    ErrorPresupuesto,
};
use crate::aplicacion::registrar_movimiento::{
    registrar_movimiento as ejecutar_registrar_movimiento,
    registrar_movimiento_con_avisos as ejecutar_registrar_movimiento_con_avisos,
    EntradaRegistrarMovimiento,
    ErrorRegistrarMovimiento,
    ResultadoRegistrarMovimiento,
};
use crate::aplicacion::registrar_tasa::{
    registrar_tasa as ejecutar_registrar_tasa, ErrorRegistrarTasa,
};
use crate::aplicacion::consultar_gasto_por_categoria::{
    consultar_gasto_por_categoria as ejecutar_consultar_gasto_por_categoria,
    EntradaInformeGastoCategoria,
    InformeGastoCategoriaDto,
    ErrorInformeGastoCategoria,
};
use crate::aplicacion::sugerir_categoria::{
    sugerir_categoria as ejecutar_sugerir_categoria,
    EntradaSugerirCategoria,
    ErrorSugerirCategoria,
};
use crate::aplicacion::obtener_moneda_base::obtener_moneda_base as ejecutar_obtener_moneda_base;

use crate::dominio::sugerencia::SugerenciaCategoria;
use crate::dominio::categoria::Categoria;
use crate::dominio::cuenta::Cuenta;
use crate::dominio::errores::ErrorDominio;
use crate::dominio::moneda::Moneda;
use crate::dominio::movimiento::Movimiento;
use crate::dominio::presupuesto::PresupuestoMensual;
use crate::infraestructura::sistema::{GeneradorIdUuid, RelojSistema};
use crate::infraestructura::gestor_libros::{CoordinadorSesion, EstadoLibros};

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum ErrorComando {
    Validacion(ErrorDominio),
    Tecnico(String),
}

#[tauri::command]
pub fn listar_monedas(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<Moneda>, String> {
    let repositorio = repositorio
        .lock()
        .map_err(|error| format!("No se pudo acceder al libro local: {error}"))?;

    repositorio.verificar_generacion(generacion_libro)?;

    let repositorio = repositorio.repositorio()?;

    ejecutar_listar_monedas::listar_monedas_registradas(&*repositorio).map_err(
        |error| match error {
            ErrorListarMonedas::Dominio(error) => error.to_string(),
            ErrorListarMonedas::Repositorio(error) => error.0,
        },
    )
}

#[tauri::command]
pub fn obtener_moneda_base(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<String, String> {
    let estado = repositorio
        .lock()
        .map_err(|error| format!("No se pudo acceder al libro local: {error}"))?;

    estado.verificar_generacion(generacion_libro)?;

    let repo = estado.repositorio()?;

    ejecutar_obtener_moneda_base(&*repo).map_err(|error| error.0)
}

#[tauri::command]
pub fn crear_moneda(
    entrada: CrearMonedaDto,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64
) -> Result<ResultadoMonedaDto, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_crear_moneda(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(|error| {
        match error {
            ErrorCrearMoneda::Validacion(error) => ErrorComando::Validacion(error),
            ErrorCrearMoneda::Repositorio(error) => ErrorComando::Tecnico(error.0),
        }
    })
}

#[tauri::command]
pub fn cambiar_moneda_base(
    nuevo_codigo: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoMonedaBaseDto, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    let entrada = CambiarMonedaBaseDto { nuevo_codigo };
    ejecutar_cambiar_moneda_base(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(
        |error| match error {
            ErrorCambiarMonedaBase::Validacion(error) => ErrorComando::Validacion(error),
            ErrorCambiarMonedaBase::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn registrar_tasa(
    entrada: RegistrarTasaDto,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoTasaDto, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_registrar_tasa(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(|error| {
        match error {
            ErrorRegistrarTasa::Validacion(error) => ErrorComando::Validacion(error),
            ErrorRegistrarTasa::Repositorio(error) => ErrorComando::Tecnico(error.0),
        }
    })
}

#[tauri::command]
pub fn eliminar_tasa(
    id_tasa: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoOperacionDto, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    let entrada = EliminarTasaDto { id_tasa };
    ejecutar_eliminar_tasa(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(|error| {
        match error {
            ErrorEliminarTasa::Validacion(error) => ErrorComando::Validacion(error),
            ErrorEliminarTasa::Repositorio(error) => ErrorComando::Tecnico(error.0),
        }
    })
}

#[tauri::command]
pub fn listar_historial_tasas(
    entrada: ListarHistorialTasasEntrada,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<TasaCambioDto>, ErrorComando> {
    let repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio().map_err(ErrorComando::Tecnico)?;

    ejecutar_listar_historial_tasas(&*repositorio, entrada).map_err(|error| match error {
        ErrorListarHistorialTasas::Validacion(error) => ErrorComando::Validacion(error),
        ErrorListarHistorialTasas::Repositorio(error) => ErrorComando::Tecnico(error.0),
    })
}

#[tauri::command]
pub fn consultar_patrimonio(
    fecha_consulta: Option<String>,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<PatrimonioDto, ErrorComando> {
    let repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio().map_err(ErrorComando::Tecnico)?;

    let entrada = ConsultarPatrimonioEntrada { fecha_consulta };
    ejecutar_consultar_patrimonio(&*repositorio, &RelojSistema, entrada).map_err(
        |error| match error {
            ErrorConsultarPatrimonio::Validacion(error) => ErrorComando::Validacion(error),
            ErrorConsultarPatrimonio::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn consultar_evolucion_patrimonio(
    entrada: EntradaEvolucionPatrimonio,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<InformeEvolucionPatrimonioDto, ErrorComando> {
    let repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio().map_err(ErrorComando::Tecnico)?;

    ejecutar_consultar_evolucion_patrimonio(&*repositorio, &RelojSistema, entrada).map_err(
        |error| match error {
            ErrorEvolucionPatrimonio::Validacion(error) => ErrorComando::Validacion(error),
            ErrorEvolucionPatrimonio::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn consultar_evolucion_mensual(
    entrada: EntradaEvolucionMensual,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<InformeEvolucionMensualDto, ErrorComando> {
    let repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio().map_err(ErrorComando::Tecnico)?;

    ejecutar_consultar_evolucion_mensual(&*repositorio, &RelojSistema, entrada).map_err(
        |error| match error {
            ErrorEvolucionMensual::Validacion(error) => ErrorComando::Validacion(error),
            ErrorEvolucionMensual::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn listar_cuentas(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResumenCuentas, String> {
    let repositorio = repositorio
        .lock()
        .map_err(|error| format!("No se pudo acceder al libro local: {error}"))?;

    repositorio.verificar_generacion(generacion_libro)?;

    let repositorio = repositorio.repositorio()?;

    ejecutar_listar_cuentas(&*repositorio).map_err(|error| match error {
        ErrorListarCuentas::Dominio(error) => error.to_string(),
        ErrorListarCuentas::Repositorio(error) => error.0,
    })
}

#[tauri::command]
pub fn crear_cuenta(
    entrada: EntradaCrearCuenta,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Cuenta, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_crear_cuenta(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(|error| {
        match error {
            ErrorCrearCuenta::Validacion(error) => ErrorComando::Validacion(error),
            ErrorCrearCuenta::Repositorio(error) => ErrorComando::Tecnico(error.0),
        }
    })
}

#[tauri::command]
pub fn registrar_movimiento(
    entrada: EntradaRegistrarMovimiento,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Movimiento, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_registrar_movimiento(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(
        |error| match error {
            ErrorRegistrarMovimiento::Validacion(error) => ErrorComando::Validacion(error),
            ErrorRegistrarMovimiento::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn registrar_movimiento_con_avisos(
    entrada: EntradaRegistrarMovimiento,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoRegistrarMovimiento, ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|error| {
            ErrorComando::Tecnico(format!(
                "No se puede acceder al libro local: {error}"
            ))
        })?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_registrar_movimiento_con_avisos(
        &mut *repositorio,
        &RelojSistema,
        &mut ids,
        entrada,
    )
    .map_err(|error| match error {
        ErrorRegistrarMovimiento::Validacion(error) => {
            ErrorComando::Validacion(error)
        }
        ErrorRegistrarMovimiento::Repositorio(error) => {
            ErrorComando::Tecnico(error.0)
        }
    })
}

#[tauri::command]
pub fn corregir_movimiento(
    entrada: EntradaCorregirMovimiento,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Movimiento, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_corregir_movimiento(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(
        |error| match error {
            ErrorCorregirMovimiento::Validacion(error) => ErrorComando::Validacion(error),
            ErrorCorregirMovimiento::Repositorio(error) => ErrorComando::Tecnico(error.0),
        },
    )
}

#[tauri::command]
pub fn obtener_detalle_cuenta(
    id_cuenta: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<DetalleCuenta, ErrorComando> {
    let repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio().map_err(ErrorComando::Tecnico)?;

    ejecutar_obtener_detalle_cuenta(&*repositorio, &id_cuenta).map_err(|error| match error {
        ErrorObtenerDetalleCuenta::Dominio(error) => ErrorComando::Validacion(error),
        ErrorObtenerDetalleCuenta::Repositorio(error) => ErrorComando::Tecnico(error.0),
    })
}

#[tauri::command]
pub fn crear_categoria(
    entrada: EntradaCrearCategoria,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Categoria, ErrorComando> {
    let mut repositorio = repositorio.lock().map_err(|error| {
        ErrorComando::Tecnico(format!("No se pudo acceder al libro local: {error}"))
    })?;

    repositorio
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repositorio = repositorio.repositorio_mut().map_err(ErrorComando::Tecnico)?;
    let mut ids = GeneradorIdUuid;

    ejecutar_crear_categoria(&mut *repositorio, &RelojSistema, &mut ids, entrada).map_err(|error| {
        match error {
            ErrorCrearCategoria::Validacion(error) => ErrorComando::Validacion(error),
            ErrorCrearCategoria::Repositorio(error) => ErrorComando::Tecnico(error.0),
        }
    })
}

#[tauri::command]
pub fn listar_categorias(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<Categoria>, String> {
    let repositorio = repositorio
        .lock()
        .map_err(|error| format!("No se pudo acceder al libro local: {error}"))?;

    repositorio.verificar_generacion(generacion_libro)?;

    let repositorio = repositorio.repositorio()?;

    ejecutar_listar_categorias(&*repositorio).map_err(|error| match error {
        ErrorListarCategorias::Repositorio(error) => error.0,
    })
}

#[tauri::command]
pub fn listar_categorias_arbol(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ArbolCategoriasDto, String> {
    let estado = repositorio
        .lock()
        .map_err(|e| format!(
            "No se pudo acceder al libro local: {e}"
        ))?;
    
    estado.verificar_generacion(generacion_libro)?;


    let repo = estado.repositorio()?;

    ejecutar_listar_categorias_arbol(&*repo).map_err(|e| format!("{e:?}"))
}

#[tauri::command]
pub fn crear_subcategoria(
    entrada: EntradaCrearSubcategoria,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Categoria, ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(
            e.to_string()
        ))?;
    
    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_crear_subcategoria(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        entrada
    )
        .map_err(error_gestion_categoria)
}

#[tauri::command]
pub fn renombrar_categoria(
    id_categoria: String,
    nuevo_nombre: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Categoria, ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(
            e.to_string()
        ))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_renombrar_categoria(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        EntradaRenombrarCategoria { 
            id_categoria,
            nuevo_nombre
        },
    )
    .map_err(error_gestion_categoria)
}

#[tauri::command]
pub fn archivar_categoria(
    id_categoria: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_archivar_categoria(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        EntradaArchivarCategoria { id_categoria },
    )
    .map_err(error_gestion_categoria)
}

#[tauri::command]
pub fn eliminar_categoria(
    id_categoria: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_eliminar_categoria(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        EntradaEliminarCategoria { id_categoria },
    )
    .map_err(error_gestion_categoria)
}

#[tauri::command]
pub fn definir_presupuesto(
    entrada: EntradaDefinirPresupuesto,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<PresupuestoMensual, ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_definir_presupuesto(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        entrada,
    )
    .map_err(error_presupuesto)
}

#[tauri::command]
pub fn quitar_presupuesto(
    id_categoria: String,
    mes_desde: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<(), ErrorComando> {
    let mut estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio_mut()
        .map_err(ErrorComando::Tecnico)?;

    let mut ids = GeneradorIdUuid;

    ejecutar_quitar_presupuesto(
        &mut *repo,
        &RelojSistema,
        &mut ids,
        EntradaQuitarPresupuesto {
            id_categoria,
            mes_inicio: Some(mes_desde),
        },
    )
    .map_err(error_presupuesto)
}

#[tauri::command]
pub fn consultar_presupuestos_mes(
    entrada: EntradaConsultarPresupuestosMes,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<ResumenPresupuestoDto>, ErrorComando> {
    let estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio()
        .map_err(ErrorComando::Tecnico)?;

    ejecutar_consultar_presupuestos_mes(
        &*repo,
        &RelojSistema,
        entrada,
    )
    .map_err(error_presupuesto)
}

#[tauri::command]
pub fn consultar_gasto_por_categoria(
    entrada: EntradaInformeGastoCategoria,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<InformeGastoCategoriaDto, ErrorComando> {
    let estado = repositorio
        .lock()
        .map_err(|e| ErrorComando::Tecnico(e.to_string()))?;

    estado
        .verificar_generacion(generacion_libro)
        .map_err(ErrorComando::Tecnico)?;

    let repo = estado
        .repositorio()
        .map_err(ErrorComando::Tecnico)?;

    ejecutar_consultar_gasto_por_categoria(
        &*repo,
        &RelojSistema,
        entrada,
    )
    .map_err(|error| match error {
        ErrorInformeGastoCategoria::Validacion(error) => {
            ErrorComando::Validacion(error)
        }
        ErrorInformeGastoCategoria::Repositorio(error) => {
            ErrorComando::Tecnico(error.0)
        }
    })
}

#[tauri::command]
pub fn sugerir_categoria(
    texto: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Option<SugerenciaCategoria>, String> {
    let estado = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder al libro local: {e}"))?;

    estado.verificar_generacion(generacion_libro)?;

    let repo = estado.repositorio()?;

    ejecutar_sugerir_categoria(
        &*repo,
        EntradaSugerirCategoria { texto },
    )
    .map_err(|error| match error {
        ErrorSugerirCategoria::Repositorio(error) => error.0,
    })
}

// --- Comandos de Autenticación y Sesión ---

#[tauri::command]
pub async fn registrar_usuario(
    entrada: crate::infraestructura::cliente_auth::EntradaRegistro,
) -> Result<crate::infraestructura::cliente_auth::DatosUsuario, String> {
    crate::infraestructura::cliente_auth::peticion_registro(entrada).await
}

#[tauri::command]
pub async fn iniciar_sesion(
    entrada: crate::infraestructura::cliente_auth::EntradaLogin,
    repositorio: State<'_,  Mutex<EstadoLibros>>,
    coordinador: State<'_, CoordinadorSesion>,
) -> Result<crate::infraestructura::cliente_auth::RespuestaSesion, String> {
    crate::infraestructura::servicio_sesion::iniciar_sesion(
        entrada,
        repositorio.inner(),
        coordinador.inner(),
    )
    .await
}

#[tauri::command]
pub async fn obtener_perfil_propio(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    coordinador: State<'_, CoordinadorSesion>,
) -> Result<crate::infraestructura::cliente_auth::DatosUsuario, String> {
    crate::infraestructura::servicio_sesion::restaurar_sesion(
        repositorio.inner(),
        coordinador.inner(),
    )
    .await
}

#[tauri::command]
pub async fn cerrar_sesion(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    coordinador: State<'_, CoordinadorSesion>,
) -> Result<(), String> {
    crate::infraestructura::servicio_sesion::cerrar_sesion(
        &repositorio,
        &coordinador,
    )
    .await
}

#[tauri::command]
pub fn obtener_token_sesion(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Option<String>, String> {
    let estado = repositorio
        .lock()
        .map_err(|_| "No se pudo acceder al gestor de libros.".to_string())?;
    estado.verificar_generacion(generacion_libro)?;
    estado.repositorio()?;
    crate::infraestructura::cliente_auth::obtener_token_keyring()
}

// ============================================================================
// Comandos de Sincronización, Elección de Cuentas y Cola Offline (Entrega 7)
// ============================================================================

use crate::aplicacion::puertos::Reloj;

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ResultadoElegirCuentaDto {
    pub grupo_id: String,
    pub cuenta_id: String,
    pub partes_aplicadas: usize,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ResultadoSincronizacionDto {
    pub eventos_aplicados: usize,
    pub partes_pendientes: usize,
    pub nuevo_cursor: i64,
    pub quedan_mas: bool,
    pub operaciones_offline_despachadas: usize,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ResultadoDespachoColaDto {
    pub total_procesadas: usize,
    pub exitosas: usize,
    pub con_error: usize,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct EntradaEncolarGastoDto {
    pub grupo_id: String,
    pub concepto: String,
    pub monto: String,
    pub pagador_id: String,
    pub regla_division: String,
    pub participantes: Vec<String>,
    pub valores: Option<std::collections::HashMap<String, String>>,
}

#[tauri::command]
pub fn elegir_cuenta_grupo(
    grupo_id: String,
    cuenta_id: String,
    moneda_cuenta: String,
    moneda_grupo: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoElegirCuentaDto, String> {
    let momento_actual = RelojSistema.ahora();
    let mut repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio_mut()?;

    let partes_aplicadas = repo
        .asignar_cuenta_grupo(
            &grupo_id,
            &cuenta_id,
            &moneda_cuenta,
            &moneda_grupo,
            momento_actual,
            "app-desktop",
        )
        .map_err(|e| e.0)?;

    Ok(ResultadoElegirCuentaDto {
        grupo_id,
        cuenta_id,
        partes_aplicadas,
    })
}

#[tauri::command]
pub async fn sincronizar_cambios(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    coordinador: State<'_, CoordinadorSesion>,
    generacion_libro: u64,
) -> Result<ResultadoSincronizacionDto, String> {
    let _permiso = coordinador.bloqueo.read().await;

    // Obtiene el token del usuario
    let token = crate::infraestructura::cliente_auth::obtener_token_keyring()?
        .ok_or_else(|| "No hay una sessión activa.".to_string())?;

    // Verificar que la solicitud pertenece al libro esperado.
    let generacion_inicial = {
        let estado = repositorio
            .lock()
            .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_libro)?;
        estado.repositorio()?;

        generacion_libro
    };

    // Despachar la cola offline del mismo perfil
    let despacho = despachar_cola_offline_interno(
        &repositorio,
        generacion_inicial,
        &token,
    )
    .await?;

    // Obtener el cursor local del libro original
    let cursor_local = {
        let estado = repositorio
            .lock()
            .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_inicial)?;

        let repo = estado.repositorio()?;
        repo.obtener_ultimo_cursor().map_err(|e| e.0)?
    };

    // Consultar cambios al servidor
    let cambios_servidor =
        crate::infraestructura::cliente_sync::peticion_obtener_cambios(
            cursor_local,
            &token,
        )
        .await?;

    // Aplicar el lote atómicamente en SQLite si seguimos usando el mismo perfil
    let momento_actual = RelojSistema.ahora();

    let resultado = {
        let mut estado = repositorio
            .lock()
            .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_inicial)?;

        let repo = estado.repositorio_mut()?;

        repo.aplicar_lote_cambios(
            &cambios_servidor.eventos,
            cambios_servidor.nuevo_cursor,
            momento_actual,
            "app-desktop",
        )
        .map_err(|e| e.0)?
    };

    Ok(ResultadoSincronizacionDto {
        eventos_aplicados: resultado.eventos_aplicados,
        partes_pendientes: resultado.partes_pendientes,
        nuevo_cursor: resultado.nuevo_cursor,
        quedan_mas: cambios_servidor.quedan_mas,
        operaciones_offline_despachadas: despacho.exitosas,
    })
}

#[tauri::command]
pub fn reiniciar_cursor(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<ResultadoOperacionDto, String> {
    let mut repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio_mut()?;
    repo.reiniciar_cursor().map_err(|e| e.0)?;

    Ok(ResultadoOperacionDto { exito: true })
}

async fn despachar_cola_offline_interno(
    repositorio: &State<'_, Mutex<EstadoLibros>>,
    generacion_esperada: u64,
    token: &str,
) -> Result<ResultadoDespachoColaDto, String> {
    let elementos = {
        let estado = repositorio
            .lock()
            .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_esperada)?;

        let repo = estado.repositorio()?;
        repo.listar_cola_offline().map_err(|e| e.0)?
    };

    let total = elementos.len();
    let mut exitosas = 0;
    let mut con_error = 0;

    for op in elementos {
        if op.estado == "ENVIADO" {
            continue;
        }

        //Comprobar antes de iniciar la petición HTTP.
        {
            let estado = repositorio
                .lock()
                .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

            estado.verificar_generacion(generacion_esperada)?;
        }

        // No se mantiene el Mutex bloqueado durante HTTP
        let resultado_envio =
            crate::infraestructura::cliente_sync::peticion_enviar_gasto_offline(
                &op,
                token,
            )
            .await;
            
        // Recupera el estado y comprueba la generación
        let mut estado = repositorio
            .lock()
            .map_err(|e| format!("No se puedo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_esperada)?;

        let repo = estado.repositorio_mut()?;

        match resultado_envio {
            Ok(_) => {
                repo.eliminar_cola_offline(&op.id)
                    .map_err(|e| e.0)?;
                exitosas += 1;
            }
            Err(e) => {
                repo.actualizar_estado_cola_offline(
                    &op.id,
                    "ERROR",
                    Some(&e)
                )
                .map_err(|e| e.0)?;

                con_error += 1;
            }
        }
    }

    Ok(ResultadoDespachoColaDto {
        total_procesadas: total,
        exitosas,
        con_error,
    })
}

#[tauri::command]
pub async fn despachar_cola_offline(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    coordinador: State<'_, CoordinadorSesion>,
    generacion_libro: u64,
) -> Result<ResultadoDespachoColaDto, String> {
    let _permiso = coordinador.bloqueo.read().await;

    let token = crate::infraestructura::cliente_auth::obtener_token_keyring()?
        .ok_or_else(|| "No hay una sesión activa.".to_string())?;

    let generacion_inicial = {
        let estado = repositorio
            .lock()
            .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

        estado.verificar_generacion(generacion_libro)?;
        estado.repositorio()?;

        generacion_libro
    };

    despachar_cola_offline_interno(
        &repositorio,
        generacion_inicial,
        &token,
    )
    .await
}

#[tauri::command]
pub fn encolar_gasto_offline(
    entrada: EntradaEncolarGastoDto,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<crate::infraestructura::sqlite_repo::OperacionGastoOffline, String> {
    let momento_actual = RelojSistema.ahora();
    let op = crate::infraestructura::sqlite_repo::OperacionGastoOffline {
        id: uuid::Uuid::new_v4().to_string(),
        idempotency_key: uuid::Uuid::new_v4().to_string(),
        grupo_id: entrada.grupo_id,
        concepto: entrada.concepto,
        monto: entrada.monto,
        pagador_id: entrada.pagador_id,
        regla_division: entrada.regla_division,
        participantes: entrada.participantes,
        valores: entrada.valores,
        creado_en: momento_actual.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true),
        estado: "PENDIENTE".to_string(),
        error_mensaje: None,
    };

    let mut repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio_mut()?;
    repo.encolar_gasto_offline(&op).map_err(|e| e.0)?;

    Ok(op)
}

#[tauri::command]
pub fn listar_cola_offline(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<crate::infraestructura::sqlite_repo::OperacionGastoOffline>, String> {
    let repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio()?;
    repo.listar_cola_offline().map_err(|e| e.0)
}

#[tauri::command]
pub fn listar_partes_pendientes(
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Vec<crate::infraestructura::sqlite_repo::PartePendienteLocal>, String> {
    let repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio()?;
    repo.listar_partes_pendientes().map_err(|e| e.0)
}

#[tauri::command]
pub fn obtener_cuenta_grupo(
    grupo_id: String,
    repositorio: State<'_, Mutex<EstadoLibros>>,
    generacion_libro: u64,
) -> Result<Option<crate::infraestructura::sqlite_repo::CuentaPorGrupo>, String> {
    let repo = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder a la BD local: {e}"))?;

    repo.verificar_generacion(generacion_libro)?;

    let repo = repo.repositorio()?;
    repo.obtener_cuenta_grupo(&grupo_id).map_err(|e| e.0)
}

#[tauri::command]
pub fn obtener_contexto_libro(
    repositorio: State<'_, Mutex<EstadoLibros>>,
) -> Result<crate::infraestructura::gestor_libros::ContextoLibro, String> {
    let estado = repositorio
        .lock()
        .map_err(|e| format!("No se pudo acceder al gestor: {e}"))?;

    estado.contexto_libro()
}

fn error_gestion_categoria(error: ErrorGestionCategoria) -> ErrorComando {
    match error {
        ErrorGestionCategoria::Validacion(error) => ErrorComando::Validacion(error),
        ErrorGestionCategoria::Repositorio(error) => ErrorComando::Tecnico(error.0),
    }
}

fn error_presupuesto(error: ErrorPresupuesto) -> ErrorComando {
    match error {
        ErrorPresupuesto::Validacion(error) => {
            ErrorComando::Validacion(error)
        }
        ErrorPresupuesto::Repositorio(error) => {
            ErrorComando::Tecnico(error.0)
        }
    }
}

/// Devuelve la versión exacta del paquete (`CARGO_PKG_VERSION`), idéntica en todas las plataformas.
#[tauri::command]
pub fn obtener_version_app() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::obtener_version_app;

    #[test]
    fn obtener_version_app_coincide_con_cargo_pkg_version() {
        let version = obtener_version_app();
        assert!(!version.trim().is_empty());
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
    }
}