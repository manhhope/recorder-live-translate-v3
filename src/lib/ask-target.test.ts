import { test } from "node:test";
import assert from "node:assert/strict";
import { pickAskTarget } from "./ask-target.ts";

test("phien dang xem o man Phien thang phien dang ghi", () => {
  assert.equal(pickAskTarget({ viewing: "v", recording: "r", last: "l", newest: "n" }), "v");
});

test("khong xem phien nao: dang ghi, roi phien vua ghi, roi moi nhat", () => {
  assert.equal(pickAskTarget({ recording: "r", last: "l", newest: "n" }), "r");
  assert.equal(pickAskTarget({ last: "l", newest: "n" }), "l");
  assert.equal(pickAskTarget({ newest: "n" }), "n");
});

test("nut o man Ghi chi dinh ro phien thi dung phien do; khong co gi thi null", () => {
  assert.equal(pickAskTarget({ explicit: "e", viewing: "v" }), "e");
  assert.equal(pickAskTarget({ explicit: "", viewing: null, recording: undefined }), null);
});
