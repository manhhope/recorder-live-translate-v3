// Dieu kien "co the soan bien ban bang AI" cua the Bien ban (logic thuan, kiem bang node --test).
// `ai_minutes_draft` / `ai_minutes_translate` LUON chay bang nha cung cap thuong (Gemini, OpenAI, Ollama, tuong thich, CLI):
// Javis di qua `javis_ask_*` (cuoc chat, brain, dong y rieng), khong qua trait `LlmProvider` cua Rust. Vi vay dieu kien chay
// phai doc tinh trang cua NHA CUNG CAP THUONG, khong doc tinh trang cua o chon Hoi AI (khi o chon la Javis, `ready` va
// `needConsent` o AskAiPopup la cua Javis, khong lien quan toi bien ban).
import type { ProviderSettings } from "./api.ts";

/** Nha cung cap thuong da co khoa (hoac endpoint tuong thich da co ten model) - cung cong thuc voi `ready` cua o chon. */
export const providerReady = (p: ProviderSettings | null | undefined): boolean =>
  !!p && (p.has_key || (p.provider === "compat" && !!p.model_name.trim()));

export interface MinutesGate {
  /** Nut Soan nhap / Soan lai / Dich co duoc bam khong. */
  canRun: boolean;
  /**
   * `null` = chay bang nha cung cap dang chon, khong can ghi chu.
   * `offline` = nha cung cap thuong chua san sang (chua khoa hoac chua dong y): cau cu "No connection".
   * `via_provider` = o chon la Javis nhung co nha cung cap thuong san sang: se dung nha cung cap do (hien ten).
   * `javis_unsupported` = o chon la Javis va khong co nha cung cap thuong san sang: noi ro Javis chua soan duoc bien ban.
   */
  notice: null | "offline" | "via_provider" | "javis_unsupported";
}

export function minutesGate(a: { useJavis: boolean; provider: ProviderSettings | null }): MinutesGate {
  const canRun = providerReady(a.provider) && !!a.provider?.consented;
  if (a.useJavis) return { canRun, notice: canRun ? "via_provider" : "javis_unsupported" };
  return { canRun, notice: canRun ? null : "offline" };
}
