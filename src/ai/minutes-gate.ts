// Dieu kien "co the soan bien ban bang AI" cua the Bien ban (logic thuan, kiem bang node --test).
// Bien ban chay bang DUNG nha cung cap dang chon o Hoi AI: nha cung cap thuong (Gemini, OpenAI, Ollama, tuong thich, CLI)
// hoac Javis (`ai_minutes_draft` / `ai_minutes_translate` nhan `provider: "javis"`, di qua `JavisLlm` o Rust voi dong y chu,
// brain va kiem brain nhu Hoi AI). Dieu kien chay phai doc tinh trang cua nguon DANG CHON, khong gan cung theo loai.
import type { Provider, ProviderSettings } from "./api.ts";

/** Gia tri `provider` gui cho lenh bien ban: Javis khong nam trong `Provider` (khong co dong cai dat/khoa API). */
export type MinutesProvider = Provider | "javis";

/** Nha cung cap thuong da co khoa (hoac endpoint tuong thich da co ten model) - cung cong thuc voi `ready` cua o chon. */
export const providerReady = (p: ProviderSettings | null | undefined): boolean =>
  !!p && (p.has_key || (p.provider === "compat" && !!p.model_name.trim()));

export interface MinutesGate {
  /** Nut Soan nhap / Soan lai / Dich co duoc bam khong. */
  canRun: boolean;
  /**
   * `null` = chay duoc, khong can ghi chu.
   * `offline` = nha cung cap thuong chua san sang (chua khoa hoac chua dong y): cau cu "No connection".
   * `javis_setup` = o chon la Javis nhung Javis chua san sang (chua cai dat hoac chua dong y): noi dung rieng, khong phai "No connection".
   */
  notice: null | "offline" | "javis_setup";
  /** Gia tri gui cho `ai_minutes_*`: `"javis"` khi o chon la Javis, nguoc lai la nha cung cap thuong. */
  runWith: MinutesProvider | null;
}

export function minutesGate(a: { useJavis: boolean; javisReady: boolean; provider: ProviderSettings | null }): MinutesGate {
  if (a.useJavis) return { canRun: a.javisReady, notice: a.javisReady ? null : "javis_setup", runWith: "javis" };
  const canRun = providerReady(a.provider) && !!a.provider?.consented;
  return { canRun, notice: canRun ? null : "offline", runWith: a.provider?.provider ?? null };
}
