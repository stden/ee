<script lang="ts">
  import { onMount } from 'svelte';
  import LetterButtons from './LetterButtons.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Verb, fetchJson } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

  type FormKey = 'ma' | 'da' | 'n';

  const forms: { label: string; key: FormKey }[] = [
    { label: 'MA', key: 'ma' },
    { label: 'DA', key: 'da' },
    { label: 'N', key: 'n' },
  ];

  let verbs: Verb[] = [];
  let typed: string[] = [];
  let errorMessage = '';
  let activeInput: HTMLInputElement | null = null;

  onMount(async () => {
    try {
      // Caddy will proxy /api/verbs to the Rust backend
      verbs = await fetchJson<Verb[]>('/api/verbs');
      typed = verbs.map(() => '');
    } catch (error: any) {
      errorMessage = `Failed to fetch verbs: ${error.message}`;
      console.error(errorMessage);
    }
  });

  // Ы принимается как o; регистр и лишние пробелы не важны.
  function matchKey(text: string): string {
    return text.trim().replace(/\s+/g, ' ').toLowerCase().replaceAll('ы', 'o');
  }

  // Какую форму ввели (MA, DA или N); null, пока ввод не совпал ни с одной.
  function matchedForm(verb: Verb, text: string): FormKey | null {
    const key = matchKey(text);
    if (!key) return null;
    return forms.find((form) => verb[form.key] === key)?.key ?? null;
  }
</script>

<div
  class="verb-recall"
  onfocusin={(event) => {
    if (event.target instanceof HTMLInputElement) activeInput = event.target;
  }}
>
  <h3>Sisesta mis tahes vorm · введи любую форму</h3>

  {#if errorMessage}
    <p class="warn">{errorMessage}</p>
  {:else if verbs.length === 0}
    <p>Laen verbe...</p>
  {:else}
    <ol>
      {#each verbs as verb, i (verb.id)}
        {@const matched = matchedForm(verb, typed[i])}
        <li>
          <span class="verb-hint">
            <VocabularyPicture word={verb.ma} hint={translationText(verb.en, verb.ru, verb.tr)} size={36} />
            <span class="en"><DictionaryTranslations en={verb.en} ru={verb.ru} tr={verb.tr} /></span>
          </span>
          <input bind:value={typed[i]} autocomplete="off" autocapitalize="none" autocorrect="off" spellcheck={false} lang="et" aria-label="verbivorm: {verb.en}" />
          {#if matched}
            <span class="forms">
              {#each forms as form}
                <span class:matched={form.key === matched}>{form.label}: <strong lang="et">{verb[form.key]}</strong></span>
              {/each}
            </span>
          {/if}
        </li>
      {/each}
    </ol>
    <LetterButtons target={activeInput} />
  {/if}
</div>

<style>
  .verb-recall {
    margin-top: 30px;
    text-align: left;
  }

  ol {
    padding-left: 1.5em;
  }

  li {
    margin-bottom: 0.5em;
  }

  .verb-hint {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 11em;
    vertical-align: middle;
  }

  .en {
    opacity: 0.8;
  }

  input {
    font: inherit;
    width: 10em;
    padding: 2px 6px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  .forms {
    margin-left: 0.8em;
    word-spacing: 0.2em;
  }

  .forms span {
    margin-right: 1em;
  }

  .matched {
    font-weight: 700;
    color: #1a9c4a;
  }

  .warn {
    color: #b26a00;
  }
</style>
