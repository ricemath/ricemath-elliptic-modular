Inspect the existing theta derivative change and the reported function budget.
Reduce newly introduced functions by reusing existing helpers or consolidating code.
Run focused Rust tests and the declared gate; preserve protected files.
Focused tests passed before the refactor. Merged validation into the existing theta evaluator and inlined the single-use independent series check to remove two functions.
Gate found the merged evaluator four lines over the Clippy limit; simplified its real-valued initial sum without changing arithmetic. The diff now adds eight function definitions.
