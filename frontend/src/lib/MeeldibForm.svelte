<script lang="ts">
  import LetterButtons from './LetterButtons.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { normalize } from './quiz';
  import { meeldibItems as items } from './meeldibItems';

  let choices: string[] = items.map(() => 'meeldib');
  let verbs: string[] = items.map(() => '');
  // Обратная связь показывается после проверки и потом обновляется при правке полей.
  let checked = false;
  let activeInput: HTMLInputElement | null = null;

  function isCorrect(index: number): boolean {
    return items[index].answers.includes(normalize(verbs[index]));
  }
</script>

<div class="meeldib-form">
  <h2>MULLE MEELDIB / MULLE EI MEELDI + TEGUSÕNA</h2>

  <form
    onsubmit={(event) => {
      event.preventDefault();
      checked = true;
    }}
    onfocusin={(event) => {
      if (event.target instanceof HTMLInputElement) activeInput = event.target;
    }}
  >
    <ol>
      {#each items as item, i}
        <li>
          <div class="prompt">
            <VocabularyPicture word={item.answers[0]} hint={item.en} size={40} />
            <div class="sentence-content">
              Mulle
              <select bind:value={choices[i]} aria-label="meeldib või ei meeldi: {item.en}">
                <option value="meeldib">meeldib</option>
                <option value="ei meeldi">ei meeldi</option>
              </select>
              <input
                bind:value={verbs[i]}
                autocomplete="off"
                autocapitalize="none"
                autocorrect="off"
                spellcheck={false}
                lang="et"
                aria-label="tegusõna: {item.en}"
                class:right={checked && isCorrect(i)}
                class:wrong={checked && !isCorrect(i)}
              />
              {item.rest}
              <span class="hint">({item.en})</span>
              {#if checked}
                {#if isCorrect(i)}
                  <span class="ok">Õige!</span>
                {:else}
                  <span class="bad">Vale. Õige: <strong lang="et">{item.answers[0]}</strong></span>
                {/if}
              {/if}
            </div>
          </div>
        </li>
      {/each}
    </ol>

    <LetterButtons target={activeInput} />
    <button type="submit">Kontrolli</button>
  </form>
</div>

<style>
  .meeldib-form {
    margin-top: 30px;
    text-align: left;
  }

  ol {
    padding-left: 1.5em;
  }

  li {
    margin-bottom: 0.6em;
  }

  .prompt {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .sentence-content {
    flex: 1;
    min-width: 0;
    line-height: 1.8;
    overflow-wrap: anywhere;
  }

  select {
    box-sizing: border-box;
    max-width: 100%;
    font: inherit;
    margin-right: 0.4em;
  }

  input {
    box-sizing: border-box;
    max-width: calc(100% - 0.6em);
    font: inherit;
    width: 9em;
    padding: 2px 6px;
    margin: 0 0.3em;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    vertical-align: middle;
  }

  @media (max-width: 480px) {
    .prompt {
      align-items: flex-start;
    }

    input,
    select {
      margin-bottom: 0.3em;
    }
  }

  input.right {
    background-color: rgba(46, 204, 113, 0.35);
  }

  input.wrong {
    background-color: rgba(255, 107, 107, 0.35);
  }

  button {
    font: inherit;
    padding: 8px 16px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
    cursor: pointer;
  }

  .hint {
    opacity: 0.7;
    font-size: 0.9em;
    margin-left: 0.3em;
  }

  .ok {
    margin-left: 0.5em;
    font-weight: 600;
    color: #1a9c4a;
  }

  .bad {
    margin-left: 0.5em;
    font-weight: 600;
    color: #d32f2f;
  }
</style>
