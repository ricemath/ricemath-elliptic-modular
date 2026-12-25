# Benchmarks

Time per call of the plain scalar functions, measured at the head that added `benches/plain_calls.rs`.
These numbers are the base for the uncertainty work: a caller who passes no uncertainty must see no
slower call.

## Method

- Command: `cargo bench --offline --bench plain_calls` (release profile, `f64`, no dependency).
- Each function is called 200 000 times per round with arguments spread over 0.05 to 0.95
  (`jacobi_sn_cn_dn` uses `u = 0.7`). The result goes through `black_box`.
- The table gives the median of 7 rounds, in nanoseconds per call. One thread, nothing else heavy running.
- Compiler: Rust 1.100.0. CPU: one x86-64 server core at 2.8 GHz. Values vary by about 20 % between runs.

## Result at this head

| Function | Time per call (ns) |
| --- | --- |
| `ellipk` | 27 |
| `jacobi_sn_cn_dn` | 260 |
| `nome` | 35 |
