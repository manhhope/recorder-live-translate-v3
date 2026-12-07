#!/usr/bin/env python3
"""Ghi lai cach giai xung dot da lam tay vao scripts/release-prep/resolutions/ de merge.py lap lai duoc.

Doc mot chuoi merge da giai dung (--from <commit>, di theo cha dau tien tu --base), voi moi merge cua nhanh trong
plan.ORDER: dung lai xung dot tren mot worktree tam (--scratch), luu (a) noi dung tep da giai tay kem chu ky sha256 cua
noi dung xung dot, (b) extra.patch cho cac sua doi di kem nam ngoai tep xung dot. Tep co luat tu dong trong plan.RULES
khong can luu. Bo qua thu muc scripts/release-prep khi so sanh.
  python3 scripts/release-prep/record.py --from <commit> --scratch /tmp/rp-record
"""
import argparse, os, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True
import plan, resolvers  # noqa: E402
from merge import git, run, conflicted, res_dir, sha  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--from", dest="src", required=True)
    ap.add_argument("--base", default="origin/main")
    ap.add_argument("--scratch", required=True)
    a = ap.parse_args()
    top = run(HERE, "git", "rev-parse", "--show-toplevel").stdout.strip()
    base = run(top, "git", "rev-parse", a.base).stdout.strip()
    chain = run(top, "git", "rev-list", "--first-parent", "--reverse", f"{base}..{a.src}").stdout.split()
    merges = {}
    for c in chain:
        ps = run(top, "git", "rev-list", "--parents", "-n1", c).stdout.split()[1:]
        if len(ps) == 2:
            merges[ps[1]] = c
    if os.path.isdir(a.scratch):
        run(top, "git", "worktree", "remove", "--force", a.scratch)
    run(top, "git", "worktree", "add", "-q", "--detach", a.scratch, base)
    wt = a.scratch
    shutil.rmtree(os.path.join(HERE, "resolutions"), ignore_errors=True)
    for i, b in enumerate(plan.ORDER):
        tip = run(top, "git", "rev-parse", f"refs/heads/{b}").stdout.strip()
        m = merges.get(tip)
        if not m:
            raise SystemExit(f"khong thay merge commit cua {b} ({tip[:8]}) trong chuoi {a.src[:8]}")
        p1 = run(top, "git", "rev-parse", m + "^1").stdout.strip()
        run(wt, "git", "reset", "-q", "--hard", p1)
        git(wt, "merge", "--no-ff", "--no-commit", b, check=False)
        rd = res_dir(i, b)
        for f in conflicted(wt):
            text = open(os.path.join(wt, f), encoding="utf-8").read()
            strat = plan.RULES.get((b, f))
            if strat:
                resolvers.CURRENT_FILE = f
                new = resolvers.STRATEGIES[strat](text)
                open(os.path.join(wt, f), "w", encoding="utf-8", newline="").write(new)
            else:
                os.makedirs(os.path.join(rd, "files"), exist_ok=True)
                final = run(top, "git", "show", f"{m}:{f}").stdout
                rf = os.path.join(rd, "files", f.replace("/", "__"))
                open(rf, "w", encoding="utf-8", newline="").write(final)
                open(rf + ".sig", "w").write(sha(text) + "\n")
                open(os.path.join(wt, f), "w", encoding="utf-8", newline="").write(final)
                print(f"[{b}] ghi tep giai tay {f}")
        git(wt, "add", "-A")
        diff = run(wt, "git", "diff", "--cached", "-R", "--binary", m, "--", ".", ":!scripts/release-prep").stdout
        if diff.strip():
            os.makedirs(rd, exist_ok=True)
            open(os.path.join(rd, "extra.patch"), "w", encoding="utf-8", newline="").write(diff)
            print(f"[{b}] ghi extra.patch ({len(diff.splitlines())} dong)")
    run(top, "git", "worktree", "remove", "--force", wt)


if __name__ == "__main__":
    main()
