// Thong tin phap ly va ho tro: de TRONG cho den khi chu dien (khong bia noi dung). Trong = hien o gach dut "[...]" trong giao dien.
export const SUPPORT = {
  company: "", // ten phap nhan
  email: "", // thu ho tro
  website: "", // trang web
  eulaUrl: "", // dieu khoan su dung
  privacyUrl: "", // chinh sach rieng tu
};
/** Khung "Goi cho mo hinh B": chi la khung, an cho den khi mo hinh tra phi duoc go chan (D8). Khong goi may chu. */
export const PLAN_SLOT_VISIBLE = false;
export const hasSupportEmail = () => SUPPORT.email.trim() !== "";
export const mailtoUrl = (to: string, subject: string, body: string) =>
  `mailto:${to}?subject=${encodeURIComponent(subject)}&body=${encodeURIComponent(body)}`;
