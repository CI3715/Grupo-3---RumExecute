import test from "node:test";
import assert from "node:assert/strict";
import {
  obtenerUrlBaseApi,
  resolverUrlBaseApi,
  URL_API_PRODUCCION_DEFECTO,
} from "../src/services/configApi.ts";

test("E10-M2.3: la URL por defecto de producción usa HTTPS y nunca localhost", () => {
  assert.equal(URL_API_PRODUCCION_DEFECTO, "https://grupo-3-rumexecute.onrender.com");
  assert.ok(URL_API_PRODUCCION_DEFECTO.startsWith("https://"));
  assert.ok(!URL_API_PRODUCCION_DEFECTO.includes("localhost"));
  assert.ok(!URL_API_PRODUCCION_DEFECTO.includes("127.0.0.1"));
});

test("E10-M2.3: resolverUrlBaseApi limpia espacios, barras finales y valores vacíos", () => {
  assert.equal(resolverUrlBaseApi(undefined), URL_API_PRODUCCION_DEFECTO);
  assert.equal(resolverUrlBaseApi(""), URL_API_PRODUCCION_DEFECTO);
  assert.equal(resolverUrlBaseApi("   "), URL_API_PRODUCCION_DEFECTO);
  assert.equal(
    resolverUrlBaseApi("  https://api.ejemplo.com///  "),
    "https://api.ejemplo.com"
  );
  assert.equal(typeof obtenerUrlBaseApi(), "string");
  assert.ok(obtenerUrlBaseApi().startsWith("https://"));
});
