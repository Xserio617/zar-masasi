<script lang="ts">
  import type { GameEvent } from './api'
  import { marks } from './marks'

  let { text, events = [], live = false }: { text: string; events?: GameEvent[]; live?: boolean } = $props()
</script>

{#each marks(text, events, live) as p}{#if p.kind === 'plain'}{p.text}{:else}<span class={p.kind}>{p.text}</span
    >{/if}{/each}

<style>
  .speech {
    color: #f3dfae;
  }
  .act {
    font-style: italic;
  }
  .faint {
    color: var(--soft);
    font-style: italic;
  }
  .place {
    display: block;
    margin-bottom: 0.5em;
    color: var(--brass);
    font: 600 18px/1.4 var(--sans);
  }
  .blow {
    font-size: 1.12em;
    font-weight: 800;
  }
</style>
