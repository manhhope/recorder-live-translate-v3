// Lan chay dau (hoan-thien-1 muc 1): cac quyet dinh thuan, tach khoi Svelte de test bang node --test.
export const FIRST_RUN_KEY = "rlt.ui.firstRunDone";
export const SONIOX_CONSOLE_URL = "https://console.soniox.com";
export const SONIOX_PRICES_URL = "https://soniox.com/pricing";

type Store = Pick<Storage, "getItem" | "setItem">;
export const isFirstRunDone = (s: Store): boolean => { try { return s.getItem(FIRST_RUN_KEY) === "1"; } catch { return false; } };
export const markFirstRunDone = (s: Store): void => { try { s.setItem(FIRST_RUN_KEY, "1"); } catch { /* bo qua */ } };

/** Hien huong dan khi chua tung xong VA chua co khoa: nguoi dung cu da co khoa thi khong bi lam phien sau khi cap nhat. */
export function shouldShowFirstRun(done: boolean, hasKey: boolean): boolean {
  return !done && !hasKey;
}

/** Bo moi khoang trang (nguoi dung hay dan thua dau/cuoi dong). Rong thi null. */
export function normalizeKey(text: string): string | null {
  const t = text.replace(/\s+/g, "");
  return t.length ? t : null;
}

export type KeyTest = "ok" | "bad" | "offline" | "other";
/** Ma loi cua soniox_test_connection: `quota` nghia la khoa dung nhung het tin dung, van coi la khoa tot. */
export function classifyKeyTest(code: string | null): KeyTest {
  if (code === null || code === "quota") return "ok";
  if (code === "auth" || code === "key_missing" || code === "rejected") return "bad";
  if (code === "network" || code === "timeout") return "offline";
  return "other";
}

export type Audio = "mic" | "system" | "mixed";
/** Lua chon nguon am thanh cua buoc 3 sang `record_prefs`: mic/system/mixed khop `RecordMode`. */
export const AUDIO_CHOICES: Audio[] = ["mic", "system", "mixed"];
