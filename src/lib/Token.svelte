<script lang="ts">
  import type { Lang } from './api'
  import { FRIEND_RIM, letterOf } from './people'

  interface Props {
    lang: Lang
    name: string
    colour: string
    you?: boolean
    friend?: boolean
    size?: number
  }
  let { lang, name, colour, you = false, friend = false, size = 38 }: Props = $props()
</script>

<span class={{ you }} style:--rim={friend ? FRIEND_RIM : null} style:--colour={colour} style:--size="{size}px" aria-hidden="true">{letterOf(name, lang)}</span>

<style>
  span {
    display: grid;
    flex: none;
    place-items: center;
    width: var(--size);
    height: var(--size);
    border: 2px solid var(--ink);
    border-radius: 50%;
    background: var(--colour);
    box-shadow: inset 0 0 0 3px var(--rim, #b98147), inset 0 0 0 5px var(--ink);
    color: #fff;
    font: 800 calc(var(--size) * 0.47) / 1 var(--serif);
  }
  .you {
    box-shadow: inset 0 0 0 3px #ffe08a, inset 0 0 0 5px var(--ink);
  }
</style>
