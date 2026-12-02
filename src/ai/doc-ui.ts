// Ham thuan cho giao dien tai lieu (ADR-21): nhan hien thi, cau meta. Khong cham IPC.
import type { DocumentDto } from "./api.ts";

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
