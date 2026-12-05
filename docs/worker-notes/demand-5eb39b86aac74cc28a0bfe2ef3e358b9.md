I will reproduce the reported XLL gate failure and identify its cause.
I will keep changes within the XLL task scope, plus these required worker notes.
I will use the repository gate and focused harness checks to verify the fix.
I will preserve the authorized branch and avoid git writes or external services.
Reproducing the XLL clang-tidy step directly before editing; the harness and registration source are the affected files.
Clang-tidy, cppcheck, and syntax checks pass; running the full GCC analyzer compile and the repository gate to reproduce the reported failure.
