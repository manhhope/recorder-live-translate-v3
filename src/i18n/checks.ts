// Ham kiem tra bo chuoi dich, dung trong test va CI (AC-49.4, AC-49.10, AC-49.11).
type Dict = Record<string, string>;

export function diffKeys(a: Dict, b: Dict) {
  const ka = new Set(Object.keys(a)), kb = new Set(Object.keys(b));
  return { missingInB: [...ka].filter(k => !kb.has(k)).sort(), extraInB: [...kb].filter(k => !ka.has(k)).sort() };
}

const FAKE = [/^\s*$/, /^(todo|tbd|fixme|xxx|n\/a|placeholder)\b/i, /lorem ipsum/i, /^\[\[.*\]\]$/, /^\{\{.*\}\}$/, /\b(tbd|todo) translate/i];

export function findFakeStrings(d: Dict): { key: string; value: string }[] {
  return Object.entries(d)
    .filter(([k, v]) => typeof v !== "string" || v === k || FAKE.some(r => r.test(v)))
    .map(([key, value]) => ({ key, value }));
}

// Ky tu rieng cua tieng Viet (khong nam trong tieng Bo Dao Nha hay Anh) va mot so tu khoa.
const VI_CHARS = /[ĂăƠơƯưĐđẠ-ỹ]/u;
const VI_WORDS = /\b(tiếng|việt|không|của|được|những|cài đặt)\b/iu;
export function hasVietnamese(s: string): boolean {
  return VI_CHARS.test(s) || VI_WORDS.test(s);
}

/** Ten bien `{name}` trong mot chuoi (khong tinh cu phap ICU long nhau: chi lay ten dau tien cua moi dau ngoac). */
export function placeholders(s: string): string[] {
  return [...new Set([...s.matchAll(/\{\s*([A-Za-z_][A-Za-z0-9_]*)/gu)].map(m => m[1]))].sort();
}

/** Khoa ma tap bien cua `b` khac `a` (ban dich lam mat hoac them bien thi chuoi hien sai). */
export function placeholderMismatches(a: Dict, b: Dict): string[] {
  return Object.keys(a).filter(k => typeof b[k] === "string" && placeholders(a[k]).join() !== placeholders(b[k]).join()).sort();
}

/** Khoa ma gia tri cua `b` giong het `a` (dau hieu chua dich); bo qua chuoi ngan hoac khong co chu. */
export function identicalToRoot(a: Dict, b: Dict): string[] {
  return Object.keys(a).filter(k => b[k] === a[k] && /\p{L}{4,}/u.test(a[k])).sort();
}
