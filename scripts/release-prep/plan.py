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
    "work/tac-gia-hope",
    "feat/ux-2",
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
    # ux-2 (tach tab Gioi thieu/Quyen/Cap nhat, axe-core): hop theo khoa co ba ben, xem JSON_OVERRIDES cho khoa hai ben cung doi
    ("feat/ux-2", "package.json"): "pkg-unit",
    ("feat/ux-2", "src/locales/en.json"): "json-3way",
    ("feat/ux-2", "src/locales/pt-PT.json"): "json-3way",
}

# (tep, khoa JSON KEM DAU NHAY KEP) -> gia tri JSON da chot cho khoa ma HAI ben cung doi khac nhau (json-3way khong tu chon). None = xoa khoa.
# pw.intro: prep-1 doi ten Recorder Live Translate -> Sayboth; ux-2 doi "Settings > About and permissions" -> "Settings > Permissions"
# (tab Quyen tach rieng). Ket qua giu CA HAI: ten Sayboth va dich den tab Quyen.
JSON_OVERRIDES = {
    ("src/locales/en.json", '"pw.intro"'): '"Sayboth needs a few macOS permissions. You can change them any time in Settings > Permissions."',
    ("src/locales/pt-PT.json", '"pw.intro"'): '"O Sayboth precisa de algumas permissões do macOS. Pode alterá-las a qualquer momento em Definições > Permissões."',
    # Chuoi MOI cua ux-2 con ghi "Recorder Live Translate" (ux-2 tach truoc khi doi ten): doi sang Sayboth cho khop feat/doi-ten-sayboth.
    ('src/locales/en.json', '"set.perm.hint.screen.notasked"'): '"Not asked yet. The system asks the first time you press Start, or open System Settings and switch Sayboth on."',
    ('src/locales/en.json', '"set.perm.hint.screen.denied"'): '"Still off. Open System Settings, switch Sayboth on under Screen & System Audio Recording, then restart the app."',
    ('src/locales/en.json', '"set.perm.hint.ax.notasked"'): '"Not asked yet. Optional: only the selected-text toolbar needs it. To use it, open System Settings and add Sayboth to Accessibility."',
    ('src/locales/en.json', '"doc.title.main"'): '"Sayboth"',
    ('src/locales/pt-PT.json', '"set.perm.hint.screen.notasked"'): '"Ainda não pedida. O sistema pede-a na primeira vez que prime Iniciar, ou abra as Definições do Sistema e ative o Sayboth."',
    ('src/locales/pt-PT.json', '"set.perm.hint.screen.denied"'): '"Continua desativada. Abra as Definições do Sistema, ative o Sayboth em Gravação de Ecrã e Áudio do Sistema e reinicie a aplicação."',
    ('src/locales/pt-PT.json', '"set.perm.hint.ax.notasked"'): '"Ainda não pedida. Opcional: só a barra de texto selecionado precisa dela. Para a usar, abra as Definições do Sistema e adicione o Sayboth a Acessibilidade."',
    ('src/locales/pt-PT.json', '"doc.title.main"'): '"Sayboth"',
}

MERGE_MSG = "Merge branch '{b}' into {target}"
