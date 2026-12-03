Plan: add wasm/ member (C ABI, thread-local state), calls of complete and jacobi (25 functions), docs/wasm.md.
Numbering per owner answer: C export order 0..27, then appended core functions 28.. (calls the Rust core directly).
Function count is 46 here (28 C + 18 appended), not 53: the 53 of the task text does not match the code; part 2 adds the rest.
