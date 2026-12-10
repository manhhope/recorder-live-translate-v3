#!/usr/bin/env bash
# Chan ten file khong hop le tren Windows (checkout se chet): ky tu : * ? " < > | \ , ky tu dieu khien,
# ten danh rieng (con, prn, aux, nul, com1-9, lpt1-9, co hoac khong co duoi file), ten ket thuc bang dau cham
# hoac dau cach. Chay tren moi file git theo doi: `bash scripts/check-windows-filenames.sh`.
set -u
files=$(git ls-files)
bad=0
report() { printf 'LOI ten file khong hop le tren Windows (%s):\n%s\n' "$1" "$2"; bad=1; }

out=$(printf '%s\n' "$files" | grep -nE '[:*?"<>|\\]|[[:cntrl:]]' || true)
[ -n "$out" ] && report 'ky tu cam' "$out"

out=$(printf '%s\n' "$files" | grep -iE '(^|/)(con|prn|aux|nul|com[1-9]|lpt[1-9])(\.[^/]*)?(/|$)' || true)
[ -n "$out" ] && report 'ten danh rieng' "$out"

out=$(printf '%s\n' "$files" | grep -E '[. ](/|$)' || true)
[ -n "$out" ] && report 'ket thuc bang dau cham hoac cach' "$out"

[ "$bad" -eq 0 ] && echo "OK: moi ten file hop le tren Windows ($(printf '%s\n' "$files" | wc -l | tr -d ' ') file)"
exit "$bad"
