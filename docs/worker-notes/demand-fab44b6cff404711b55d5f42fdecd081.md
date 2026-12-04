I will resolve the merge conflict in docs/c-api.md while preserving both branches additions.
I will inspect the conflict and the relevant API declarations to confirm the combined documentation.
I will run the declared project gate and report its result.
I will leave Git metadata untouched for the launcher.
Resolved the count conflict to 46 functions plus automorphy_factor; verified distinct table entries and retained E2 and all merged additions. The full project gate is next.
The first table-count check mishandled pipes in mathematical notation; the corrected check passes with 47 distinct entries including automorphy_factor. Gate is running.
The resolved document has no remaining combined diff. Gate lint checks pass; workspace tests are compiling.
Rust workspace and no_std tests pass. C smoke reports 399 checks; the documented C example passes against static and shared libraries. Gate continues through language ports.
Gate stopped at staticcheck because its default cache is read-only. I will rerun the unchanged gate with XDG_CACHE_HOME redirected to writable /tmp storage.
The cache redirection works: Go staticcheck and golangci-lint pass with zero issues. Gate is running Go race tests.
Go race tests and benchmarks pass. Gate now checks cross builds; no source changes beyond the document conflict resolution are needed.
Go cross builds, 342 Perl tests, 5546 WebAssembly fixture rows, and 56 Python tests pass. MATLAB gate checks are running.
Final: the full gate exits successfully with GATE GREEN using XDG_CACHE_HOME=/tmp/elliptic-eta-cache. All conflict markers are removed; both branches documentation additions remain, and Git metadata was not modified.
