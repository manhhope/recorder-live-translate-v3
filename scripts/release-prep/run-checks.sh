#!/usr/bin/env bash
# Chay toan bo kiem thu cua release/prep-1 va ghi log that tung lenh vao thu muc ket qua.
# Dung: scripts/release-prep/run-checks.sh [thu-muc-log]    (chay tu goc repo, tren nhanh da gop)
# Bien moi truong: CARGO_TARGET_DIR (tuy chon, dung chung bo nho dem bien dich), RLT_E2E_PORT (cong rieng cho Playwright, mac dinh 4781).
# Khong sua file bi theo doi, tru anh chup test/e2e/screenshots do Playwright ghi de: script khoi phuc lai sau khi chay.
set -u
OUT="${1:-/tmp/release-prep-1-logs}"
mkdir -p "$OUT"
export RLT_E2E_PORT="${RLT_E2E_PORT:-4781}"
SUMMARY="$OUT/summary.txt"
: > "$SUMMARY"
step() { # ten, lenh...
  local name="$1"; shift
  echo "=== $name: $*" | tee -a "$SUMMARY"
  local t0=$SECONDS
  "$@" > "$OUT/$name.log" 2>&1
  local rc=$?
  echo "    ma thoat $rc, $((SECONDS - t0)) giay -> $OUT/$name.log" | tee -a "$SUMMARY"
  echo "$name $rc" >> "$OUT/exit-codes.txt"
}
: > "$OUT/exit-codes.txt"
step cargo-test      cargo test --workspace
step cargo-clippy    cargo clippy --workspace --all-targets -- -D warnings
step npm-test-unit   npm run test:unit
step npm-test-i18n   npm run test:i18n
step npm-test-api    npm run test:api
step npm-test-release npm run test:release
step check-caps      npm run check:caps
step scan-i18n       npm run scan:i18n
step playwright      npx playwright test
git checkout -q -- test/e2e/screenshots 2>/dev/null || true
echo "--- tong ket (ma thoat 0 = dat)" | tee -a "$SUMMARY"
cat "$OUT/exit-codes.txt" | tee -a "$SUMMARY"
