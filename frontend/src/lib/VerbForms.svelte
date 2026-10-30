<script lang="ts">
  import { verbForms, tenseLabels } from './verbForms';
  import SonaveebLink from './SonaveebLink.svelte';
  import Accuracy from './Accuracy.svelte';
</script>

<div class="verb-forms">
  <table>
    <thead>
      <tr>
        <th>MA</th>
        <th>DA</th>
        <th>{tenseLabels.present}</th>
        <th>{tenseLabels.pastMa}</th>
        <th>{tenseLabels.pastTa}</th>
        <th>Meaning · Значение</th>
      </tr>
    </thead>
    <tbody>
      {#each verbForms as form (form.ma)}
        <tr>
          <td><SonaveebLink word={form.ma} /></td>
          <td>{form.da}</td>
          <td>{form.present} <Accuracy word={form.present} /></td>
          <td>{form.pastMa} <Accuracy word={form.pastMa} /></td>
          <td>{form.pastTa} <Accuracy word={form.pastTa} /></td>
          <td>{form.en} · {form.ru}</td>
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

  tbody tr:nth-child(even) td {
    background-color: rgba(128, 128, 128, 0.1);
  }
</style>
