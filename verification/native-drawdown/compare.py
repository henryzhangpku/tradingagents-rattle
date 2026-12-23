#!/usr/bin/env python3
"""Exact pairwise maximum on ordered synthetic closes; no market data."""
from fractions import Fraction
import subprocess
import sys

CASES = [
    ("rebound", [100, 110, 88, 99, 105], 2000),
    ("milder", [100, 110, 99, 99, 105], 1000),
    ("rounding boundary", [100000, 99666, 99661], 33),
    ("tied troughs", [100, 120, 108, 120, 108], 1000),
]


def exact_drawdown_bps(closes):
    assert closes and all(p > 0 for p in closes)
    return max(
        Fraction(max(0, peak - trough) * 10000, peak)
        for i, peak in enumerate(closes)
        for trough in closes[i:]
    )


floors = []
for name, prices, expected in CASES:
    exact = exact_drawdown_bps(prices)
    floor = exact.numerator // exact.denominator
    assert floor == expected, (name, exact, expected)
    floors.append(floor)
    print(f"{name}: exact={exact} bps, floor={floor} bps")

if len(sys.argv) == 2:
    output = subprocess.check_output([sys.argv[1]], text=True).strip()
    expected = "Synthetic maximum drawdown (basis points): " + ", ".join(map(str, floors))
    assert output == expected, (output, expected)
    print("Native output matches exact reference after floor.")
elif len(sys.argv) != 1:
    raise SystemExit("usage: compare.py [path/to/verified/native/binary]")
