#!/usr/bin/env python3
"""Dung lai nhanh release/prep-1: gop bang MERGE COMMIT (--no-ff) moi nhanh trong plan.ORDER len origin/main.

Khong push, khong tag, khong dong vao main. Xung dot duoc giai theo thu tu: (1) luat tu dong trong plan.RULES
(giu ca hai y dinh, xem resolvers.py), (2) tep da giai tay luu trong resolutions/<NN>-<nhanh>/ (chi dung khi chu ky
sha256 cua noi dung xung dot khop, tuc la nhanh thanh phan chua doi), (3) neu khong co thi DUNG va bao ro tep nao.
Sau khi giai xong, patch `extra.patch` (neu co) ap them cac sua doi di kem khong nam trong tep xung dot.

Vi du:
  python3 scripts/release-prep/merge.py --worktree /Volumes/Node/rlt-release-prep --rebuild
  python3 scripts/release-prep/merge.py --worktree /tmp/rp-verify --branch release/prep-1-verify
Chay script tu mot checkout KHAC voi --worktree (script se xoa/dung lai cay lam viec cua --worktree).
Nhanh thanh phan doi sau khi review => chay lai voi --rebuild; neu bao 'chu ky khong khop', giai tay roi chay record.py.
"""
import argparse, hashlib, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True
import plan, resolvers  # noqa: E402

GIT = ["git", "-c", "merge.conflictstyle=diff3", "-c", "rerere.enabled=false", "-c", "core.autocrlf=false"]


def run(cwd, *args, check=True, capture=True):
    r = subprocess.run(list(args), cwd=cwd, text=True, capture_output=capture)
    if check and r.returncode != 0:
        raise SystemExit(f"loi: {' '.join(args)}\n{r.stdout}\n{r.stderr}")
    return r


def git(cwd, *args, check=True):
    return run(cwd, *GIT, *args, check=check)


def slug(b):
    return b.replace("/", "__")


def res_dir(i, b):
    return os.path.join(HERE, "resolutions", f"{i + 1:02d}-{slug(b)}")


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def conflicted(wt):
    out = git(wt, "diff", "--name-only", "--diff-filter=U").stdout.split()
    return sorted(out)


def resolve_step(wt, i, b):
    for f in conflicted(wt):
        path = os.path.join(wt, f)
        text = open(path, encoding="utf-8").read()
        strat = plan.RULES.get((b, f))
        if strat:
            resolvers.CURRENT_FILE = f
            new = resolvers.STRATEGIES[strat](text)
            how = f"luat tu dong {strat}"
        else:
            rd = res_dir(i, b)
            rf = os.path.join(rd, "files", f.replace("/", "__"))
            sf = rf + ".sig"
            if not (os.path.exists(rf) and os.path.exists(sf)):
                raise SystemExit(f"[{b}] xung dot o {f}: chua co luat va chua co tep giai tay. Giai tay roi chay record.py.")
            if open(sf).read().strip() != sha(text):
                raise SystemExit(f"[{b}] xung dot o {f} da DOI so voi luc ghi lai (nhanh thanh phan thay doi): "
                                 f"chu ky khong khop, can giai tay lai roi chay record.py.")
            new = open(rf, encoding="utf-8").read()
            how = "tep giai tay da ghi"
        open(path, "w", encoding="utf-8", newline="").write(new)
        git(wt, "add", f)
        print(f"    giai {f}: {how}")
    patch = os.path.join(res_dir(i, b), "extra.patch")
    if os.path.exists(patch) and os.path.getsize(patch) > 0:
        git(wt, "apply", "--index", "--whitespace=nowarn", patch)
        print("    ap patch di kem extra.patch")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--worktree", required=True, help="thu muc worktree (tao neu chua co)")
    ap.add_argument("--branch", default="release/prep-1")
    ap.add_argument("--base", default="origin/main", help="goc, mac dinh origin/main (main local co the cu)")
    ap.add_argument("--rebuild", action="store_true", help="dat lai nhanh ve --base (nhanh chua push) truoc khi gop")
    a = ap.parse_args()

    repo_of_script = run(HERE, "git", "rev-parse", "--show-toplevel").stdout.strip()
    wt = os.path.abspath(a.worktree)
    if os.path.realpath(wt) == os.path.realpath(repo_of_script):
        raise SystemExit("--worktree khong duoc trung checkout dang chua script nay")
    base = run(repo_of_script, "git", "rev-parse", a.base).stdout.strip()
    exists = run(repo_of_script, "git", "rev-parse", "--verify", "-q", f"refs/heads/{a.branch}", check=False).returncode == 0
    if os.path.isdir(wt):
        if exists and not a.rebuild:
            raise SystemExit(f"nhanh {a.branch} da co; them --rebuild de dung lai tu {a.base}")
        if run(wt, "git", "status", "--porcelain").stdout.strip():
            raise SystemExit("worktree dang co thay doi chua commit; dung lai")
        git(wt, "checkout", "-q", "-B", a.branch, base)
    else:
        if exists and not a.rebuild:
            raise SystemExit(f"nhanh {a.branch} da co; them --rebuild")
        run(repo_of_script, "git", "worktree", "add", "-q", "-B", a.branch, wt, base)
    run(wt, "git", "branch", "--unset-upstream", check=False)

    print(f"goc {a.base} = {base[:8]}; nhanh {a.branch}")
    for i, b in enumerate(plan.ORDER):
        tip = run(wt, "git", "rev-parse", "--verify", f"refs/heads/{b}").stdout.strip()
        r = git(wt, "merge", "--no-ff", "--no-commit", b, check=False)
        msg = plan.MERGE_MSG.format(b=b, target=a.branch)
        if r.returncode != 0 and not conflicted(wt):
            raise SystemExit(f"[{b}] gop that bai khong phai do xung dot:\n{r.stdout}\n{r.stderr}")
        n = len(conflicted(wt))
        print(f"[{i + 1:02d}/{len(plan.ORDER)}] {b} @ {tip[:8]}: {'xung dot ' + str(n) + ' tep' if n else 'sach'}")
        if n:
            resolve_step(wt, i, b)
        else:
            patch = os.path.join(res_dir(i, b), "extra.patch")
            if os.path.exists(patch) and os.path.getsize(patch) > 0:
                git(wt, "apply", "--index", "--whitespace=nowarn", patch)
                print("    ap patch di kem extra.patch")
        git(wt, "add", "-A")
        git(wt, "commit", "-q", "-m", msg)
    head = run(wt, "git", "rev-parse", "HEAD").stdout.strip()
    print(f"xong: {a.branch} = {head}")


if __name__ == "__main__":
    main()
