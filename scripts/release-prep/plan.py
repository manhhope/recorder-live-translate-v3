"""Ke hoach gop release/prep-1: thu tu nhanh theo phu thuoc va luat giai xung dot tu dong.

Sua o day khi chu doi thu tu hoac them nhanh. Nhanh khong nam trong ORDER KHONG bao gio duoc gop boi script nay
(feat/macos-native va moi nhanh con lai: xem docs/release-prep-1-bao-cao.md muc 1).
"""

# Thu tu phu thuoc (nhanh sau xep chong hoac can nhanh truoc):
#   hoan-thien-1  <- n7 <- n2 <- n5 <- doi-ten-sayboth ; n3 xep chong len n2 (nen sau n5 va sayboth de xung dot nho nhat)
#   tai-khoan-khung <- google-id-token <- google-server-exchange <- pepper-file <- google-hardening <- drive-server-exchange
ORDER = [
    "feat/hoan-thien-1",
    "feat/tai-khoan-khung",
    "feat/google-id-token",
    "feat/google-server-exchange",
    "feat/pepper-file",
    "feat/google-hardening",
    "feat/drive-server-exchange",
    "feat/n7-thuat-ngu",
    "feat/n2-bien-ban",
    "feat/n5-cuoc-hop",
    "feat/doi-ten-sayboth",
    "feat/n3-nhan-nguoi-noi",
    "chore/license-manhhope",
]

# (nhanh, tep) -> chien luoc trong resolvers.py. Chi ap dung dung cho cap nay; xung dot khac thi tim trong resolutions/.
RULES = {
    ("feat/hoan-thien-1", "package.json"): "pkg-unit",
    ("feat/hoan-thien-1", "src/locales/en.json"): "json-union",
    ("feat/hoan-thien-1", "src/locales/pt-PT.json"): "json-union",
    ("feat/tai-khoan-khung", "Cargo.lock"): "lock-union",
    ("feat/tai-khoan-khung", "package.json"): "pkg-unit",
    ("feat/tai-khoan-khung", "src/lib/api.ts"): "concat",
    ("feat/tai-khoan-khung", "src/locales/en.json"): "json-union",
    ("feat/tai-khoan-khung", "src/locales/pt-PT.json"): "json-union",
    ("feat/n7-thuat-ngu", "package.json"): "pkg-unit",
    ("feat/n7-thuat-ngu", "playwright.config.ts"): "superset",
    ("feat/n7-thuat-ngu", "src/lib/api.ts"): "concat",
    ("feat/n7-thuat-ngu", "src/locales/en.json"): "json-union",
    ("feat/n7-thuat-ngu", "src/locales/pt-PT.json"): "json-union",
    ("feat/n2-bien-ban", "package.json"): "pkg-unit",
    ("feat/n5-cuoc-hop", "package.json"): "pkg-unit",
    ("feat/n3-nhan-nguoi-noi", "package.json"): "pkg-unit",
}

MERGE_MSG = "Merge branch '{b}' into {target}"
