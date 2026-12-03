This row adds a runnable WebAssembly example and checks its documented output.
I will inspect the wrapper and gate, then update only the six named task files.
I will run the example, prove that a changed output number fails, and restore it.
I will run the project gate and record results here; the launcher handles commits.
The target and Node 22 are installed. The new gate comparison fails because example.mjs does not yet exist, proving the initial failing check. CodeGraph has no relevant indexed source, so task files are read directly.
