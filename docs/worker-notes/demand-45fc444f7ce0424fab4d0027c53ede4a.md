# Worker notes: Fortran binding
- Plan: generate fortran/src/ricemath_elliptic.f90 (iso_c_binding wrappers over the C header) and fortran/test/check.f90 (replays the cases of r/tests/c_reference.c, compares with the C output).
- fpm is not installed on this machine: the build is checked with gfortran directly; the gate step uses fpm in a copy of fortran/.
- Then README (adapted from r/README.md), check_pages.py, Languages lines, under-construction.md.
