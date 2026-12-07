// Mo hinh thuan cua bo chon ngon ngu giao dien bang co (khong cham DOM, khong cham svelte): thu tu, ten goc, ma co, dieu huong ban phim.
import type { Locale } from "../i18n/format.ts";

export interface UiLang {
  code: Locale;
  /** Ma co trong thu muc `src/assets/flags` (gb = co Anh, khong phai co My). */
  flag: "gb" | "vn" | "pt";
  /** Khoa i18n cua ten goc (endonym): giong het o moi ngon ngu giao dien. */
  nameKey: string;
}

/** Dung 3 lua chon, theo thu tu en, vi, pt-PT (AC-CL-01). */
export const UI_LANGS: readonly UiLang[] = [
  { code: "en", flag: "gb", nameKey: "set.gen.lang.en" },
  { code: "vi", flag: "vn", nameKey: "set.gen.lang.vi" },
  { code: "pt-PT", flag: "pt", nameKey: "set.gen.lang.pt" },
];

export const uiLangOf = (code: string | null | undefined): UiLang => UI_LANGS.find(l => l.code === code) ?? UI_LANGS[0];

/** Chi so muc ke tiep khi bam mot phim mui ten trong danh sach; phim khac tra ve `null`. Khong quay vong: dung o hai dau. */
export function moveIndex(cur: number, key: string, n: number): number | null {
  switch (key) {
    case "ArrowRight": case "ArrowDown": return Math.min(n - 1, cur + 1);
    case "ArrowLeft": case "ArrowUp": return Math.max(0, cur - 1);
    case "Home": return 0;
    case "End": return n - 1;
    default: return null;
  }
}
