<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import { type Pair, fetchJson, gradationItems, plainWord, sonaveebUrl } from './sources';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';

  let pairs: Pair[] = [];
  let errorMessage = '';

  $: groups = [...new Set(pairs.map((pair) => pair.group))].map((group) => ({
    group,
    rows: pairs.filter((pair) => pair.group === group),
  }));

  $: items = gradationItems(pairs);

  function wholeWord(word: string): boolean {
    return /^\[[^\]]*\]$/.test(word);
  }

  function parts(word: string) {
    return word
      .split(/(\[[^\]]*\])/)
      .filter((part) => part !== '')
      .map((part) =>
        part.startsWith('[') ? { text: part.slice(1, -1), changed: true } : { text: part, changed: false },
      );
  }

  onMount(async () => {
    try {
      pairs = await fetchJson<Pair[]>('/api/gradation');
    } catch (error: any) {
      errorMessage = `Failed to fetch gradation: ${error.message}`;
      console.error(errorMessage);
    }
  });
</script>

<div class="gradation">
  <h2>Astmevaheldus: nimisõna</h2>

  {#if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if pairs.length === 0}
    <p>Laen sõnu...</p>
  {:else}
    {#each groups as group (group.group)}
      <h3>{group.group}</h3>
      <!-- svelte-ignore a11y_no_redundant_roles (Роль сохраняет семантику таблицы при мобильной CSS-сетке.) -->
      <table role="table">
        <thead>
          <tr>
            <th scope="col" aria-label="Pilt · Illustration"></th>
            <th scope="col">1 — singular · единственное</th>
            <th scope="col">K — plural · множественное</th>
            <th scope="col">Translation · Перевод</th>
          </tr>
        </thead>
        <tbody>
          {#each group.rows as row (row.id)}
            <tr>
              <td class="picture"><VocabularyPicture word={plainWord(row.sg)} hint={translationText(row.en, row.ru, row.tr)} /></td>
              <td class="form-cell" data-label="1 · ainsus">
                <span>
                  <a class="dict" href={sonaveebUrl(plainWord(row.sg))} target="_blank" rel="noopener" lang="et" title="Sõnaveeb">
                    {#each parts(row.sg) as part}<span class:changed={part.changed} class:whole-sg={part.changed && wholeWord(row.sg)}>{part.text}</span>{/each}
                  </a>
                  <Accuracy word={plainWord(row.sg)} />
                </span>
              </td>
              <td class="form-cell" data-label="K · mitmus">
                <span>
                  <a class="dict" href={sonaveebUrl(plainWord(row.pl))} target="_blank" rel="noopener" lang="et" title="Sõnaveeb">
                    {#each parts(row.pl) as part}<span class:changed={part.changed} class:whole-pl={part.changed && wholeWord(row.pl)}>{part.text}</span>{/each}
                  </a>
                  <Accuracy word={plainWord(row.pl)} />
                </span>
              </td>
              <td class="meaning"><DictionaryTranslations en={row.en} ru={row.ru} tr={row.tr} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/each}

    <p class="note">Muutuv osa on tõstetud esile · The changing part is highlighted · Изменяющаяся часть выделена.</p>

    <QuizTrainer title="Treening: 1 ja K" {items} />
  {/if}
</div>

<style>
  .gradation {
    margin-top: 30px;
    overflow-x: auto;
    text-align: left;
  }

  h3 {
    margin: 1.2em 0 0.4em;
    font-size: 1.05em;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 1.05em;
    background: #fff;
    color: #000;
  }

  th,
  td {
    border: 1px solid #000;
    padding: 8px 12px;
    text-align: left;
    line-height: 1.4;
  }

  th {
    font-weight: 600;
  }

  .picture {
    text-align: center;
    width: 48px;
    padding: 8px;
  }

  .dict {
    color: inherit;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }

  /* Цвета как в тетради: изменяющиеся буквы зелёные, слова целиком — зелёный и жёлтый фон. */
  .changed {
    color: #00b000;
    font-weight: 700;
  }

  .whole-sg {
    background-color: #00ff00;
    color: #000;
  }

  .whole-pl {
    background-color: #ffff00;
    color: #000;
  }

  .note {
    margin-top: 0.8em;
    opacity: 0.8;
  }

  @media (max-width: 640px), (pointer: coarse) and (max-height: 500px) {
    .gradation {
      overflow-x: visible;
    }

    table {
      display: block;
      background: transparent;
    }

    thead {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }

    tbody {
      display: grid;
      gap: 12px;
    }

    tbody tr {
      display: grid;
      grid-template-columns: 64px minmax(0, 1fr);
      border: 1px solid #666;
      border-radius: 10px;
      background: #fff;
      overflow: hidden;
    }

    td {
      min-width: 0;
      border: 0;
      overflow-wrap: anywhere;
    }

    .picture {
      grid-row: 1;
      width: auto;
    }

    .meaning {
      grid-column: 1 / -1;
      align-self: center;
    }

    .form-cell {
      display: grid;
      grid-column: 1 / -1;
      grid-template-columns: 92px minmax(0, 1fr);
      align-items: center;
      gap: 12px;
      border-top: 1px solid #ddd;
    }

    .form-cell::before {
      content: attr(data-label);
      font-size: 0.85em;
      font-weight: 600;
    }

    .form-cell:nth-child(2) {
      grid-column: 2;
      grid-row: 1;
    }

    .dict {
      display: inline-flex;
      align-items: center;
      min-width: 44px;
      min-height: 44px;
    }
  }
</style>
