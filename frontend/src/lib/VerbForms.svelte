<script lang="ts">
  import { verbForms, tenseLabels } from './verbForms';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
  import VocabularyPicture from './VocabularyPicture.svelte';
  import DictionaryTranslations from './DictionaryTranslations.svelte';
  import { translationText } from './dictionaryTranslations.js';
</script>

<div class="verb-forms">
  <!-- svelte-ignore a11y_no_redundant_roles (Роль сохраняет семантику таблицы при мобильной CSS-сетке.) -->
  <table role="table">
    <thead>
      <tr>
        <th scope="col" aria-label="Pilt · Illustration"></th>
        <th scope="col">MA</th>
        <th scope="col">DA</th>
        <th scope="col">{tenseLabels.present}</th>
        <th scope="col">{tenseLabels.pastMa}</th>
        <th scope="col">{tenseLabels.pastTa}</th>
        <th scope="col">Meaning · Значение</th>
      </tr>
    </thead>
    <tbody>
      {#each verbForms as form (form.ma)}
        <tr>
          <td class="picture"><VocabularyPicture word={form.ma} hint={translationText(form.en, form.ru, form.tr)} /></td>
          <td class="form-cell" data-label="MA"><span><SonaveebLink word={form.ma} /></span></td>
          <td class="form-cell" data-label="DA"><span lang="et">{form.da}</span></td>
          <td class="form-cell" data-label="Olevik · ma"><span lang="et">{form.present} <Accuracy word={form.present} /></span></td>
          <td class="form-cell" data-label="Minevik · ma"><span lang="et">{form.pastMa} <Accuracy word={form.pastMa} /></span></td>
          <td class="form-cell" data-label="Minevik · ta"><span lang="et">{form.pastTa} <Accuracy word={form.pastTa} /></span></td>
          <td class="meaning"><DictionaryTranslations en={form.en} ru={form.ru} tr={form.tr} /></td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .verb-forms {
    margin-top: 30px;
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 1.05em;
  }

  th,
  td {
    border: 1px solid #666;
    padding: 10px 12px;
    text-align: left;
    line-height: 1.4;
  }

  th {
    font-weight: 600;
    background-color: rgba(128, 128, 128, 0.25);
  }

  .picture {
    width: 48px;
    padding: 8px;
    text-align: center;
  }

  tbody tr:nth-child(even) td {
    background-color: rgba(128, 128, 128, 0.1);
  }

  @media (max-width: 640px), (pointer: coarse) and (max-height: 500px) {
    .verb-forms {
      overflow-x: visible;
    }

    table {
      display: block;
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
      overflow: hidden;
    }

    td {
      min-width: 0;
      border: 0;
      padding: 8px 12px;
      overflow-wrap: anywhere;
    }

    tbody tr:nth-child(even) td {
      background: transparent;
    }

    .picture {
      grid-row: 1;
      width: auto;
      padding: 8px;
    }

    .meaning {
      grid-column: 1 / -1;
      align-self: center;
    }

    .form-cell {
      display: grid;
      grid-column: 1 / -1;
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: center;
      gap: 12px;
      border-top: 1px solid var(--border);
    }

    .form-cell::before {
      content: attr(data-label);
      font-size: 0.8em;
      line-height: 1.3;
    }

    .form-cell:nth-child(2) {
      grid-column: 2;
      grid-row: 1;
    }

    .form-cell :global(a) {
      display: inline-flex;
      align-items: center;
      min-width: 44px;
      min-height: 44px;
    }
  }
</style>
