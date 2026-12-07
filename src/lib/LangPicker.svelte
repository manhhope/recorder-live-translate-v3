<script lang="ts">
  // Bo chon ngon ngu giao dien: chi hien co (SVG, khong emoji), khong chu hien thi. Ten goc cua ngon ngu di theo aria-label va tooltip.
  import { tick } from "svelte";
  import { _, locale, setLocale } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { dismiss } from "./dismiss.ts";
  import { pushLayer } from "./layers.svelte.ts";
  import { FLAG_URL } from "./flags.ts";
  import { UI_LANGS, uiLangOf, moveIndex, type UiLang } from "./lang-picker.ts";
  import * as api from "./api.ts";

  // tid: tien to data-testid (moi noi dat mot tien to rieng vi 2 bo chon cung hien). dir: danh sach mo len hay xuong. align: canh trai hay phai cua nut.
  let { tid = "lang", dir = "down", align = "start" }: { tid?: string; dir?: "up" | "down"; align?: "start" | "end" } = $props();

  let open = $state(false);
  let wrap = $state<HTMLElement>();
  const cur = $derived(uiLangOf($locale));
  const label = $derived($_("ui.lang.btn", { values: { name: $_(cur.nameKey) } }));
  const options = () => [...(wrap?.querySelectorAll<HTMLElement>('[role="option"]') ?? [])];

  function close() { open = false; }
  // Esc di qua so lop chung (mot phim dong dung lop tren cung), nen mo trong hop thoai lan dau chay thi Esc chi dong danh sach.
  $effect(() => {
    if (!open) return;
    return pushLayer("lang-picker", () => { open = false; wrap?.querySelector<HTMLElement>(".lpk-btn")?.focus(); });
  });

  async function toggle() {
    open = !open;
    if (!open) return;
    await tick();
    options()[UI_LANGS.findIndex(l => l.code === cur.code)]?.focus();
  }
  function onListKey(e: KeyboardEvent) {
    const opts = options();
    const i = Math.max(0, opts.indexOf(document.activeElement as HTMLElement));
    const n = moveIndex(i, e.key, opts.length);
    if (n === null) return;
    e.preventDefault();
    opts[n]?.focus();
  }
  function onFocusOut(e: FocusEvent) {
    const to = e.relatedTarget as Node | null;
    if (open && to && !wrap?.contains(to)) close();
  }
  async function pick(l: UiLang) {
    open = false;
    wrap?.querySelector<HTMLElement>(".lpk-btn")?.focus();
    if (l.code !== cur.code) await api.setUiLocale(setLocale, l.code);
  }
</script>

{#snippet flag(l: UiLang, w: number, h: number)}
  <span class="lpk-flag" style="width:{w}px;height:{h}px" aria-hidden="true"><img src={FLAG_URL[l.flag]} width={w} height={h} alt="" draggable="false" /></span>
{/snippet}

<span class="lpk {dir}" bind:this={wrap} use:dismiss={{ open, onClose: close }} onfocusout={onFocusOut} data-testid="{tid}-picker">
  <button type="button" class="btn lpk-btn {open ? 'open' : ''} {align === 'end' ? 'tipr' : ''}" aria-haspopup="listbox" aria-expanded={open} aria-label={label} data-tip={label}
    data-testid="{tid}-btn" data-lang={cur.code} onclick={toggle}>
    {@render flag(cur, 20, 15)}<Icon name="chev" />
  </button>
  {#if open}
    <div class="lpk-menu {dir} {align}" role="listbox" aria-orientation="horizontal" aria-label={$_("ui.lang.list")} tabindex="-1" data-testid="{tid}-list" onkeydown={onListKey}>
      {#each UI_LANGS as l (l.code)}
        {@const on = l.code === cur.code}
        <button type="button" role="option" class="lpk-o {on ? 'on' : ''}" aria-selected={on} lang={l.code} aria-label={$_(l.nameKey)} data-tip={$_(l.nameKey)}
          data-testid="{tid}-opt-{l.code}" tabindex={on ? 0 : -1} onclick={() => pick(l)}>
          {@render flag(l, 24, 18)}
          {#if on}<span class="lpk-ck" aria-hidden="true"><Icon name="check" /></span>{/if}
        </button>
      {/each}
    </div>
  {/if}
</span>
