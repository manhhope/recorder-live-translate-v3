// `shell://notice` -> dong chu hien o toast (ADR-22 QD-5): khong bao gio hien ma tho.
import test from "node:test";
import assert from "node:assert/strict";
import { noticeDetail, noticeText } from "./notice.ts";

const GENERIC = "Algo precisa da sua atenção.";
const none = () => null;

test("uu tien chu Rust da dich", () => {
  assert.equal(noticeText({ key: "shell.power.err", text: "Não foi possível manter o PC ativo." }, none, GENERIC), "Não foi possível manter o PC ativo.");
});

test("text rong hoac chinh la khoa: dung khoa i18n cua giao dien neu co", () => {
  const lookup = (k: string) => (k === "ask.err.open" ? "Não foi possível abrir a janela." : k);
  assert.equal(noticeText({ key: "ask.err.open", text: "" }, lookup, GENERIC), "Não foi possível abrir a janela.");
  assert.equal(noticeText({ key: "ask.err.open", text: "ask.err.open" }, lookup, GENERIC), "Não foi possível abrir a janela.");
});

test("khoa la hoac khong co gi: cau chung, khong lo ma tho", () => {
  assert.equal(noticeText({ key: "x.y.z", text: "" }, none, GENERIC), GENERIC);
  assert.equal(noticeText({ key: "x.y.z", text: "x.y.z" }, k => k, GENERIC), GENERIC);
  assert.equal(noticeText({ text: "shell.shortcut.err.zzz" }, none, GENERIC), GENERIC);
  assert.equal(noticeText(null, none, GENERIC), GENERIC);
  assert.equal(noticeText(undefined, none, GENERIC), GENERIC);
});

test("chi tiet ky thuat bi cat va bo khi rong", () => {
  assert.equal(noticeDetail({ detail: "  " }), null);
  assert.equal(noticeDetail({ detail: null }), null);
  assert.equal(noticeDetail({ detail: "x".repeat(500) })?.length, 160);
});
