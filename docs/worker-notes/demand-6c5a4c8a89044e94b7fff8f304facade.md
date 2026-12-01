Implement four to six task guides using the README links and existing specs.
Pair every Rust example with a public-API integration test.
Keep all numerical claims tied to the validation report and specs.
Run the focused example tests and the declared project gate.
Selected the first five README tasks; added a failing guide/example parity test before writing pages. CodeGraph has no relevant function index, so use local specs and rustdoc.
Guide parity test failed as expected on absent pages. Wrote five guides and matching example bodies; accuracy numbers are read from the existing report. Next: format and focused tests.
All five numerical examples passed. Parity caught rustfmt wrapping; copied formatted bodies back into guides and included both theta sensitivity terms from C10.
Gate found clippy format_collect in the parity check; replaced it with direct string appends. Corrected extraction for a wrapped Rust test signature.
Focused tests now pass: nine tests, including all five examples and exact-body parity. Gate continues; its lint stage reports existing baseline mismatches in unrelated files, left unchanged.
Complete: five guides, five runnable examples, and exact-body parity check. Nine focused tests pass; gate ended GATE GREEN, including no_std host tests and microcontroller build. Existing unrelated lint baseline mismatches remain; all new local links and page lengths checked.
