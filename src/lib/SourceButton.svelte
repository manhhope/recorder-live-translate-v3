<script lang="ts">
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import type { Level } from "./app.svelte.ts";

  // `onToggle`: ben cha quyet dinh (giua phien phai hoi loi truoc khi doi); khong co thi chi doi co cuc bo.
  let { kind, on = $bindable(), level, onToggle, disabled = false }: { kind: "sys" | "mic"; on: boolean; level: Level; onToggle?: () => void; disabled?: boolean } = $props();

  const mark = $derived(level === "clip" ? "!" : level === "none" ? "×" : "");
  const stateKey = $derived(on ? level : "idle");
  const shortName = $derived($_(kind === "sys" ? "src.label.sys" : "src.label.mic"));
  const aria = $derived(shortName + ": " + $_("src.state." + stateKey));
  const tip = $derived(
    $_("cfg.audio.group") + ": " + $_(kind === "sys" ? "src.name.sys" : "src.name.mic") + $_("src.tip.on") + " " +
    $_("src.state." + stateKey) + $_("src.tip.toggle"),
  );
</script>

<button type="button" class="srcb tipr s-{stateKey} {on ? 'on' : ''}" aria-pressed={on} aria-label={aria} {disabled} data-tip={tip}
  onclick={() => (onToggle ? onToggle() : (on = !on))}>
  <Icon name={kind === "sys" ? "display" : "mic"} />
  <span class="sl" aria-hidden="true">{shortName}</span>
  <span class="mt" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
  <span class="mk" aria-hidden="true">{mark}</span>
</button>
