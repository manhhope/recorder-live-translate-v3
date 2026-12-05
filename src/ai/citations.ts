// Chip trich dan trong cau tra loi AI (ADR-21): tach van ban thanh doan chu va chip.
// CHI nhung nhan nam trong `doc_refs` (backend da xac nhan nhan co that trong tai lieu da gui) moi thanh chip;
// moi thu khac van la chu thuong, nen AI khong the tu chen duong dan, anh hay lien ket vao giao dien.
export type CitePart = { kind: "text"; text: string } | { kind: "chip"; label: string; doc: number; anchor: string | null }
  | { kind: "ses"; label: string; ses: number; time: string };

const CITE_RE = /\[(D\d{1,2}(?: p\.\d{1,9}| slide \d{1,9}| §[^\[\]\n]{1,80})?|S[2-4] \d{2}:\d{2}:\d{2})\]/g;

/** `D2 p.3` -> {doc: 2, anchor: "p:3"}; `D1 slide 5` -> "s:5"; `D3 §Muc` -> "h:Muc"; `D1` -> anchor null. */
export function parseCiteLabel(label: string): { doc: number; anchor: string | null } | null {
  const m = /^D(\d{1,2})(?: (p)\.(\d+)| (slide) (\d+)| §(.+))?$/.exec(label);
  if (!m) return null;
  const doc = Number(m[1]);
  if (doc < 1) return null;
  if (m[2]) return { doc, anchor: `p:${m[3]}` };
  if (m[4]) return { doc, anchor: `s:${m[5]}` };
  if (m[6] !== undefined) return { doc, anchor: `h:${m[6]}` };
  return { doc, anchor: null };
}

const SES_RE = /^S([2-4]) (\d{2}:\d{2}:\d{2})$/;

/** Nhan tai lieu (`doc_refs`) va nhan session phu (`sesRefs`, ADR-24) la hai tap rieng; chi nhan co trong tap tuong ung moi thanh chip. */
export function splitCitations(text: string, refs: readonly string[] | null | undefined, sesRefs?: readonly string[] | null): CitePart[] {
  const known = new Set(refs ?? []);
  const sknown = new Set(sesRefs ?? []);
  if ((known.size === 0 && sknown.size === 0) || !text) return [{ kind: "text", text }];
  const out: CitePart[] = [];
  let last = 0;
  for (const m of text.matchAll(CITE_RE)) {
    const label = m[1];
    const at = m.index ?? 0;
    const sm = SES_RE.exec(label);
    if (sm) {
      if (!sknown.has(label)) continue;
      if (at > last) out.push({ kind: "text", text: text.slice(last, at) });
      out.push({ kind: "ses", label, ses: Number(sm[1]), time: sm[2] });
      last = at + m[0].length;
      continue;
    }
    const parsed = known.has(label) ? parseCiteLabel(label) : null;
    if (!parsed) continue;
    if (at > last) out.push({ kind: "text", text: text.slice(last, at) });
    out.push({ kind: "chip", label, doc: parsed.doc, anchor: parsed.anchor });
    last = at + m[0].length;
  }
  if (last < text.length) out.push({ kind: "text", text: text.slice(last) });
  return out.length ? out : [{ kind: "text", text }];
}
