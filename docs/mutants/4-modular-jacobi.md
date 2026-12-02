Previously missed: 19; killed by this row: pending verification; equivalent: pending verification.

Mutation validation is in progress. Production code is unchanged.

The timeout at `src/jacobi.rs:110:11` changes `j -= 1` to `j /= 1`: the reverse `while j >= 1` loop has no iteration cap, and division by one never changes a positive index; the forward 30-step limit does not protect this loop. No production fix belongs to this row.
