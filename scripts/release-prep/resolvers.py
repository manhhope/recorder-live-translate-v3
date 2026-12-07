#!/usr/bin/env python3
"""Bo giai xung dot GIU CA HAI Y DINH, dung chung cho scripts/release-prep/merge.py.

Moi ham nhan noi dung file co dau xung dot (diff3 hoac merge) va tra ve noi dung da giai, hoac nem ValueError neu khong
chac chan (khong bao gio chon bua mot ben). Chien luoc:
  json-union  : file locale JSON phang, moi khoa mot dong; hop nhat khoa hai ben, khoa trung phai trung gia tri.
  lock-union  : Cargo.lock, hop nhat dong phu thuoc hai ben, sap xep lai theo thu tu chu cai.
  pkg-unit    : package.json, dong "test:unit" (hoac scripts khac dang `node --test a b c`) hop nhat danh sach tep test.
  superset    : mot ben la tap cha cua ben kia (vd cung dong, them chu thich): lay ben day du.
  concat      : cac cum them vao cuoi (api.ts, danh sach mod...): ben HEAD roi ben nhanh gop, bo dong da co o HEAD.
"""
import json, re

PAT = re.compile(r'<<<<<<< [^\n]*\n(.*?)(?:\|\|\|\|\|\|\| [^\n]*\n(.*?))?=======\n(.*?)>>>>>>> [^\n]*\n', re.S)
KEY = re.compile(r'^\s*("(?:[^"\\]|\\.)*")\s*:\s*(.*?),?\s*$')


def _sub(text, fn):
    out, n = PAT.subn(lambda m: fn(m.group(1), m.group(2) or "", m.group(3)), text)
    if "<<<<<<<" in out or ">>>>>>>" in out:
        raise ValueError("con dau xung dot sau khi giai")
    return out, n


def json_union(text):
    def entries(block):
        res = []
        for line in block.split("\n"):
            if not line.strip():
                continue
            m = KEY.match(line)
            if not m:
                raise ValueError("dong khong phai khoa JSON phang: " + line)
            res.append((m.group(1), m.group(2)))
        return res

    def one(ours, base, theirs):
        comma = ours.rstrip("\n").endswith(",") or theirs.rstrip("\n").endswith(",")
        seen, merged = {}, []
        for k, v in entries(ours) + entries(theirs):
            if k in seen:
                if seen[k] != v:
                    raise ValueError(f"khoa {k} khac gia tri o hai phia")
                continue
            seen[k] = v
            merged.append((k, v))
        return ",\n".join(f"  {k}: {v}" for k, v in merged) + (",\n" if comma else "\n")

    out, _ = _sub(text, one)

    def no_dup(pairs):
        keys = [k for k, _ in pairs]
        d = sorted({k for k in keys if keys.count(k) > 1})
        if d:
            raise ValueError(f"khoa trung sau hop nhat: {d[:5]}")
        return dict(pairs)

    json.loads(out, object_pairs_hook=no_dup)
    return out


def lock_union(text):
    def one(ours, base, theirs):
        lines = {l for l in (ours + theirs).split("\n") if l.strip()}
        if not all(re.match(r'^\s*"[^"]+( [^"]*)?",?$', l) for l in lines):
            raise ValueError("cum Cargo.lock khong phai danh sach phu thuoc don gian")
        return "".join(l + "\n" for l in sorted(lines, key=lambda s: s.strip().strip(",")))
    return _sub(text, one)[0]


def pkg_unit(text):
    def one(ours, base, theirs):
        def toks(b):
            ls = [l for l in b.split("\n") if l.strip()]
            if len(ls) != 1 or "node --test " not in ls[0]:
                raise ValueError("cum package.json khong phai mot dong `node --test ...`")
            return ls[0].split('"')[1], ls[0].split("node --test ")[1].rstrip('",').split()
        (name_o, to), (name_t, tt) = toks(ours), toks(theirs)
        if name_o != name_t:
            raise ValueError("hai ben khac ten script")
        merged = to + [x for x in tt if x not in to]
        return f'    "{name_o}": "node --test {" ".join(merged)}",\n'
    return _sub(text, one)[0]


def concat(text):
    def one(ours, base, theirs):
        have = set(ours.split("\n"))
        tail = "".join(l + "\n" for l in theirs.split("\n")[:-1] if l not in have or not l.strip())
        return ours + tail
    return _sub(text, one)[0]


def superset(text):
    """Hai ben giong nhau hoac mot ben la tap cha (them dong/chu thich): lay ben day du hon. Khong thi dung lai."""
    def one(ours, base, theirs):
        so = {l.strip() for l in ours.split("\n") if l.strip()}
        st = {l.strip() for l in theirs.split("\n") if l.strip()}
        if so <= st:
            return theirs
        if st <= so:
            return ours
        raise ValueError("hai ben khac nhau, khong ben nao la tap cha cua ben kia")
    return _sub(text, one)[0]


# merge.py va record.py dat truoc khi goi mot chien luoc: tep dang giai (de tra JSON_OVERRIDES)
CURRENT_FILE = ""

STRATEGIES = {"superset": superset, "json-union": json_union, "lock-union": lock_union, "pkg-unit": pkg_unit, "concat": concat, "json-3way": lambda text: json_3way(text)}


def json_3way(text):
    """Locale JSON phang, hop nhat THEO KHOA ba chieu (ours, base, theirs) trong tung cum xung dot.
    Khoa chi mot ben doi so voi base: lay ben da doi (ke ca xoa khoa). Hai ben cung doi khac nhau: dung, tru khi
    plan.JSON_OVERRIDES[(tep, khoa)] da ghi gia tri chu chot (None = xoa khoa). Khoa moi cua theirs xep cuoi cum."""
    import plan
    ov = getattr(plan, "JSON_OVERRIDES", {})

    def entries(block):
        res = {}
        for line in block.split("\n"):
            if not line.strip():
                continue
            m = KEY.match(line)
            if not m:
                raise ValueError("dong khong phai khoa JSON phang: " + line)
            res[m.group(1)] = m.group(2)
        return res

    def one(ours, base, theirs):
        o, b, t = entries(ours), entries(base), entries(theirs)
        comma = ours.rstrip("\n").endswith(",") or theirs.rstrip("\n").endswith(",")
        out = []
        for k in list(o) + [k for k in t if k not in o]:
            ov_key = (CURRENT_FILE, k)
            if ov_key in ov:
                v = ov[ov_key]
                if v is not None:
                    out.append((k, v))
                continue
            inb = k in b
            if k in o and k in t:
                if o[k] == t[k]:
                    out.append((k, o[k]))
                elif inb and o[k] == b[k]:
                    out.append((k, t[k]))
                elif inb and t[k] == b[k]:
                    out.append((k, o[k]))
                else:
                    raise ValueError(f"khoa {k} hai ben cung doi khac nhau: can JSON_OVERRIDES")
            elif k in o:  # theirs khong co khoa
                if inb and o[k] == b[k]:
                    continue  # theirs xoa, ours giu nguyen: xoa
                if inb:
                    raise ValueError(f"khoa {k}: theirs xoa nhung ours da sua: can JSON_OVERRIDES")
                out.append((k, o[k]))  # khoa moi cua ours
            else:  # chi theirs co
                if inb and t[k] == b[k]:
                    continue  # ours xoa, theirs khong doi: xoa
                if inb:
                    raise ValueError(f"khoa {k}: ours xoa nhung theirs da sua: can JSON_OVERRIDES")
                out.append((k, t[k]))
        return ",\n".join(f"  {k}: {v}" for k, v in out) + (",\n" if comma else "\n")

    out, _ = _sub(text, one)

    def no_dup(pairs):
        keys = [k for k, _ in pairs]
        d = sorted({k for k in keys if keys.count(k) > 1})
        if d:
            raise ValueError(f"khoa trung sau hop nhat: {d[:5]}")
        return dict(pairs)

    json.loads(out, object_pairs_hook=no_dup)
    return out
