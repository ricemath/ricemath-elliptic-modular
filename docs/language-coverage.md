# Language coverage

Each language folder of this library should have the same functions as the C header. A check in the
gate compares the names in the header with the names in each folder. When a function is not in a
language for a technical reason, the reason is in the table below, so that a user can read it. The
functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt`; each list only
becomes shorter. A language with no gap has no file.

tools/language_gaps/LANGUAGE.txt: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
tools/language_gaps.txt or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

| language | function | reason |
| --- | --- | --- |
