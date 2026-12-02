// So lop Esc (ADR-19, T-P1): mot ngan xep cac lop dang mo (popup Hoi AI, bang tuy chinh chu, menu chuot phai, hop thoai...).
// Mot phim Esc dong DUNG lop tren cung roi dung lai; khong lop nao thi de Esc di tiep (khong chan phim cua trang).
// Dang go tieng Viet/Trung/Nhat (IME) thi Esc la huy IME, khong dong lop. Khong dung rune de test bang `node --test`.

interface Layer { id: string; token: number; close: () => void }

/** Phan cua KeyboardEvent ma bo xu ly can dung (de test khong can DOM). */
export interface EscEvent { key: string; isComposing?: boolean; defaultPrevented?: boolean; preventDefault(): void; stopPropagation(): void }

const stack: Layer[] = [];
let seq = 0;
let attached = false;

/** Xu ly mot phim: true neu da dong mot lop. */
export function handleEscape(e: EscEvent): boolean {
  if (e.key !== "Escape" || e.isComposing || e.defaultPrevented) return false; // defaultPrevented: mot trinh xu ly khac (vd dang gan phim tat) da nhan phim nay
  const top = stack[stack.length - 1];
  if (!top) return false;
  e.preventDefault();
  e.stopPropagation();
  stack.pop();
  top.close();
  detachIfEmpty();
  return true;
}

function attach() {
  if (attached || typeof window === "undefined") return;
  window.addEventListener("keydown", handleEscape as (e: KeyboardEvent) => void, true);
  attached = true;
}
function detachIfEmpty() {
  if (!attached || stack.length || typeof window === "undefined") return;
  window.removeEventListener("keydown", handleEscape as (e: KeyboardEvent) => void, true);
  attached = false;
}

/** Dang ky mot lop (nam tren cac lop da co). Tra ve ham go lop; goi lai nhieu lan cung an toan. */
export function pushLayer(id: string, close: () => void): () => void {
  const token = ++seq;
  stack.push({ id, token, close });
  attach();
  return () => {
    const i = stack.findIndex(l => l.token === token);
    if (i >= 0) stack.splice(i, 1);
    detachIfEmpty();
  };
}

/** Cac lop dang mo, tu duoi len tren (cho test). */
export const layerIds = (): string[] => stack.map(l => l.id);
