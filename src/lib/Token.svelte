<script lang="ts">
  import type { Lang } from './api'
  import { letterOf } from './people'

  let { lang, name, colour, you = false }: { lang: Lang; name: string; colour: string; you?: boolean } = $props()
</script>

<span class={{ you }} style:--colour={colour} aria-hidden="true">{letterOf(name, lang)}</span>

<style>
  span {
    display: grid;
    flex: none;
    place-items: center;
    width: 38px;
    height: 38px;
    border: 2px solid var(--ink);
    border-radius: 50%;
    background: var(--colour);
    box-shadow: inset 0 0 0 3px #b98147, inset 0 0 0 5px var(--ink);
    color: #fff;
    font: 800 18px/1 var(--serif);
  }
  .you {
    box-shadow: inset 0 0 0 3px #ffe08a, inset 0 0 0 5px var(--ink);
  }
</style>
