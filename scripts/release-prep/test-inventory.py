#!/usr/bin/env python3
"""Kiem ke ten test tinh theo nhanh de chung minh gop khong lam mat test.

Voi moi ref: liet ke (tep, ten) cua test Rust (#[test], #[tokio::test]), test don vi Node (test/it trong src, scripts) va
test Playwright (test( trong test/e2e, tinh theo chu viet, chua mo rong vong lap). Roi so tap ten cua ref gop voi hop tap
cua origin/main va cac nhanh thanh phan: ten nao co o thanh phan ma khong co o ban gop thi in ra.
  python3 scripts/release-prep/test-inventory.py --merged release/prep-1 [--json out.json]
Ghi chu: day la kiem ke ten viet trong ma nguon, khong thay cho so test chay thuc te (xem bao cao).
"""
import argparse, json, os, re, subprocess, sys
sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import plan  # noqa: E402

RUST = re.compile(r'#\[(?:[\w]+::)?test(?:\([^\]]*\))?\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)')
JS = re.compile(r'''\b(?:test|it)(?:\.(?:only|skip|fixme))?\(\s*(["'`])((?:\\.|(?!\1).)*)\1''')


def sh(*a):
    return subprocess.run(a, text=True, capture_output=True, check=True).stdout


def inventory(ref):
    files = sh("git", "ls-tree", "-r", "--name-only", ref).split("\n")
    rust, unit, e2e = set(), set(), set()
    for f in files:
        if f.endswith(".rs") and re.match(r"(crates|src-tauri|server)/", f):
            for m in RUST.finditer(sh("git", "show", f"{ref}:{f}")):
                rust.add(f"{f}::{m.group(1)}")
        elif re.search(r"\.test\.(ts|mjs)$", f) and re.match(r"(src|scripts)/", f):
            for m in JS.finditer(sh("git", "show", f"{ref}:{f}")):
                unit.add(f"{f}::{m.group(2)}")
        elif f.startswith("test/e2e/") and f.endswith(".spec.ts"):
            for m in JS.finditer(sh("git", "show", f"{ref}:{f}")):
                e2e.add(f"{f}::{m.group(2)}")
    return {"rust": rust, "unit": unit, "e2e": e2e}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--merged", default="release/prep-1")
    ap.add_argument("--base", default="origin/main")
    ap.add_argument("--json")
    a = ap.parse_args()
    refs = [a.base] + plan.ORDER
    inv = {r: inventory(r) for r in refs}
    merged = inventory(a.merged)
    print(f"{'ref':44} {'rust':>6} {'unit':>6} {'e2e':>6}")
    for r in refs + [a.merged]:
        i = merged if r == a.merged else inv[r]
        print(f"{r:44} {len(i['rust']):6} {len(i['unit']):6} {len(i['e2e']):6}")
    ok = True
    for kind in ("rust", "unit", "e2e"):
        union = set().union(*(inv[r][kind] for r in refs))
        miss_all = sorted(union - merged[kind])
        expl = {}
        miss = []
        for m in miss_all:
            why = next((w for rx, w in plan.REPLACED_TESTS if re.search(rx, f"{kind}|{m}")), None)
            if why:
                expl.setdefault(why, []).append(m)
            else:
                miss.append(m)
        extra = sorted(merged[kind] - union)
        print(f"\n[{kind}] hop tap {len(union)}, ban gop {len(merged[kind])}, thieu khong ly do: {len(miss)}, da doi ten/thay co ly do: {len(miss_all) - len(miss)}, moi chi o ban gop: {len(extra)}")
        for why, names in expl.items():
            print(f"  THAY ({len(names)}): {why}")
        for m in miss[:40]:
            print("  THIEU:", m)
        for m in extra[:10]:
            print("  moi:", m)
        ok &= not miss
    if a.json:
        json.dump({r: {k: sorted(v) for k, v in (merged if r == a.merged else inv[r]).items()} for r in refs + [a.merged]}, open(a.json, "w"), indent=1)
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
