<script lang="ts">
  import type { Lang } from './api'
  import { letterOf } from './people'

  interface Props {
    lang: Lang
    name: string
    colour: string
    /** The picture. Until there is one, a figure with the first letter holds its place. */
    src?: string
  }
  let { lang, name, colour, src }: Props = $props()
</script>

<div class="portrait" style:--colour={colour} aria-hidden="true">
  {#if src}<img {src} alt="" />{:else}
    <svg viewBox="0 0 80 80">
      <path d="M40 14c-10 0-16 7-16 17s7 19 16 19 16-9 16-19-6-17-16-17ZM8 80c1-17 12-25 32-25s31 8 32 25Z" />
    </svg>
    <span>{letterOf(name, lang)}</span>
  {/if}
</div>

<style>
  .portrait {
    position: relative;
    flex: none;
    width: 84px;
    height: 84px;
    overflow: hidden;
    border: 2px solid var(--ink);
    outline: 3px solid #b98147;
    outline-offset: -5px;
    background: color-mix(in srgb, var(--colour) 55%, var(--deep));
  }
  img,
  svg {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  path {
    fill: color-mix(in srgb, var(--colour) 75%, white);
  }
  span {
    position: absolute;
    inset: auto 0 5px;
    color: var(--ink);
    text-align: center;
    font: 800 20px/1 var(--serif);
  }
</style>
