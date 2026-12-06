<script lang="ts">
  // Khay anh dan vao popup Hoi AI (ADR-22 QD-7, US-74, AC-74.11): mot hang thu nho, nut go tung anh, dem n/4,
  // vong quay khi dang chuan bi. Chi nhan anh thu nho (data URL) va thong so hien thi: byte anh o lai ben Rust (RAM).
  import { _ } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { IMG_MAX, type ImageAdded } from "./api.ts";

  let { images, preparing = 0, onRemove }: { images: ImageAdded[]; preparing?: number; onRemove: (id: number) => void } = $props();
  const total = $derived(images.length + preparing);
</script>

{#if total > 0}
  <div class="itray" role="group" aria-label={$_("ask.img.tray_label", { values: { n: images.length, max: IMG_MAX } })} data-testid="img-tray">
    <ul class="thumbs">
      {#each images as im, i (im.image_id)}
        <li class="thumb" data-testid={`img-thumb-${i + 1}`}>
          {#if im.thumb}
            <img src={im.thumb} alt={$_("ask.img.preview_alt", { values: { n: i + 1 } })} width="36" height="36" />
          {:else}
            <span class="ph" role="img" aria-label={$_("ask.img.preview_alt", { values: { n: i + 1 } })}>{im.mime === "image/png" ? "PNG" : "JPG"}</span>
          {/if}
          <button type="button" class="rm" data-testid={`img-remove-${i + 1}`} aria-label={$_("ask.img.remove", { values: { n: i + 1 } })} title={$_("ask.img.remove", { values: { n: i + 1 } })} onclick={() => onRemove(im.image_id)}><Icon name="close" /></button>
          {#if im.thumb}<img class="zoom" src={im.thumb} alt="" aria-hidden="true" />{/if}
        </li>
      {/each}
      {#if preparing > 0}
        <li class="busy" role="status"><span class="spin" aria-hidden="true"></span><span>{$_("ask.img.processing")}</span></li>
      {/if}
    </ul>
    <span class="cnt" aria-hidden="true">{images.length}/{IMG_MAX}</span>
  </div>
{/if}

<style>
  .itray{display:flex;align-items:center;gap:8px;height:44px;flex:none;padding:0 2px}
  .thumbs{display:flex;gap:8px;align-items:center;list-style:none;margin:0;padding:0;flex:1;min-width:0;overflow-x:auto;overflow-y:visible}
  .thumb{position:relative;flex:none;width:36px;height:36px}
  .thumb img:not(.zoom),.thumb .ph{display:block;width:36px;height:36px;object-fit:cover;border-radius:6px;border:1px solid var(--rlt-line);background:var(--rlt-ctl);box-sizing:border-box}
  .thumb .ph{display:grid;place-items:center;font-size:10px;font-weight:600;color:var(--rlt-text2)}
  .rm{position:absolute;top:-8px;right:-8px;width:24px;height:24px;padding:0;display:grid;place-items:center;border:0;background:transparent;color:var(--rlt-text);cursor:pointer;border-radius:50%}
  .rm :global(.i){width:12px;height:12px;padding:2px;box-sizing:content-box;border-radius:50%;background:var(--rlt-card);border:1px solid var(--rlt-line)}
  .rm:hover :global(.i),.rm:focus-visible :global(.i){background:var(--rlt-rec);color:#fff;border-color:var(--rlt-rec)}
  .rm:focus-visible{outline:2px solid var(--rlt-acc,var(--rlt-fill));outline-offset:0}
  .zoom{display:none;position:absolute;bottom:calc(100% + 8px);left:0;z-index:25;max-width:160px;max-height:160px;border-radius:8px;border:1px solid var(--rlt-line);background:var(--rlt-card);box-shadow:var(--rlt-sh2);pointer-events:none}
  .thumb:hover .zoom,.thumb:focus-within .zoom{display:block}
  .busy{display:flex;align-items:center;gap:6px;font-size:11px;color:var(--rlt-text2)}
  .spin{width:14px;height:14px;border-radius:50%;border:2px solid var(--rlt-line);border-top-color:var(--rlt-acc,var(--rlt-fill));animation:rlt-img-spin .8s linear infinite}
  @keyframes rlt-img-spin{to{transform:rotate(360deg)}}
  .cnt{flex:none;font-size:11px;color:var(--rlt-text2);font-variant-numeric:tabular-nums}
  @media (prefers-reduced-motion:reduce){.spin{animation:none}}
</style>
