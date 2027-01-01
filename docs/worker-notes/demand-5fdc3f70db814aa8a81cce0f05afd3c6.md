I will read the repository plan and the named function sources before writing the six explanations.
I will preserve the requested checker and connect it through the gate parts.
I will run focused documentation checks; the factory owns the full gate run.
I will keep source changes limited to what the task requires.
The supplied checker fails on exactly the six requested names before the explanations exist; no deferred list is needed.
All six texts and the gate fragment are written. The plain-words checker, page checks, user-text checks, and shell syntax check pass; focused Rust tests now verify the page contract and checker registration.
The mw-test wrapper passed a pytest-only collect option to cargo and failed before running tests. I am using the repository's focused offline cargo command for tests/plain_words.rs instead.
The three Rust tests pass in 0.15 seconds, including the supplied checker self-test and all 124 function pages. The gate fragment, existing page checks, user-text checks, formatting, parts check, and whitespace check pass. The full gate remains assigned to factory merge tests.
