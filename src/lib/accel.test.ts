// Luat phim tat o giao dien (ADR-22 QD-3): hai phim bo tro cho chu/so, to hop he dieu hanh giu rieng, ten hien thi.
import test from "node:test";
import assert from "node:assert/strict";
import { acceleratorFromEvent, canonicalAccel, displayAccel, isReservedAccel, needsTwoModifiers } from "./accel.ts";

test("chu va so can it nhat hai phim bo tro; phim chuc nang va mui ten chi can mot", () => {
  assert.equal(needsTwoModifiers("CommandOrControl+K", false), true);
  assert.equal(needsTwoModifiers("Control+Shift+9", true), false);
  assert.equal(needsTwoModifiers("Control+Alt+K", true), false);
  assert.equal(needsTwoModifiers("CommandOrControl+Alt+K", false), false);
  assert.equal(needsTwoModifiers("Control+F9", true), false);
  assert.equal(needsTwoModifiers("Alt+Up", true), false);
});

test("macOS: to hop he thong giu rieng bi chan, phim thuong thi khong", () => {
  for (const a of ["Command+Q", "Command+W", "Command+H", "Command+M", "Command+Space", "Command+Tab", "Command+Shift+3", "Command+Shift+4", "Command+Shift+5", "CommandOrControl+Q", "shift+cmd+4"]) {
    assert.equal(isReservedAccel(a, false), true, a);
  }
  for (const a of ["CommandOrControl+Shift+T", "CommandOrControl+Alt+O", "Command+Shift+6", "Control+Q"]) {
    assert.equal(isReservedAccel(a, false), false, a);
  }
});

test("Windows: phim Windows va Alt+Tab, Alt+F4, Ctrl+Shift+Esc, Ctrl+Alt+Del bi chan", () => {
  for (const a of ["Super+L", "Super+Shift+S", "Alt+Tab", "Alt+F4", "Control+Shift+Escape", "Control+Alt+Delete"]) {
    assert.equal(isReservedAccel(a, true), true, a);
  }
  for (const a of ["CommandOrControl+Shift+T", "Control+Alt+O", "Control+Alt+Space"]) assert.equal(isReservedAccel(a, true), false, a);
});

test("ban phim moi cua Rust hien dung: Ctrl+Alt+O va Ctrl+Alt+T", () => {
  assert.equal(displayAccel("CommandOrControl+Alt+O", true), "Ctrl+Alt+O");
  assert.equal(displayAccel("CommandOrControl+Alt+T", false), "⌥⌘T");
  assert.equal(canonicalAccel("Alt+CommandOrControl+O", true), canonicalAccel("CommandOrControl+Alt+O", true));
});

test("acceleratorFromEvent: Backspace tran van la mot phim (giao dien tu xu ly thanh 'xoa phim' truoc)", () => {
  assert.equal(acceleratorFromEvent({ code: "Backspace", metaKey: false, ctrlKey: false, altKey: false, shiftKey: false }, false), "Backspace");
});
