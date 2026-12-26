Plan: read AGENTS.md, inspect perl/fortran/cobol/excel-xll for curve fns, add missing over C header.
Found: perl pure-Perl (no C binding); fortran/cobol/xll bind C. Checking generators.
fortran binding written in src; next test curve.f90 + fpm.toml + gate.sh + README
fortran test written; building
Fortran binding + test/curve.f90 pass (9793 cases). Next: fortran README, then xll, cobol, perl, coverage test
Remaining time short: doing Fortran README + Rust coverage test, then stop PARTIAL (perl, cobol, xll not done)
Fortran README+coverage test+changelog done; stopping PARTIAL
