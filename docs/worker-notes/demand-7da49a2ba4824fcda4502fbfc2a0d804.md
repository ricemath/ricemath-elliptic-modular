Worker notes, licence texts task (ELLIPTIC-PACKAGES-CARRY-LICENCE-TEXTS, revision 3)

- Plan: the branch already has the notices tool, NOTICE section, and package copies (commit 0fade936).
- Review failure: go/NOTICE differs from root NOTICE (TestLicenceFilesEqualRoot). Fix: copy root NOTICE to go/NOTICE.
- Then check NOTICE with the --check step, libm licence line, and the Go licence test. Gate not run in full (time limit).
- Done: go/NOTICE copied from root; `go test -run TestLicence` ok; `third_party_notices.py --check` exit 0; packaging cp lines present. python/pyproject.toml has no license-files field, so nothing added there.
- Last line: committing now; the whole gate is left to the factory.
