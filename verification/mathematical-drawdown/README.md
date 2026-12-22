# A checked mathematical specification for maximum drawdown

This isolated AnTT specification computes the **positive** magnitude of maximum
drawdown in integer basis points. Each step updates the running peak and the
worst loss so far, flooring the loss to a whole basis point. It is intended for
chronological positive closes in a common integer scale without cash flows or
leverage. It is **not** a proof of the existing floating-point Rust/Rattle/WASM
implementation or a native Rattle executable.

The claims are:
- the loss and final drawdown lie between 0 and 10,000 basis points;
- appending any finite suffix of prices cannot reduce the maximum drawdown;
- 100,110,88,99,105 and 100,110,99,99,105 both have final gain 500 bps
  but maximum drawdowns 2,000 and 1,000 bps respectively;
- a monotonically rising example has zero drawdown.

These are synthetic arithmetic examples, not market performance.

## Reproduce the check

Use the official [Rattle repository](https://github.com/anthropics/rattle) at
commit `3237c1496bb7566637d2bacf51c67d8c984d4e56`, on a supported Linux build
environment. Build the AnTT command-line checker and optional independent kernel
using its pinned Rust toolchain and locked dependencies:

```sh
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
cd rattle/antt
cargo build --release --locked -p antt -p antt-core
cd ../..
# From this project, supply the paths to the above checkout and binaries.
./verification/mathematical-drawdown/verify.sh /path/to/rattle \
  /path/to/rattle/antt/target/release/antt \
  /path/to/rattle/antt/target/release/antt-core
```

The script uses a fresh cache, then checks without cache and inspects the report;
it also changes the expected 2,000 bps result to 1,999 in a temporary copy and
requires an actual theorem mismatch. It never changes the checked source.

## Evidence and limits

On x86-64 Linux, the official pinned checker built by the Rattle bootstrap
accepted all 17 declarations (zero rejected, zero holes). Its no-cache report
was accepted, recorded no assumed axioms, and declared the `nat` native
extension as trusted. The intentionally false statement was rejected with
`Path ℕ 2000 1999` versus `Path ℕ 2000 2000`. Native arithmetic is part of the
checker trust boundary; this is not a proof of that extension or of a compiler.
The independently built `antt-core --allow-native-ext nat --show Drawdown.append_monotonic` rechecked the cached theorem and reported `passed`, `axioms: none`, with 83 items using an answer from native code among 1,150 dependency items. The complete verification script, including that recheck and the negative control, exited successfully on 2026-12-22. Both checker binaries came from the pinned official source checkout.

The existing browser implementation remains unchanged; floating-point equivalence,
native Rattle contract compilation and the generated executable are separate tasks.
