# Results

One directory per published comparison, named after what it measures (for example
`v4.36.0-slean.1.3.0/` for a release against stock Lean v4.36.0). Each holds:

- the result file of every toolchain, `<label>.json`, as written by `lean-bench run --out-dir`;
- `compare.txt` and `compare.json`, from `lean-bench compare <base.json> <other.json> --json compare.json`;
- `README.md`: the machine, the toolchains (exact releases), the exact commands, and the table.

Results come from toolchains anyone can install (published releases). Each README says how often
every benchmark ran (`--runs`), and what else used the machine during the measurement.
