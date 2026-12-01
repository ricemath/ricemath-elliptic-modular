Release CI task: add the tag/manual workflow and platform run instructions.
Read repository rules, plan, and gate before choosing workflow commands.
Keep implementation changes in the two assigned files; this required note records progress.
Validate workflow structure and run tools/gate.sh without publishing or pushing.
Confirmed the new-file check fails before implementation; added the workflow and docs. No C API exists on base. Streamed gate output replaces logfile reading to obey the standing rule; the base has no matching ordinary C smoke command to reuse.
Workflow YAML parses and acceptance assertions pass; all eight Bash run steps pass bash -n. Gate linting and standard Rust tests passed; waiting for no_std tests and documentation checks. Remote runners cannot be exercised locally.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including no_std tests and the installed thumb target build. YAML structure, Bash syntax, and whitespace checks passed; GitHub runner execution remains for a release/manual run. Only workflow, platform docs, and this required worker note were authored.
