// Hop thoai "du lieu da cap nhat" sau khi backend nang cap CSDL (hoan-thien-1 muc 5). Chi hien mot lan cho moi lan nang cap (nho theo `at`).
import * as api from "./api.ts";
import { evaluateWhatsNew } from "./whats-new.svelte.ts";

const SEEN_KEY = "rlt.ui.upgradeSeen";
export const upgradeDone = $state<{ open: boolean; report: api.UpgradeReport | null }>({ open: false, report: null });

/** Goi mot lan luc khoi dong. true = da mo hop thoai. */
export async function evaluateUpgradeDone(): Promise<boolean> {
  let r: api.UpgradeReport | null = null;
  try { r = await api.upgradeReport(); } catch { return false; }
  if (!r || localStorage.getItem(SEEN_KEY) === r.at) return false;
  upgradeDone.report = r; upgradeDone.open = true;
  return true;
}

export function closeUpgradeDone(): void {
  if (upgradeDone.report) localStorage.setItem(SEEN_KEY, upgradeDone.report.at);
  upgradeDone.open = false;
  requestAnimationFrame(() => evaluateWhatsNew());
}
