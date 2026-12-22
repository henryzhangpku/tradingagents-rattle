#!/usr/bin/env bash
set -euo pipefail
# Supply the official pinned upstream checkout and AnTT binary.
# Optional third argument supplies the independently built antt-core.
if [[ $# -lt 2 || $# -gt 3 ]]; then
  echo "usage: $0 /path/to/rattle /path/to/antt [/path/to/antt-core]" >&2
  exit 2
fi
upstream="$(cd "$1" && pwd)"
checker="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
core=""
if [[ $# == 3 ]]; then core="$(cd "$(dirname "$3")" && pwd)/$(basename "$3")"; fi
pin=3237c1496bb7566637d2bacf51c67d8c984d4e56
[[ "$(git -C "$upstream" rev-parse HEAD)" == "$pin" ]]
[[ -z "$(git -C "$upstream" status --porcelain --untracked-files=no)" ]]
here="$(cd "$(dirname "$0")" && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/src"
cp "$here/Lib.antt" "$scratch/src/Lib.antt"
python3 - "$upstream" "$scratch/antt-project.json" <<'PY'
import json, os, sys
up, output = sys.argv[1:]
with open(output, "w") as f:
    json.dump({"name":"Drawdown","mounts":{
        "std":os.path.join(up,"antt/lib"),
        "native":os.path.join(up,"antt/lib/native")},
        "native-extensions":["nat"]}, f)
PY
cd "$scratch"
export ANTT_CACHE_DIR="$scratch/cache"
mkdir -p "$ANTT_CACHE_DIR"
"$checker" check -j 1 src
"$checker" report --no-cache src/Lib.antt > report.json
python3 - <<'PY'
import json
x=json.load(open("report.json"))
assert x["verdict"]=="accepted", x["verdict"]
assert x["holes"]=={"declarations":0,"goals":0}, x["holes"]
assert not x["trust"]["assumed"], x["trust"]["assumed"]
assert x["trust"]["native_extensions"]==["nat"], x["trust"]["native_extensions"]
assert not x["trust"].get("elaboration_from_cache", [])
assert len(x["declarations"])==17, len(x["declarations"])
print("17 declarations accepted, no holes or assumed axioms; native nat extension trusted")
PY
if [[ -n "$core" ]]; then
  "$core" --allow-native-ext nat --show Drawdown.append_monotonic "$ANTT_CACHE_DIR"
else
  echo "Independent kernel recheck not requested"
fi
# Change just the one expected output from 2000 to 1999.
python3 - <<'PY'
from pathlib import Path
p=Path("src/Lib.antt")
s=p.read_text()
assert s.count(" ≡ 2000\n")==1
p.write_text(s.replace(" ≡ 2000\n"," ≡ 1999\n"))
PY
export ANTT_CACHE_DIR="$scratch/negative-cache"
mkdir -p "$ANTT_CACHE_DIR"
set +e
"$checker" check -j 1 src > negative.log 2>&1
rc=$?
set -e
cat negative.log
[[ "$rc" == 1 ]]
grep -q 'TypeMismatch: in `rebound`' negative.log
grep -q 'Path ℕ 2000 1999' negative.log
grep -q '16 declaration(s) admitted, 1 rejected, 0 with holes' negative.log
echo "Negative control correctly rejected as a theorem mismatch."
