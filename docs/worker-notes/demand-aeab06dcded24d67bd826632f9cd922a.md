Release CI task: add the tag/manual workflow and platform run instructions.
Read repository rules, plan, and gate before choosing workflow commands.
Keep implementation changes in the two assigned files; this required note records progress.
Validate workflow structure and run tools/gate.sh without publishing or pushing.
Confirmed the new-file check fails before implementation; added the workflow and docs. No C API exists on base. Streamed gate output replaces logfile reading to obey the standing rule; the base has no matching ordinary C smoke command to reuse.
