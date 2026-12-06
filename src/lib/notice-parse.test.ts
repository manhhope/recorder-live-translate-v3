import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { filterComponents, parseNotice } from "./notice-parse.ts";

test("doc dong cargo va npm, bo phan van ban giay phep", () => {
  const t = "RUST\nanyhow 1.0.104 | Apache-2.0 OR MIT | https://github.com/dtolnay/anyhow\nNPM\n@tauri-apps/api@2.1.0 | MIT OR Apache-2.0 | https://x.y/z\nFULL LICENCE TEXTS - RUST\nfoo 1.0 | MIT | https://not.me\n";
  const l = parseNotice(t);
  assert.deepEqual(l.map(c => [c.name, c.version, c.license]), [["anyhow", "1.0.104", "Apache-2.0 OR MIT"], ["@tauri-apps/api", "2.1.0", "MIT OR Apache-2.0"]]);
});

test("NOTICE that cua repo: du ca cargo lan npm, moi dong co giay phep", () => {
  const l = parseNotice(readFileSync(new URL("../../NOTICE", import.meta.url), "utf8"));
  assert.ok(l.length >= 460, String(l.length));
  assert.ok(l.every(c => c.name && c.license && c.url.startsWith("http")));
  assert.ok(l.some(c => c.name === "svelte"));
  assert.ok(l.some(c => c.name === "@tauri-apps/api"));
});

test("filterComponents: theo ten hoac giay phep, khong phan biet hoa thuong", () => {
  const l = parseNotice("a 1 | MIT | https://a\nb 2 | ISC | https://b\n");
  assert.deepEqual(filterComponents(l, "isc").map(c => c.name), ["b"]);
  assert.deepEqual(filterComponents(l, "A").map(c => c.name), ["a"]);
  assert.equal(filterComponents(l, "").length, 2);
});
