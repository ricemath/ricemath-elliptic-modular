# Table calls

Each result is defined by one call of the corresponding scalar function, in input order.
The wrapper introduces no mathematical formula or constants. Equal lengths are checked
before writing; failed elements receive NaN, and the first scalar error is returned.
No arithmetic is reordered and no fused operation is introduced.

## ellipk_batch

Calls `ellipk` for each input. See [ellipk](../benchmarks.md) for the SIMD decision.

## ellipe_batch

Calls `ellipe` for each input. See [ellipe](../benchmarks.md) for the SIMD decision.

## nome_batch

Calls `nome` for each input. See [nome](../benchmarks.md) for the SIMD decision.

## parameter_from_nome_batch

Calls `parameter_from_nome` for each input. See [parameter_from_nome](../benchmarks.md) for the SIMD decision.

