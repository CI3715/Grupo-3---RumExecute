"use client";

import { useLibro } from "../../context/LibroContext";
import VistaRespaldo from "../../views/respaldo/VistaRespaldo";

export default function PaginaRespaldo() {
  const { recargarTodoLibro } = useLibro();

  return <VistaRespaldo onLibroActualizado={recargarTodoLibro} />;
}
