import { test } from "node:test";
import assert from "node:assert/strict";
import { docMeta, docMetaShort, shortCount, upsertDoc } from "./doc-ui.ts";
import type { DocumentDto } from "./api.ts";

const doc = (o: Partial<DocumentDto>): DocumentDto => ({ document_id: 1, display_name: "a.pdf", format: "pdf", page_count: 27, md_chars: 4944, ...o }) as DocumentDto;
const T: Record<string, string> = {
  "ask.doc.short.pages": "{n} pp", "ask.doc.short.slides": "{n} sl", "ask.doc.short.chars": "~{n} chars",
  "ask.doc.meta.pages.other": "{n} pages", "ask.doc.meta.pages.one": "{n} page", "ask.doc.meta.chars": "~{n} characters",
};
const t = (k: string, v: Record<string, string | number> = {}) => (T[k] ?? k).replace(/\{(\w+)\}/g, (_m, x) => String(v[x]));

test("shortCount: dang ngan theo locale", () => {
  assert.equal(shortCount(900, "en"), "900");
  assert.equal(shortCount(4944, "en"), "4.9k");
  assert.equal(shortCount(4944, "pt-PT"), "4,9k");
  assert.equal(shortCount(1000, "en"), "1k");
  assert.equal(shortCount(123456, "en"), "123k");
});

test("docMetaShort: trang/slide + so ky tu gon; khong co so trang thi chi con ky tu", () => {
  assert.equal(docMetaShort(doc({}), t, n => shortCount(n, "en")), "27 pp · ~4.9k chars");
  assert.equal(docMetaShort(doc({ format: "pptx", page_count: 12 }), t, n => shortCount(n, "en")), "12 sl · ~4.9k chars");
  assert.equal(docMetaShort(doc({ page_count: null }), t, n => shortCount(n, "en")), "~4.9k chars");
});

test("docMeta (day du) khong doi", () => {
  assert.equal(docMeta(doc({}), t, n => String(n)), "27 pages · ~4944 characters");
});

test("upsertDoc: thay ban cu cung id, giu thu tu", () => {
  const a = doc({ document_id: 1 }), b = doc({ document_id: 2 });
  assert.deepEqual(upsertDoc([a, b], doc({ document_id: 1, md_chars: 5 })).map(d => d.md_chars), [5, 4944]);
  assert.equal(upsertDoc([a], b).length, 2);
});
