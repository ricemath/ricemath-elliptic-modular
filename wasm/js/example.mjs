import {readFile} from "node:fs/promises";
import {load, EllipticModularError} from "./elliptic-modular.js";

const module = await load(await readFile(process.argv[2]));
console.log("ellipk:", module.f64.ellipk(0.5));
console.log("nome:", module.f64.nome(0.5));
console.log("jacobiSnCnDn f32:", JSON.stringify(module.f32.jacobiSnCnDn(0.3, 0.5)));
console.log("theta3:", JSON.stringify(module.f64.theta3(0.2, 0.1, 0.1, 0)));
console.log("reduceTau:", JSON.stringify(module.f64.reduceTau(0.2, 0.3)));
try {
  module.f64.ellipk(2);
  throw new Error("ellipk(2) unexpectedly succeeded");
} catch (error) {
  if (!(error instanceof EllipticModularError)) throw error;
  console.log(`ellipk error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
