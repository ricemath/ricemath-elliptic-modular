import { EllipticModularError, STATUS } from "../../wasm/js/elliptic-modular.js";
import type { LoadedModule } from "../../wasm/js/elliptic-modular.js";

/** Excel error codes that the custom functions raise. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Builds the error that Excel shows; part 4 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let loaded: LoadedModule | undefined;

const defaultFactory: ErrorFactory = (code, message) => {
  const error = new Error(`${code} ${message}`);
  error.name = code;
  return error;
};

let factory: ErrorFactory = defaultFactory;

/** Stores the loaded wasm module. */
export function setEngine(module: LoadedModule): void {
  loaded = module;
}

/** Returns the loaded wasm module; throws before `setEngine`. */
export function engine(): LoadedModule {
  if (loaded === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return loaded;
}

/** Replaces the factory that builds Excel errors. */
export function setErrorFactory(next: ErrorFactory): void {
  factory = next;
}

function describe(error: EllipticModularError): string {
  const input = error.input === "" ? "" : `input ${error.input}: `;
  return `${input}${error.reason}`;
}

/** Runs `fn`; maps a wrapper error to an Excel error, and lets other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!(error instanceof EllipticModularError)) {
      throw error;
    }
    // The wrapper preserves the C argument position above the low-byte error kind.
    const kind = error.status & 255;
    const numeric = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE;
    throw factory(numeric ? "#NUM!" : "#VALUE!", describe(error));
  }
}

/** Builds the Excel error that fills a cell of a result row. */
export function excelError(code: ExcelErrorCode, message: string): Error {
  return factory(code, message);
}

/** Reads a standard deviation cell: an empty cell counts as 0, text gives NaN (a refused call). */
export function stdDevOf(cell: unknown): number {
  if (typeof cell === "number") return cell;
  if (cell === undefined || cell === null || cell === "") return 0;
  return Number.NaN;
}

/** Throws the Excel error `code` for an input that the add-in refuses before the module runs. */
export function refuse(code: ExcelErrorCode, message: string): never {
  throw factory(code, message);
}
