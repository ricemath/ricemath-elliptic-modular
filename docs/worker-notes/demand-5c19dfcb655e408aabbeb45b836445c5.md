I will resolve the retained number-form coverage failures without changing the task plan or existing API behavior.
First I will read the repository rules and plan, then resolve the coverage report merge conflict.
I will reproduce the focused failures, repair the coverage handling, and run the applicable tests and lint checks.
The full project gate is reserved for the factory as required by this session.
Resolved the coverage report conflict by retaining both the number-form deferrals and the worksheet ABI exclusions. The retained Rust coverage check currently filters only f32 names; I am reproducing that failure before repairing its documented-form handling.
