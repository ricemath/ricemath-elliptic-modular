I will add the pure-Perl distribution scaffold and the requested Perl gate checks.
I will preserve all existing gate steps and limit changes to the named paths and this required record.
I will start with the distribution test, demonstrate its initial failure, and then add the scaffold.
I will run focused Perl checks and the project gate, recording any unavailable optional tools.
The initial prove run failed on the missing module as intended; adding the six distribution files and a core-only skip path for Test2 absence.
The scaffold now passes all nine distribution assertions and severity-3 perlcritic; the gate checks were appended without changing existing steps. Starting the full gate and checking optional-tool absence separately.
