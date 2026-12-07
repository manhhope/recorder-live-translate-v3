// Trang thai huong dan lan chay dau. Chay truoc Welcome cap quyen: buoc 1 cua huong dan da gom viec cap quyen.
import * as api from "./api.ts";
import { isFirstRunDone, markFirstRunDone, shouldShowFirstRun } from "./first-run.ts";
import { evaluateWhatsNew } from "./whats-new.svelte.ts";

export const firstRun = $state({ open: false });

/** Goi mot lan luc khoi dong. true = huong dan da mo (Welcome cap quyen va What's New cho den khi no dong). */
export async function evaluateFirstRun(): Promise<boolean> {
  if (isFirstRunDone(localStorage)) return false;
  let hasKey = true;
  try { hasKey = await api.hasApiKey(); } catch { return false; } // khong doc duoc: khong chan nguoi dung
  if (!shouldShowFirstRun(false, hasKey)) { markFirstRunDone(localStorage); return false; } // da co khoa: coi nhu da qua huong dan
  firstRun.open = true;
  return true;
}

export function closeFirstRun(): void {
  markFirstRunDone(localStorage);
  firstRun.open = false;
  requestAnimationFrame(() => evaluateWhatsNew());
}
