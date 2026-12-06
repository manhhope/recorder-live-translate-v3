// Thong bao tu vo ung dung (`shell://notice`, ADR-22 QD-5). Thuan TS de test bang `node --test`.
// Rust gui {key, text, detail}: `text` da dich theo ngon ngu vo. Khong bao gio hien ma tho cho nguoi dung.
export interface NoticePayload { key?: string; text?: string; detail?: string | null }

/**
 * Chon dong chu hien: `text` cua Rust neu co nghia (khong rong, khong chinh la khoa), roi den khoa i18n cua giao dien
 * (neu co trong ngon ngu hien tai), cuoi cung la cau chung `generic`.
 */
export function noticeText(p: NoticePayload | null | undefined, lookup: (key: string) => string | null, generic: string): string {
  const text = (p?.text ?? "").trim();
  if (text && text !== (p?.key ?? "") && !/^[a-z0-9_]+(\.[a-z0-9_]+)+$/i.test(text)) return text;
  const k = (p?.key ?? "").trim();
  if (k) { const v = lookup(k); if (v && v !== k) return v; }
  return generic;
}

/** Tu khoa Rust (`shell.shortcut.err.*`) hoac chu ky thuat: tra ve mot dong chi tiet ngan, hoac null. */
export function noticeDetail(p: NoticePayload | null | undefined): string | null {
  const d = (p?.detail ?? "").toString().trim();
  return d ? d.slice(0, 160) : null;
}
