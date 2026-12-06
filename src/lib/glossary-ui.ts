// N-7: ham thuan cho man Thuat ngu (pham vi, CSV, bao cao kiem). Khong dung Svelte/Tauri de test bang node:test.
import type { CheckLineOut, CsvOut, ScopeArg } from "./api.ts";

/** Lua chon pham vi o giao dien: `global`, hoac id du an dang so, hoac `meeting`. */
export type ScopePick = "global" | "meeting" | number;

export function scopeArg(pick: ScopePick, sessionId: string | null = null): ScopeArg {
  if (pick === "global") return { kind: "global" };
  if (pick === "meeting") return { kind: "meeting", sessionId };
  return { kind: "project", projectId: pick };
}

/** Ma loi cua Rust ma man Thuat ngu co the nhan; moi ma phai co khoa `err.<ma bo gach duoi>` trong en va pt-PT. */
export const GLOSSARY_ERROR_CODES = [
  "glossary_full", "glossary_pinned_full", "glossary_constraint", "glossary_term_length", "glossary_target_required",
  "glossary_same_language", "project_name_length", "project_note_length", "project_full", "project_exists",
  "csv_format", "csv_too_large", "csv_not_text", "scope_invalid", "project_required", "duplicate", "not_found",
] as const;

/** Ten tep xuat: chi chu, so, gach ngang; khong ten du an goc (co the chua ky tu cam trong ten tep). */
export function csvFileName(label: string): string {
  const slug = label.normalize("NFKD").replace(/[^\w-]+/g, "-").replace(/^-+|-+$/g, "").toLowerCase().slice(0, 40);
  return `glossary-${slug || "export"}.csv`;
}

/** Toi da `max` so dong dau, them "..." khi con nua. Dong duoc danh so tu 1. */
export function lineNumbers(lines: number[], max = 10): string {
  const head = lines.slice(0, max).join(", ");
  return lines.length > max ? `${head}, ...` : head;
}

export function csvSummary(r: CsvOut): { imported: number; duplicates: number; invalid: number; invalidList: string; duplicateList: string } {
  return { imported: r.imported, duplicates: r.duplicateLines.length, invalid: r.invalidLines.length, invalidList: lineNumbers(r.invalidLines), duplicateList: lineNumbers(r.duplicateLines) };
}

/** Phan tram dong co ban dich quy dinh; null khi khong co dong nao co chu nguon. */
export function matchPercent(sourceLines: number, matchedLines: number): number | null {
  return sourceLines > 0 ? Math.round((matchedLines / sourceLines) * 100) : null;
}

function mmss(ms: number): string {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}

/** Danh sach dong de sao chep (AC-N7.8.3): `#seq [mm:ss] nguon | dich`. */
export function linesToText(lines: CheckLineOut[]): string {
  return lines.map(l => `#${l.seq} [${mmss(l.offsetMs)}] ${l.sourceText ?? ""} | ${l.translatedText ?? ""}`).join("\n");
}

/** Cho ghim con lai: tran 50 moi pham vi. */
export const MAX_PINNED = 50;
export const pinsLeft = (pinned: number) => Math.max(0, MAX_PINNED - pinned);
