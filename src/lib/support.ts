// Thong tin phap ly va ho tro cua ban phat hanh. Chuoi hien thi nam o src/locales; day chi la du lieu (dia chi, lien ket).
// Hai tai lieu .md nam o repo phat hanh cong khai (cung repo dang goi cap nhat, xem src-tauri/tauri.conf.json va .github/workflows/release.yml).
// Duong dan phai khop danh sach cho phep o src-tauri/src/external.rs (open_external chi mo cac trang .md nay cua repo do).
const RELEASE_DOCS = "https://github.com/manhhope/recorder-live-translate-releases/blob/main";
export const SUPPORT = {
  email: "nguyenmanh.ktpm@gmail.com", // thu ho tro
  eulaUrl: `${RELEASE_DOCS}/EULA.md`, // thoa thuan cap phep
  privacyUrl: `${RELEASE_DOCS}/PRIVACY.md`, // chinh sach quyen rieng tu
};
/** Hai hang Thoa thuan cap phep va Chinh sach quyen rieng tu o Gioi thieu. Tam an vi chua co ban chinh thuc; dat true de bat lai
 *  (ma, RELEASE_DOCS, allowlist open_external va ban nhap docs/release-repo/ van giu nguyen). */
export const SHOW_LEGAL_LINKS = false;
/** Khung "Goi cho mo hinh B": chi la khung, an cho den khi mo hinh tra phi duoc go chan (D8). Khong goi may chu. */
export const PLAN_SLOT_VISIBLE = false;
export const hasSupportEmail = () => SUPPORT.email.trim() !== "";
export const mailtoUrl = (to: string, subject: string, body: string) =>
  `mailto:${to}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
