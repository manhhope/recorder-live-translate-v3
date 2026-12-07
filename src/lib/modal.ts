// Bay focus va lop Esc dung chung cho hop thoai (UX-2, V1). Mot Svelte action: gan len phan tu role="dialog".
// - Tab / Shift+Tab xoay vong trong hop thoai; tieu diem dang o ngoai thi keo ve dau/cuoi hop thoai.
// - Esc di qua pushLayer (so lop Esc, ADR-19) nen chi dong lop tren cung.
// - Mo thi dua tieu diem vao phan tu dieu khien dau tien; dong thi tra tieu diem ve noi truoc do.
// Phan chon dich Tab la ham thuan `tabTarget` de test bang `node --test`, khong can DOM.
import { pushLayer } from "./layers.svelte.ts";

export const FOCUSABLE = 'button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), textarea:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';

/**
 * Tab tiep theo nen focus phan tu thu may trong `count` phan tu, hoac null neu de trinh duyet tu di (dang o giua danh sach).
 * `index` la vi tri phan tu dang co tieu diem (-1 neu tieu diem dang ngoai hop thoai).
 */
export function tabTarget(count: number, index: number, shift: boolean): number | null {
  if (count <= 0) return null;
  if (index < 0) return shift ? count - 1 : 0;
  if (shift && index === 0) return count - 1;
  if (!shift && index === count - 1) return 0;
  return null;
}

export interface ModalOptions { id: string; onClose: () => void }

export function modal(node: HTMLElement, opts: ModalOptions) {
  let o = opts;
  const prev = document.activeElement as HTMLElement | null;
  const pop = pushLayer(o.id, () => o.onClose());
  const items = () => [...node.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(el => el.getClientRects().length > 0);
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== "Tab" || e.defaultPrevented) return;
    const f = items();
    if (!f.length) { e.preventDefault(); return; }
    const t = tabTarget(f.length, f.indexOf(document.activeElement as HTMLElement), e.shiftKey);
    if (t !== null) { e.preventDefault(); f[t].focus(); }
  };
  document.addEventListener("keydown", onKey, true);
  items()[0]?.focus();
  return {
    update(next: ModalOptions) { o = next; },
    destroy() {
      pop();
      document.removeEventListener("keydown", onKey, true);
      try { if (prev && prev.isConnected) prev.focus(); } catch { /* bo qua */ }
    },
  };
}
