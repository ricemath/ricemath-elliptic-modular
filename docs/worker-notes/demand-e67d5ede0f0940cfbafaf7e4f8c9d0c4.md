Continue the existing batch implementation and preserve its acceptance criteria.
Resolve the retained language coverage merge conflict using the repository's generated-file rules.
Refactor C batch tests to pass the existing lint checks without exceptions or weaker checks.
Run focused batch tests and relevant gate steps; the full gate belongs to the factory.
Reproduced C lint failures; split batch cases into helpers and use copied integer bits; retained both sides of coverage conflict. Next run strict C checks and batch tests.
clang-tidy now passes; GCC strict compilation passes. cppcheck flagged the empty input array as uninitialized; initialized storage and rerun. Coverage checker and merge self-tests pass.
