// Han muc Soniox con lai (hoan-thien-1 muc 2). Thuan TS, khong dung Svelte: de test bang node --test.
// Soniox chi tra so du that cho khoa TO CHUC (khong luu trong app), nen day la UOC TINH: ngan sach thang chu dat tru muc dung tu dau thang UTC.
export interface QuotaDto {
  budgetMicros: number | null;
  usedMicros: number;
  leftMicros: number | null;
  source: "soniox" | "local";
  basis: "estimate";
  readAt: string; // RFC3339 UTC
  stale: boolean;
  reason: string | null;
}

export type QuotaState = "nodata" | "load" | "ok" | "low" | "crit" | "out" | "err";

/** Nguong canh bao theo phan tram con lai: duoi 20% la "low", duoi 5% la "crit", het la "out". */
export const LOW_PCT = 20;
export const CRIT_PCT = 5;

/** Phan tram con lai (0..100, lam tron xuong), null khi chua co ngan sach. */
export function leftPct(q: Pick<QuotaDto, "budgetMicros" | "leftMicros"> | null): number | null {
  if (!q || q.budgetMicros === null || q.budgetMicros <= 0 || q.leftMicros === null) return null;
  const p = (q.leftMicros / q.budgetMicros) * 100;
  return Math.max(0, Math.min(100, Math.floor(p)));
}

/** Trang thai hien thi. `failed` = lan doc moi nhat loi (van co gia tri cu thi hien "err" kem so cu). */
export function quotaState(q: QuotaDto | null, loading: boolean, failed: boolean): QuotaState {
  if (loading && !q) return "load";
  if (!q || q.budgetMicros === null || q.leftMicros === null) return failed ? "err" : "nodata";
  if (failed || q.stale) return q.leftMicros <= 0 ? "out" : "err";
  const p = (q.leftMicros / (q.budgetMicros || 1)) * 100;
  if (q.leftMicros <= 0 || q.budgetMicros <= 0) return "out";
  if (p < CRIT_PCT) return "crit";
  if (p < LOW_PCT) return "low";
  return "ok";
}

/** Parse so USD nguoi go (chap "12", "12.5", "12,5") thanh micro-USD; null neu khong hop le (am, chu, qua lon). */
export const MAX_BUDGET_USD = 100000;
export function parseBudgetUsd(text: string): number | null {
  const t = text.trim().replace(",", ".");
  if (!/^\d+(\.\d{1,2})?$/.test(t)) return null;
  const usd = Number(t);
  if (!Number.isFinite(usd) || usd < 0 || usd > MAX_BUDGET_USD) return null;
  return Math.round(usd * 1_000_000);
}

export const microsToUsd = (m: number): number => m / 1_000_000;
