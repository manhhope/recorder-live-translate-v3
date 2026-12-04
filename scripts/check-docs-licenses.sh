#!/usr/bin/env bash
# Kiem giay phep cac thu vien ma crate rlt-docs keo vao (ADR-21 T-D1).
# That bai neu co AGPL, GPL, SSPL, hoac giay phep khong xac dinh. LGPL chi qua neu la mot lua chon "OR" voi giay phep thoang.
# Can: cargo install cargo-license
set -euo pipefail
cd "$(dirname "$0")/.."
if ! cargo license --help >/dev/null 2>&1; then
  echo "Thieu cargo-license. Cai bang: cargo install cargo-license" >&2
  exit 2
fi
OUT="$(cargo license --manifest-path crates/rlt-docs/Cargo.toml --tsv --avoid-dev-deps --avoid-build-deps 2>/dev/null | tail -n +2)"
echo "$OUT" | awk -F'\t' '{print $1 "\t" $2 "\t" $5}'
BAD=0
while IFS=$'\t' read -r name version _ _ license _; do
  [ "$name" = "rlt-docs" ] && continue
  case "$license" in
    ""|UNKNOWN|*Unknown*) echo "KHONG XAC DINH: $name $version" >&2; BAD=1 ;;
  esac
  # moi lua chon (tach theo OR) phai co it nhat mot nhanh khong GPL/AGPL/SSPL
  ok=0
  alts="$(echo "$license" | sed -e 's/ OR /|/g' -e 's#/#|#g' -e 's/[()]//g')"
  IFS='|' read -ra parts <<<"$alts"
  for p in "${parts[@]}"; do
    p="$(echo "$p" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')"
    case "$p" in
      *AGPL*|*SSPL*|*GPL*) ;;
      *) ok=1 ;;
    esac
  done
  if [ "$ok" -eq 0 ]; then echo "CAM: $name $version ($license)" >&2; BAD=1; fi
done <<<"$OUT"
if [ "$BAD" -ne 0 ]; then echo "KIEM GIAY PHEP: THAT BAI" >&2; exit 1; fi
echo "KIEM GIAY PHEP: DAT (khong AGPL/GPL/SSPL/khong xac dinh)"
