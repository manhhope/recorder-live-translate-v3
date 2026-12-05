// Hang doi thong bao nhanh (toast) o cua so chinh (ADR-22 QD-5): hien ~5 giay roi tu mat; thong bao moi thay thong bao cu.
export const TOAST_MS = 5000;
export const toast = $state({ id: 0, text: "", detail: null as string | null });
let timer: ReturnType<typeof setTimeout> | undefined;

export function showToast(text: string, detail: string | null = null) {
  toast.id++; toast.text = text; toast.detail = detail;
  clearTimeout(timer);
  timer = setTimeout(hideToast, TOAST_MS);
}
export function hideToast() { clearTimeout(timer); toast.text = ""; toast.detail = null; }
