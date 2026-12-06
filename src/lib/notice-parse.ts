// Doc danh sach thanh phan ben thu ba tu noi dung NOTICE (hoan-thien-1 muc 4). Moi dong: `ten phienban | giay phep | url`.
export interface Component { name: string; version: string; license: string; url: string }

const SPLIT = /^(.+?) \| (.+) \| (\S+)$/;

export function parseNotice(text: string): Component[] {
  const cut = text.search(/^FULL LICENCE TEXTS/m); // phan sau la van ban giay phep day du, khong phai danh sach
  const head = cut >= 0 ? text.slice(0, cut) : text;
  const out: Component[] = [];
  for (const line of head.split(/\r?\n/)) {
    const m = SPLIT.exec(line);
    if (!m) continue;
    const left = m[1].trim();
    let name = left, version = "";
    const sp = left.lastIndexOf(" ");
    const at = left.lastIndexOf("@");
    if (sp > 0) { name = left.slice(0, sp); version = left.slice(sp + 1); }
    else if (at > 0) { name = left.slice(0, at); version = left.slice(at + 1); }
    out.push({ name, version, license: m[2].trim(), url: m[3] });
  }
  return out;
}

/** Loc khong phan biet hoa thuong theo ten hoac giay phep. */
export function filterComponents(list: Component[], q: string): Component[] {
  const s = q.trim().toLowerCase();
  if (!s) return list;
  return list.filter(c => c.name.toLowerCase().includes(s) || c.license.toLowerCase().includes(s));
}
