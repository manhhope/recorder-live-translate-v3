// Khoi tao i18n bang svelte-i18n. 3 ngon ngu: en (goc va du phong), vi, pt-PT. Lan dau chay theo ngon ngu he dieu hanh, khong khop thi en.
import { addMessages, dictionary, init, locale, _, waitLocale } from "svelte-i18n";
import { get } from "svelte/store";
import en from "../locales/en.json" with { type: "json" };
import vi from "../locales/vi.json" with { type: "json" };
import ptPT from "../locales/pt-PT.json" with { type: "json" };
import type { Locale } from "./format.ts";
import { isWindows, platformize } from "../lib/platform.ts";

/** Thu tu hien trong bo chon: en, vi, pt-PT. */
export const SUPPORTED_LOCALES = ["en", "vi", "pt-PT"] as const;
/** Lan dau chay ma he dieu hanh khong thuoc 3 ngon ngu nay: tieng Anh. */
export const DEFAULT_LOCALE: Locale = "en";
export const FALLBACK_LOCALE: Locale = "en";
export const STORAGE_KEY = "rlt.ui.locale";

export const missingKeys: string[] = [];

export function isLocale(v: unknown): v is Locale {
  return typeof v === "string" && (SUPPORTED_LOCALES as readonly string[]).includes(v);
}

/** Ngon ngu he dieu hanh -> ngon ngu giao dien: vi*, pt* (moi bien the quy ve pt-PT), en*; con lai null. */
export function localeFromOs(osLang: string | null | undefined): Locale | null {
  const p = (osLang ?? "").trim().toLowerCase().split(/[-_]/u)[0];
  return p === "vi" ? "vi" : p === "pt" ? "pt-PT" : p === "en" ? "en" : null;
}

// Da luu lua chon hop le thi giu nguyen; chua luu (lan dau chay) thi theo he dieu hanh, khong khop thi tieng Anh.
export function resolveInitialLocale(stored: string | null | undefined, osLang?: string | null): Locale {
  if (isLocale(stored)) return stored;
  return localeFromOs(osLang ?? readOsLang()) ?? DEFAULT_LOCALE;
}

function readOsLang(): string | null {
  try { return typeof navigator !== "undefined" ? (navigator.languages?.[0] ?? navigator.language ?? null) : null; } catch { return null; }
}

function readStored(): string | null {
  try { if (typeof window === "undefined") return null; return globalThis.localStorage?.getItem(STORAGE_KEY) ?? null; } catch { return null; }
}

export function setupI18n(initial?: string | null, messages: { en: Record<string, string>; vi: Record<string, string>; "pt-PT": Record<string, string> } = { en, vi, "pt-PT": ptPT }) {
  if (isWindows()) {
    // `help.model.*` (huong dan cai dat model) da tach rieng macOS/Windows theo tung tab; platformize se lam hong cau Keychain va "macOS 14".
    const fix = (m: Record<string, string>) => Object.fromEntries(Object.entries(m).map(([k, v]) => [k, typeof v === "string" && !k.startsWith("help.model.") ? platformize(v, true) : v]));
    messages = { en: fix(messages.en), vi: fix(messages.vi), "pt-PT": fix(messages["pt-PT"]) };
  }
  dictionary.set({}); // addMessages gop sau, nen xoa de lan khoi tao sau thay the han
  addMessages("en", messages.en);
  addMessages("vi", messages.vi);
  addMessages("pt-PT", messages["pt-PT"]);
  missingKeys.length = 0;
  // svelte-i18n roi ve en trong im lang; AC-49.3 can 1 dong canh bao cho moi khoa thieu o pt-PT.
  for (const l of ["pt-PT", "vi"] as const) {
    for (const id of Object.keys(messages.en)) {
      const v = messages[l][id];
      if (typeof v !== "string" || v === "") { missingKeys.push(id); console.warn(`[i18n] missing key in ${l}: ${id}`); }
    }
  }
  return init({
    fallbackLocale: FALLBACK_LOCALE,
    initialLocale: resolveInitialLocale(initial ?? readStored()),
    handleMissingMessage: ({ id }) => { missingKeys.push(id); console.warn(`[i18n] missing key: ${id}`); },
  });
}

/** Cua so tai lieu toi thieu ma `applyDocLocale` can: de test bang node khong can DOM. */
export interface DocLike { documentElement: { lang: string; getAttribute(name: string): string | null }; title: string }

/**
 * `lang` cua tai lieu theo ngon ngu dang dung (trinh doc man hinh phat am dung ngon ngu, UX-2) va tieu de trang theo khoa
 * `data-title-key` tren the <html> cua tung trang. Khong co khoa thi giu tieu de san co.
 */
export function applyDocLocale(doc: DocLike, l: string | null | undefined, tr: (id: string) => string): void {
  if (!isLocale(l)) return;
  doc.documentElement.lang = l;
  const key = doc.documentElement.getAttribute("data-title-key");
  if (key) doc.title = tr(key);
}
if (typeof document !== "undefined") locale.subscribe(l => applyDocLocale(document, l, id => get(_)(id)));

export async function setLocale(next: Locale) {
  locale.set(next);
  try { if (typeof window !== "undefined") globalThis.localStorage?.setItem(STORAGE_KEY, next); } catch { /* bo qua */ }
  await waitLocale();
}

export const currentLocale = (): Locale => (get(locale) as Locale) ?? DEFAULT_LOCALE;
export { _, locale };
export * from "./format.ts";
export { isValidKey, KEY_PATTERN } from "./keys.ts";
