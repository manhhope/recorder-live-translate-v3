// Huong dan cai dat tung model (hop thoai "?" o Cai dat, Translation and AI, Default model). Spec: docs/spec-huong-dan-model.md.
// Noi dung tung buoc: chuoi trong locale (khoa `help.model.<chu de>.<id buoc>`, en + pt-PT). Lenh va dia chi o day la HANG SO, khong dich.
// Giao dien KHONG gui URL ra ngoai: nut "Open in browser" chi gui ten chu de; Rust (`rlt_ai::help::HelpTopic`) doi sang URL co dinh.
import { isWindows } from "../lib/platform.ts";
import type { Provider } from "./api.ts";

export type HelpTopic = "gemini" | "openai" | "ollama" | "compat" | "claude" | "codex" | "agy";
export type HelpOs = "mac" | "win";
export type HelpKind = "key" | "local" | "cli";
/** Ghi chu dau than: `risk` va `needagy` dung lai chuoi co san (`set.cli.risk`, `set.cli.need.agy`); `key` la ghi chu ve khoa (Keychain / Credential Manager). */
export type HelpTop = "risk" | "needagy" | "key";
export interface HelpAlt { id: string; os: HelpOs; cmd: string }
export interface HelpStep { id: string; os: "all" | HelpOs; text: boolean; cmd?: string; urlBlock?: string; keyNote?: boolean; alts?: HelpAlt[] }
export interface HelpEntry { kind: HelpKind; url: string; top: HelpTop[]; goField: boolean; steps: HelpStep[] }

export const HELP_TOPICS: HelpTopic[] = ["gemini", "openai", "ollama", "compat", "claude", "codex", "agy"];
export const TOPIC_PROVIDER: Record<HelpTopic, Provider> = { gemini: "gemini", openai: "openai", ollama: "ollama", compat: "compat", claude: "claude_cli", codex: "codex_cli", agy: "antigravity_cli" };
export const providerTopic = (p: Provider): HelpTopic | null => HELP_TOPICS.find(t => TOPIC_PROVIDER[t] === p) ?? null;

export const HELP: Record<HelpTopic, HelpEntry> = {
 gemini: {
  kind: "key",
  url: "aistudio.google.com/apikey",
  top: [],
  goField: true,
  steps: [
   {
    id: "s1",
    os: "all",
    text: true
   },
   {
    id: "s2",
    os: "all",
    text: true
   },
   {
    id: "s3",
    os: "all",
    text: true
   },
   {
    id: "s4",
    os: "all",
    text: true
   },
   {
    id: "s5",
    os: "all",
    text: true
   },
   {
    id: "s6",
    os: "all",
    text: true,
    keyNote: true
   }
  ]
 },
 openai: {
  kind: "key",
  url: "platform.openai.com/api-keys",
  top: [],
  goField: true,
  steps: [
   {
    id: "s1",
    os: "all",
    text: true
   },
   {
    id: "s2",
    os: "all",
    text: true
   },
   {
    id: "s3",
    os: "all",
    text: true
   },
   {
    id: "s4",
    os: "all",
    text: true
   },
   {
    id: "s5",
    os: "all",
    text: true
   },
   {
    id: "s6",
    os: "all",
    text: false,
    keyNote: true
   }
  ]
 },
 ollama: {
  kind: "local",
  url: "ollama.com/download",
  top: [],
  goField: false,
  steps: [
   {
    id: "s1m",
    os: "mac",
    text: true
   },
   {
    id: "s2w",
    os: "win",
    text: true
   },
   {
    id: "s3m",
    os: "mac",
    text: true,
    cmd: "ollama pull qwen2.5:1.5b"
   },
   {
    id: "s4w",
    os: "win",
    text: true,
    cmd: "ollama pull qwen2.5:1.5b"
   },
   {
    id: "s5",
    os: "all",
    text: true,
    urlBlock: "http://localhost:11434"
   },
   {
    id: "s6",
    os: "all",
    text: true
   }
  ]
 },
 compat: {
  kind: "local",
  url: "lmstudio.ai",
  top: [
   "key"
  ],
  goField: true,
  steps: [
   {
    id: "s1",
    os: "all",
    text: true
   },
   {
    id: "s2",
    os: "all",
    text: true,
    cmd: "lms server start"
   },
   {
    id: "s3",
    os: "all",
    text: true
   },
   {
    id: "s4",
    os: "all",
    text: true
   },
   {
    id: "s5",
    os: "all",
    text: true
   },
   {
    id: "s6",
    os: "all",
    text: true
   }
  ]
 },
 claude: {
  kind: "cli",
  url: "code.claude.com/docs/en/setup",
  top: [
   "risk"
  ],
  goField: false,
  steps: [
   {
    id: "s1m",
    os: "mac",
    text: true,
    cmd: "curl -fsSL https://claude.ai/install.sh | bash"
   },
   {
    id: "s2w",
    os: "win",
    text: true,
    cmd: "irm https://claude.ai/install.ps1 | iex",
    alts: [
     {
      id: "s2wb1",
      os: "win",
      cmd: "curl -fsSL https://claude.ai/install.cmd -o install.cmd && install.cmd && del install.cmd"
     }
    ]
   },
   {
    id: "s3",
    os: "all",
    text: true,
    cmd: "claude --version"
   },
   {
    id: "s4",
    os: "all",
    text: true
   },
   {
    id: "s5",
    os: "all",
    text: true
   },
   {
    id: "s6",
    os: "all",
    text: true
   },
   {
    id: "s7",
    os: "all",
    text: true,
    cmd: "claude auth status"
   }
  ]
 },
 codex: {
  kind: "cli",
  url: "github.com/openai/codex",
  top: [
   "risk"
  ],
  goField: false,
  steps: [
   {
    id: "s1",
    os: "all",
    text: true,
    alts: [
     {
      id: "s1b1",
      os: "mac",
      cmd: "curl -fsSL https://chatgpt.com/codex/install.sh | sh"
     },
     {
      id: "s1b2",
      os: "win",
      cmd: "powershell -ExecutionPolicy ByPass -c \"irm https://chatgpt.com/codex/install.ps1 | iex\""
     }
    ]
   },
   {
    id: "s2",
    os: "all",
    text: true
   },
   {
    id: "s3",
    os: "all",
    text: true
   },
   {
    id: "s4",
    os: "all",
    text: true
   },
   {
    id: "s5",
    os: "all",
    text: true,
    cmd: "codex login status"
   }
  ]
 },
 agy: {
  kind: "cli",
  url: "antigravity.google/docs/getting-started/?tab=cli",
  top: [
   "risk",
   "needagy"
  ],
  goField: false,
  steps: [
   {
    id: "s1m",
    os: "mac",
    text: true,
    cmd: "curl -fsSL https://antigravity.google/cli/install.sh | bash"
   },
   {
    id: "s2w",
    os: "win",
    text: true,
    cmd: "irm https://antigravity.google/cli/install.ps1 | iex",
    alts: [
     {
      id: "s2wb1",
      os: "win",
      cmd: "curl -fsSL https://antigravity.google/cli/install.cmd -o install.cmd && install.cmd && del install.cmd"
     }
    ]
   },
   {
    id: "s3m",
    os: "mac",
    text: true,
    cmd: "agy --version"
   },
   {
    id: "s4w",
    os: "win",
    text: true,
    cmd: "agy --version"
   },
   {
    id: "s5",
    os: "all",
    text: true,
    cmd: "agy"
   },
   {
    id: "s6",
    os: "all",
    text: true
   },
   {
    id: "s7",
    os: "all",
    text: true
   }
  ]
 }
};

/** He dieu hanh mo dau: cai app dang chay (AC-HM-11). Nguoi dung van chuyen duoc sang tab kia. */
export const detectOs = (): HelpOs => (isWindows() ? "win" : "mac");

/** Cac buoc cua chu de cho he dieu hanh `os`, giu thu tu (AC-HM-10). */
export const stepsFor = (topic: HelpTopic, os: HelpOs): HelpStep[] => HELP[topic].steps.filter(s => s.os === "all" || s.os === os);

export const stepKey = (topic: HelpTopic, id: string) => `help.model.${topic}.${id}`;
/** Nhan nut chep lenh: so buoc, buoc phu la "<so>b" (vd "2b"). */
export const copyLabelN = (stepNo: number, alt: boolean) => (alt ? `${stepNo}b` : String(stepNo));

export interface RichPart { text: string; code: boolean }
/** Tach `doan` giua hai dau huyen thanh phan co the chon/chep; khong dung innerHTML. */
export function richParts(s: string): RichPart[] {
  const out: RichPart[] = [];
  s.split("`").forEach((seg, i) => { if (seg) out.push({ text: seg, code: i % 2 === 1 }); });
  return out;
}
