<script lang="ts">
  import { t } from './i18n'
  import type { Lang } from './api'

  /** Covers the map while the table changes from one place to the next. */
  let { lang, title, back, open }: { lang: Lang; title: string; back: boolean; open: boolean } = $props()
</script>

<div class={['arrival', { open }]} aria-hidden="true">
  <i></i><i></i>
  <div class="name">
    <h2>{title}</h2>
    {#if back}<p>{t(lang, 'arrival.back')}</p>{/if}
  </div>
</div>

<style>
  .arrival {
    position: absolute;
    inset: 0;
    z-index: 2;
    display: grid;
    place-items: center;
    overflow: hidden;
  }
  /* Two doors of cloth that meet in the middle. */
  i {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 50.5%;
    background: #0b1b12 url('../assets/ui/cloth.png') 0 0 / 192px;
    image-rendering: pixelated;
    animation: close 0.55s cubic-bezier(0.3, 0, 0.3, 1) backwards;
    transition: transform 0.7s cubic-bezier(0.5, 0, 0.7, 0.4);
  }
  i:first-child {
    --out: -101%;
    left: 0;
    border-right: 3px solid #8a5c24;
  }
  i:nth-child(2) {
    --out: 101%;
    right: 0;
    border-left: 3px solid #8a5c24;
  }
  .open i {
    transform: translateX(var(--out));
  }
  .name {
    position: relative;
    max-width: 88%;
    padding: 6px 26px 10px;
    border: 14px solid;
    border-image: url('../assets/ui/tray.png') 7 fill / 14px;
    image-rendering: pixelated;
    text-align: center;
    overflow-wrap: anywhere;
    animation: come 0.35s 0.5s backwards;
    transition: opacity 0.4s;
  }
  .open .name {
    opacity: 0;
  }
  h2 {
    font-size: clamp(30px, 3.4vw, 50px);
    font-weight: 800;
  }
  p {
    color: var(--brass);
  }
  @keyframes close {
    from {
      transform: translateX(var(--out));
    }
  }
  @keyframes come {
    from {
      opacity: 0;
      transform: scale(1.12);
    }
  }
</style>
