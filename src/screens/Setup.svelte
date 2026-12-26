<script lang="ts">
  import { untrack } from 'svelte'
  import attribution from '../../ATTRIBUTION.md?raw'
  import { type Lang, type Settings, type Setup, codeOf, saveSetup, testConnection } from '../lib/api'
  import { label, t } from '../lib/i18n'

  interface Props {
    lang: Lang
    setup: Setup
    onsaved: () => void
    onlang: (lang: Lang) => void
    onback?: () => void
  }
  let { lang, setup, onsaved, onlang, onback }: Props = $props()

  const DEEPSEEK_MODEL = 'deepseek-flash'
  const old = untrack(() => setup.settings)
  let provider = $state(old?.provider ?? 'deepseek')
  let address = $state(old?.base_url ?? '')
  let model = $state(old && old.provider !== 'deepseek' ? old.model : '')
  let key = $state('')
  let busy = $state(false)
  let result = $state('')
  let error = $state('')

  const settings = $derived<Settings>({
    provider,
    base_url: provider === 'openai_compat' ? address.trim() : '',
    model: provider === 'deepseek' ? DEEPSEEK_MODEL : model.trim(),
    lang,
  })
  // The key belongs to one address, so the note goes away when that changes.
  const keySaved = $derived(setup.hasKey && provider === old?.provider && settings.base_url === old.base_url)

  async function run(work: () => Promise<void>) {
    if (busy) return
    busy = true
    result = error = ''
    try {
      await work()
    } catch (e) {
      error = codeOf(e)
    }
    busy = false
  }
  const test = () =>
    run(async () => {
      const answer = await testConnection(settings, key || null)
      result = t(lang, answer === 'ready' ? 'setup.ready' : 'setup.noTools')
    })
  const save = () =>
    run(async () => {
      await saveSetup(settings, key || null)
      key = ''
      onsaved()
    })
</script>

<div class="setup">
  <aside>
    <h1>{t(lang, 'app.name')}</h1>
    <div class="about">
      <p>{t(lang, 'app.about')}</p>
      <details>
        <summary>{t(lang, 'setup.licence')}</summary>
        <p>{attribution.replace(/^#.*\n+/, '')}</p>
      </details>
    </div>
  </aside>
  <form
    onsubmit={(e) => {
      e.preventDefault()
      save()
    }}
  >
    <div class="pair">
      <label class="field">
        {t(lang, 'setup.lang')}
        <select value={lang} onchange={(e) => onlang(e.currentTarget.value as Lang)}>
          <option value="tr">Türkçe</option>
          <option value="en">English</option>
        </select>
      </label>
      <label class="field">
        {t(lang, 'setup.provider')}
        <select bind:value={provider}>
          <option value="deepseek">DeepSeek</option>
          <option value="anthropic">Anthropic</option>
          <option value="openai_compat">{t(lang, 'setup.compat')}</option>
        </select>
      </label>
    </div>
    {#if provider === 'openai_compat'}
      <div class="field">
        <label for="address">{t(lang, 'setup.address')}</label>
        <input id="address" bind:value={address} placeholder="https://openrouter.ai/api/v1" spellcheck="false" />
        <small>{t(lang, 'setup.addressHint')}</small>
      </div>
    {/if}
    {#if provider !== 'deepseek'}
      <label class="field">
        {t(lang, 'setup.model')}
        <input bind:value={model} placeholder={t(lang, 'setup.modelHint')} spellcheck="false" />
      </label>
    {/if}
    <div class="field">
      <label for="key">{t(lang, 'setup.key')}</label>
      <input id="key" type="password" bind:value={key} autocomplete="off" />
      <small>{t(lang, keySaved ? 'setup.keySaved' : 'setup.keyHint')}</small>
      {#if provider === 'deepseek' && !keySaved}<small>{t(lang, 'setup.deepseekHint')}</small>{/if}
      <small>{t(lang, 'setup.privacy')}</small>
    </div>
    <div class="row">
      <button class="btn" disabled={busy}>{t(lang, old ? 'setup.save' : 'setup.start')}</button>
      <button class="btn quiet" type="button" disabled={busy} onclick={test}>{t(lang, 'setup.test')}</button>
      {#if onback}
        <button class="btn quiet" type="button" onclick={onback}>{t(lang, 'setup.back')}</button>
      {/if}
    </div>
    <p role="status">{busy ? t(lang, 'setup.testing') : result}</p>
    {#if error}<p class="error" role="alert">{label(lang, 'error', error)}</p>{/if}
  </form>
</div>

<style>
  .setup {
    display: grid;
    grid-template-columns: minmax(280px, 5fr) 7fr;
    min-height: 100%;
  }
  aside {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 32px;
    padding: 56px 48px;
    background: var(--walnut);
  }
  .about {
    display: grid;
    gap: 16px;
    max-width: 36ch;
  }
  details p {
    margin-top: 8px;
    font-size: 15px;
    overflow-wrap: anywhere;
  }
  summary {
    cursor: pointer;
  }
  form {
    display: grid;
    align-content: center;
    gap: 20px;
    max-width: 640px;
    padding: 40px 56px;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 20px;
  }
  small {
    font-size: 16px;
    color: var(--soft);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
  }
</style>
