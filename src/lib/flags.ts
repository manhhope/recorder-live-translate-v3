// Co SVG chep vao ma nguon (flag-icons, MIT, xem NOTICE): nap nhu ANH tep, khong nhung vao trang, nen khong trung dinh danh `id` noi bo
// khi hai bo chon cung hien. CSP chi cho `img-src 'self' data:`, khong mo mang.
import type { UiLang } from "./lang-picker.ts";

export const FLAG_URL: Record<UiLang["flag"], string> = {
  gb: new URL("../assets/flags/gb.svg", import.meta.url).href,
  vn: new URL("../assets/flags/vn.svg", import.meta.url).href,
  pt: new URL("../assets/flags/pt.svg", import.meta.url).href,
};
