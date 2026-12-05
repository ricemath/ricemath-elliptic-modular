I will fix the reported XLL direct-header failures within the assigned checkout.
I will read the repository plan and XLL checks before making the smallest source changes.
I will run the focused XLL validation and tools/gate.sh to check for regressions.
No fixture, dependency, or task-plan changes are intended.
The affected files already included stddef.h after project headers; moved it first to make the standard size_t provider visible before transitive includes. Focused clang-tidy is reproducing the original failure.
