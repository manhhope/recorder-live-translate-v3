import { test } from "node:test";
import assert from "node:assert/strict";
import { tabTarget } from "./modal.ts";

test("tabTarget: Tab o phan tu cuoi quay ve dau, Shift+Tab o phan tu dau quay ve cuoi", () => {
  assert.equal(tabTarget(3, 2, false), 0);
  assert.equal(tabTarget(3, 0, true), 2);
});

test("tabTarget: o giua danh sach de trinh duyet tu di", () => {
  assert.equal(tabTarget(3, 1, false), null);
  assert.equal(tabTarget(3, 1, true), null);
  assert.equal(tabTarget(3, 0, false), null);
  assert.equal(tabTarget(3, 2, true), null);
});

test("tabTarget: tieu diem dang o ngoai hop thoai bi keo vao (Tab ve dau, Shift+Tab ve cuoi)", () => {
  assert.equal(tabTarget(3, -1, false), 0);
  assert.equal(tabTarget(3, -1, true), 2);
});

test("tabTarget: hop thoai chi co mot dieu khien thi Tab o lai chinh no", () => {
  assert.equal(tabTarget(1, 0, false), 0);
  assert.equal(tabTarget(1, 0, true), 0);
});

test("tabTarget: khong co phan tu nao thi tra null (de goi chan Tab)", () => {
  assert.equal(tabTarget(0, -1, false), null);
});
