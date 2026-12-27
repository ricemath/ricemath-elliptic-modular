Worker notes, licence texts task (ELLIPTIC-PACKAGES-CARRY-LICENCE-TEXTS, revision 3)

- Plan: the branch already has the notices tool, NOTICE section, and package copies (commit 0fade936).
- Review failure: go/NOTICE differs from root NOTICE (TestLicenceFilesEqualRoot). Fix: copy root NOTICE to go/NOTICE.
- Then check NOTICE with the --check step, libm licence line, and the Go licence test. Gate not run in full (time limit).
