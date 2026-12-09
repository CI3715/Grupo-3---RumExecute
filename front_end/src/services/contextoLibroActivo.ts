/** Contexto sincronizado con AuthContext. No contiene tokens ni credenciales. */
export interface ContextoLibroActivo {
  generacion: number;
  usuario_id: string | null;
}

let contexto: ContextoLibroActivo | null = null;

export function establecerContextoLibroActivo(nuevo: ContextoLibroActivo | null): void {
  contexto = nuevo;
}

export function obtenerContextoLibroActivo(): ContextoLibroActivo | null {
  return contexto;
}
