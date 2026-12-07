// Ham thuan cho giao dien tai lieu (ADR-21): nhan hien thi, cau meta. Khong cham IPC.
import type { DocumentDto } from "./api.ts";
import type { Locale } from "../i18n/format.ts";

export const DOC_TYPE_LABEL: Record<string, string> = { pdf: "PDF", pptx: "PPTX", docx: "DOCX" };

/** Dong meta "12 pages · ~34,000 characters" qua ham dich `t` (key, values) -> chuoi. */
export function docMeta(d: DocumentDto, t: (key: string, values?: Record<string, string | number>) => string, nf: (n: number) => string): string {
  const parts: string[] = [];
  if (d.page_count != null) {
    const unit = d.format === "pptx" ? "slides" : "pages";
    parts.push(t(`ask.doc.meta.${unit}.${d.page_count === 1 ? "one" : "other"}`, { n: d.page_count }));
  }
  parts.push(t("ask.doc.meta.chars", { n: nf(d.md_chars) }));
  return parts.join(" · ");
}

/** 25 MB -> "25 MB"; dung cho thong bao gioi han. */
export const fmtMb = (bytes: number): string => `${Math.round(bytes / (1024 * 1024))} MB`;

/** Sau khi chen tai lieu moi: thay ban cu cung id (neu co), giu thu tu. */
export function upsertDoc(list: DocumentDto[], d: DocumentDto): DocumentDto[] {
  return list.some(x => x.document_id === d.document_id) ? list.map(x => (x.document_id === d.document_id ? d : x)) : [...list, d];
}

/** 4944 -> "4.9k" (en) / "4,9k" (vi, pt-PT); duoi 1000 giu nguyen so. Dung cho dong tai lieu gon (popup Hoi AI). */
export function shortCount(n: number, loc: Locale): string {
  if (n < 1000) return new Intl.NumberFormat(loc).format(n);
  const k = n / 1000;
  const digits = k < 100 ? 1 : 0;
  const rounded = Math.round(k * 10 ** digits) / 10 ** digits;
  return new Intl.NumberFormat(loc, { maximumFractionDigits: digits }).format(rounded) + "k";
}

/** Dong meta gon "27 pp · ~4.9k chars" cho dong tai lieu mot hang; `fmt` doi so ky tu thanh dang ngan. */
export function docMetaShort(d: DocumentDto, t: (key: string, values?: Record<string, string | number>) => string, fmt: (n: number) => string): string {
  const parts: string[] = [];
  if (d.page_count != null) parts.push(t(d.format === "pptx" ? "ask.doc.short.slides" : "ask.doc.short.pages", { n: d.page_count }));
  parts.push(t("ask.doc.short.chars", { n: fmt(d.md_chars) }));
  return parts.join(" · ");
}
