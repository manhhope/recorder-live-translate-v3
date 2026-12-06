// Kho dung chung cho the han muc (tab Soniox) va vien thuoc (man Ghi): mot lan doc, hai noi hien.
import * as api from "./api.ts";
import { quotaState, type QuotaDto, type QuotaState } from "./quota.ts";

export const quota = $state({ q: null as QuotaDto | null, loading: false, failed: false });

export async function loadQuota(refresh = false): Promise<void> {
  if (quota.loading) return;
  quota.loading = true;
  try { quota.q = await api.quotaGet(refresh); quota.failed = false; }
  catch { quota.failed = true; }
  quota.loading = false;
}

export const quotaNow = (): QuotaState => quotaState(quota.q, quota.loading, quota.failed);
