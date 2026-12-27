# Worker notes ELLIPTIC-C-LIBRARY-NAME-HAS-NO-BUILD-FOLDER
- Plan: add capi/build.rs (SONAME / install_name), capi/tests/ soname test, workflow steps in c-release.yml, doc line, changelog line.
- Keep edits small (size s). Run only focused checks, not full gate.
- Added build.rs, capi/tests/soname.rs, workflow steps, doc line, changelog. Running focused tests.
- Focused tests pass: soname (2), c_release_workflow (5). Next: fmt check, commit.
