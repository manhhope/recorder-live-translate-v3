// Tuy chon gui len Google Drive (S-1): co gui TEN nguoi noi do chu dat (co the la ten that cua nguoi du hop) hay khong.
// Mac dinh TAT: Drive chi nhan nhan trung tinh "Speaker N". Luu o localStorage; gia tri la/hong = tat (an toan truoc).
export const DRIVE_PREFS_KEY = "rlt.drive.prefs";
type Reader = Pick<Storage, "getItem">;
type Writer = Pick<Storage, "setItem">;

export function loadShareSpeakerNames(store: Reader | null = typeof localStorage === "undefined" ? null : localStorage): boolean {
  try {
    const o = JSON.parse(store?.getItem(DRIVE_PREFS_KEY) ?? "{}");
    return o?.shareSpeakerNames === true;
  } catch { return false; }
}

/** Luu lua chon; tra false neu khong luu duoc (khong nem loi). */
export function saveShareSpeakerNames(on: boolean, store: Writer | null = typeof localStorage === "undefined" ? null : localStorage): boolean {
  try { store?.setItem(DRIVE_PREFS_KEY, JSON.stringify({ shareSpeakerNames: on })); return !!store; } catch { return false; }
}
