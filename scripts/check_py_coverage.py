"""Coverage gate for the Python bindings crate (nuc-py), measured through the Python tests.

Usage: python scripts/check_py_coverage.py lcov.info crates/nuc-py/src

PyO3's #[pymethods] macro generates a wrapper function per getter and special method
(names contain "__pymethod_"). For frozen classes Python calls a direct path instead, so these
wrappers never run. They are macro code, not ours: this script ignores them and the
"#[pymethods]" lines they are attributed to (ADR 0005). Everything else must be at 100 % of lines
and functions. Generic or duplicate copies of one function count as covered if any copy ran.
"""

import sys
from collections import defaultdict
from pathlib import Path


def main(lcov_path: str, src_dir: str) -> int:
    src = str(Path(src_dir).resolve())
    lines: dict[tuple[str, int], int] = defaultdict(int)
    funcs: dict[tuple[str, str], int] = defaultdict(int)
    file = None
    for raw in Path(lcov_path).read_text().splitlines():
        if raw.startswith("SF:"):
            file = raw[3:] if raw[3:].startswith(src) else None
        elif file is None:
            continue
        elif raw.startswith("DA:"):
            no, hits = raw[3:].split(",")[:2]
            text = Path(file).read_text().splitlines()[int(no) - 1].strip()
            if text != "#[pymethods]":
                lines[(file, int(no))] = max(lines[(file, int(no))], int(hits))
        elif raw.startswith("FNDA:"):
            hits, name = raw[5:].split(",", 1)
            if "__pymethod_" not in name:
                # Strip the crate hash, so copies of one function from two builds merge.
                key = name.split("_", 3)[-1]
                funcs[(file, key)] = max(funcs[(file, key)], int(hits))
    if not lines:
        print(f"no coverage data for {src}")
        return 1
    missed_lines = sorted(k for k, v in lines.items() if v == 0)
    missed_funcs = sorted(k for k, v in funcs.items() if v == 0)
    print(f"nuc-py: {len(lines) - len(missed_lines)}/{len(lines)} lines, "
          f"{len(funcs) - len(missed_funcs)}/{len(funcs)} functions")
    for f, no in missed_lines:
        print(f"  not run: {f}:{no}")
    for f, name in missed_funcs:
        print(f"  not run: {f}: {name}")
    return 1 if missed_lines or missed_funcs else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
