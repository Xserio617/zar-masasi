<script lang="ts">
  import type { Bond, Lang } from './api'
  import { closenessOf, moodOf } from './bonds'
  import { t } from './i18n'

  let { lang, bond }: { lang: Lang; bond: Bond } = $props()
  const pace = $derived(new Intl.NumberFormat(lang, { maximumFractionDigits: 2 }).format(bond.pace / 100))
  const notes = $derived([
    ...(bond.romance ? [t(lang, 'bond.romance')] : []),
    ...(bond.tie === 'stranger' ? [] : [t(lang, `bond.${bond.tie}`)]),
    t(lang, 'bond.mood', { mood: t(lang, `mood.${moodOf(bond.mood)}`) }),
    ...(bond.mourns ? [t(lang, 'bond.mourns', { name: bond.mourns })] : []),
  ])
</script>

<div class="bond">
  <span>{t(lang, `close.${closenessOf(bond.closeness)}`)}</span>
  <span class="numbers">
    {t(lang, 'bond.closeness', { points: String(bond.closeness).replace('-', '−') })}, <span title={t(lang, 'bond.paceNote')}
      >{t(lang, 'bond.pace', { pace })}</span
    >
  </span>
  <div class="bar" aria-hidden="true">
    <i class={{ bad: bond.closeness < 0 }} style:width="{Math.abs(bond.closeness) / 2}%"></i>
  </div>
  <p>{notes.join(' ')}</p>
</div>

<style>
  .bond {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 3px 12px;
    margin: 4px 0;
    font-size: 16px;
    line-height: 1.25;
  }
  .numbers {
    color: var(--soft);
  }
  .bar,
  p {
    grid-column: span 2;
  }
  /* The middle is where people start who have just met. */
  .bar {
    position: relative;
    height: 10px;
    border: 2px solid var(--ink);
    background: linear-gradient(var(--soft) 0 0) center / 2px 100% no-repeat #1c3a29;
  }
  .bar i {
    position: absolute;
    left: 50%;
    height: 100%;
    background: linear-gradient(#ffe08a 0 1px, #d9ab4a 1px);
    transition: width 0.5s;
  }
  .bar .bad {
    right: 50%;
    left: auto;
    background: linear-gradient(#e0705a 0 1px, #bd4c45 1px);
  }
  p {
    color: var(--soft);
  }
</style>
