# demand-9a1aaa4d notes
Plan: read AGENTS.md, inspect 21 missed mutant sites, write tests in tests/mutants_7_complete_modular_group.rs (and cfg(test) modules for private fns), document equivalents in docs/mutants/7-complete-modular-group.md, run gate.
- cargo mutants run needs approval in this session: working from the task list with hand mutations.
- bit sweeps (20000 q and m, f64 and f32) show nome /->*, ellipe and jacobi eps*a->eps/a give identical bits: equivalent. Killing matrix_integer shift mutants next.
- killed 2 (matrix_integer line 95), 19 documented equivalent; running gate.
