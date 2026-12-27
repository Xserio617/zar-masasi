<script lang="ts">
  import type { Lang, Usage } from './api'
  import { type Key, t } from './i18n'

  let { lang, last, total }: { lang: Lang; last: Usage | null; total: Usage } = $props()

  const ROWS: [Key, keyof Usage][] = [
    ['tokens.sent', 'input_tokens'],
    ['tokens.cached', 'cached_tokens'],
    ['tokens.received', 'output_tokens'],
  ]
  const format = $derived(new Intl.NumberFormat(lang))
  const sum = (u: Usage) => format.format(u.input_tokens + u.output_tokens)
</script>

<details>
  <summary
    >{last
      ? t(lang, 'tokens.both', { last: sum(last), total: sum(total) })
      : t(lang, 'tokens.total', { total: sum(total) })}</summary
  >
  <div class="box">
    <table>
      <thead>
        <tr><td></td><th scope="col">{t(lang, 'tokens.turn')}</th><th scope="col">{t(lang, 'tokens.adventure')}</th></tr>
      </thead>
      <tbody>
        {#each ROWS as [name, key]}
          <tr>
            <th scope="row">{t(lang, name)}</th>
            <td>{last ? format.format(last[key]) : '–'}</td>
            <td>{format.format(total[key])}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p>{t(lang, 'tokens.note')}</p>
  </div>
</details>

<style>
  details {
    position: relative;
    margin-left: auto;
  }
  summary {
    padding: 4px 0;
    color: var(--soft);
    cursor: pointer;
    font-variant-numeric: tabular-nums;
  }
  summary:hover {
    color: var(--bone);
  }
  .box {
    position: absolute;
    right: 0;
    bottom: 100%;
    z-index: 2;
    width: max-content;
    max-width: min(420px, 80vw);
    padding: 12px 16px;
    border: 2px solid var(--ink);
    border-radius: var(--radius);
    background: var(--deep);
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: 4px 0 4px 24px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  th {
    font-weight: 400;
    color: var(--soft);
  }
  tr > :first-child {
    padding-left: 0;
    text-align: left;
  }
  p {
    margin-top: 8px;
    color: var(--soft);
    font-size: 16px;
  }
</style>
