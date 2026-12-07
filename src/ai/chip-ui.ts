// Logic thuan cua trinh sua hanh dong nhanh (kiem nhanh o giao dien; loi dau tien va day du la o loi Rust).
import { CHIP_NAME_MAX, CHIP_PROMPT_MAX, CHIP_WINDOW_MAX, type ChipIssue } from "./api.ts";

const KNOWN = new Set([
  "name_empty", "name_long", "name_dup", "prompt_empty", "prompt_long", "window_range", "var_unknown", "expanded",
  "limit_reached", "not_found", "no_default", "invalid", "my_name_length", "reply_lang_invalid",
]);

/** Khoa i18n cho mot ma loi (chap nhan ca dang `chip_name_dup` cua lenh Tauri). Ma la -> thong bao chung. */
export function chipErrKey(code: string): string {
  const c = code.replace(/^chip_/, "");
  return `set.ai.chip.err.${KNOWN.has(c) ? c : "generic"}`;
}

const clean = (s: string) => s.split(/\s+/).filter(Boolean).join(" ");

/** Trung ten khong phan biet hoa thuong (so voi ten HIEN cua cac chip khac). */
export function chipNameDup(name: string, ownId: number | null, others: { id: number; name: string }[]): boolean {
  const n = clean(name).toLowerCase();
  return n !== "" && others.some(o => o.id !== ownId && clean(o.name).toLowerCase() === n);
}

/** Kiem nhanh ten, prompt, khung thoi gian (khong tinh trung ten, bien la va do dai sau thay: do loi Rust xem truoc). */
export function localIssues(name: string, prompt: string, windowMinutes: number): ChipIssue[] {
  const out: ChipIssue[] = [];
  const nl = [...clean(name)].length;
  if (nl === 0) out.push({ code: "name_empty" });
  else if (nl > CHIP_NAME_MAX) out.push({ code: "name_long" });
  const pl = [...prompt.trim()].length;
  if (pl === 0) out.push({ code: "prompt_empty" });
  else if (pl > CHIP_PROMPT_MAX) out.push({ code: "prompt_long" });
  const w = Number(windowMinutes);
  if (!Number.isInteger(w) || w < 0 || w > CHIP_WINDOW_MAX) out.push({ code: "window_range" });
  return out;
}
