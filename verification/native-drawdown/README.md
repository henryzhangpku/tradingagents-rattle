# Native Rattle: checked drawdown arithmetic

This is a separate, formally checked native x86-64 Linux example. It proves
contracts of a chronological maximum-drawdown **update** in nonnegative integer
basis points and of four synthetic examples. It is not a proof of the existing
floating-point browser executable, the full research loop, or arbitrary inputs
to the existing risk function.

## What the checker establishes

- `peak_after` returns the maximum of peak and close, with a positive peak.
- `loss_bps` returns the exact mathematical floor of
  `(peak - close) * 10000 / peak`, between 0 and 10,000 bps.
- `worst_after` returns the exact maximum of the prior drawdown and the new
  loss, so it cannot decrease and remains bounded by 10,000 bps.
- Four `#[total]` example functions each prove their returned value.

The price argument bounds (positive peak, nonnegative closes, no more than
10^12 units, and prior worst loss no more than 10,000 bps) prevent machine
integer overflow and division by zero. The example paths have positive closes,
one shared integer price unit, no leverage or cash flows. This is a checked
step, not a general native proof of a list fold or of peak/trough dates. The
separate [mathematical specification](../mathematical-drawdown/) proves the
bound and append monotonicity of the unbounded natural-number list model.

## Synthetic cross-checks

| Closes | Exact loss (bps) | Native floored magnitude (bps) | Portable/WASM signed display |
| --- | ---: | ---: | ---: |
| 100, 110, 88, 99, 105 | 2000 | 2000 | -20.00% |
| 100, 110, 99, 99, 105 | 1000 | 1000 | -10.00% |
| 100000, 99666, 99661 | 33.9 | 33 | -0.34% |
| 100, 120, 108, 120, 108 | 1000 | 1000 | -10.00% |

The third path distinguishes a floor in integer basis points from a signed
floating-point percent rounded to two decimals. The existing portable and
WASM results were executed for all four paths; the published browser binary
matched the checked-out WASM byte for byte. The existing risk function reports
the first occurrence when exactly tied; the native kernel doesn't return dates.
These are synthetic arithmetic fixtures, never market performance.

## Reproduce

Follow the official [Rattle source-build instructions](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle)
at upstream commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`. Use x86-64 Linux
with AVX2, the documented compiler dependencies and Bazel 9.3.1 (as pinned in
`.bazelversion`). Build the native compiler first. In a scratch copy of this
folder (do not add your absolute checkout path to version control), create
`MODULE.bazel` using the official outside-module pattern:

```python
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/absolute/path/to/upstream/rattle/rattle")
```

Then run from that copy:

```sh
bazel --batch build --jobs=2 --local_resources=cpu=2 --local_resources=memory=10000 :drawdown
./bazel-bin/drawdown
python3 compare.py ./bazel-bin/drawdown
```

Expected executable output:

```text
Synthetic maximum drawdown (basis points): 2000, 1000, 33, 1000
```

For a negative control in the scratch copy, change exactly the postcondition
of `rebound` from `result ≡ 2000` to `result ≡ 1999`, build the same target,
and require failure on the return goal; no binary from a failed build should be
trusted. Restore the source, rebuild and rerun the positive result.

## Verified evidence (2026-12-22)

- The official compiler bootstrap's stages 4 and 5 matched byte for byte
  (compiler SHA256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`).
- The normal checked Bazel build completed successfully with a theorem and verdict
  for `drawdown` and the standard library; no `--unproved` or `proved=False`.
  The executable matched its verdict output byte for byte and returned all
  four expected values.
- The false 1999-bps postcondition was rejected on the `rebound` returns goal.
  The checker exhibited the actual return value 2000. Restoring the correct
  condition made the normal build pass and the executable run again.
- The standard-library/compiler trust boundary is described in the upstream
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
  Rattle's compiler itself is not proved. The native arithmetic contracts use
  the official verifier's meaning of natural numbers, under its documented
  runtime and backend assumptions. The printing main is unconfined for IO; the
  arithmetic functions carry total contracts. No claim is made that the
  WebAssembly build, Rust floating-point code, or trading system is verified.
