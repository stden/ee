<script lang="ts">
  type Verb = {
    ma: string;
    da: string;
    n: string;
    highlight?: boolean;
  };

  const verbs: Verb[] = [
    { ma: '', da: '', n: 'olen' },
    { ma: 'elama', da: 'elada', n: 'elan', highlight: true },
    { ma: '', da: '', n: 'räägin' },
    { ma: '', da: '', n: 'ütlen' },
    { ma: '', da: '', n: 'söön' },
    { ma: '', da: '', n: 'joon' },
    { ma: 'kirjutama', da: 'kirjutada', n: 'kirjutan', highlight: true },
    { ma: '', da: '', n: 'loen' },
    { ma: 'töötama', da: 'töötada', n: 'töötan', highlight: true },
    { ma: 'mängima', da: 'mängida', n: 'mängin', highlight: true },
    { ma: '', da: '', n: 'puhkan' },
    { ma: '', da: '', n: 'lähen' },
    { ma: '', da: '', n: 'tulen' },
    { ma: '', da: '', n: 'käin' },
    { ma: '', da: '', n: 'ostan' },
    { ma: '', da: '', n: 'müün' },
    { ma: '', da: '', n: 'jooksen' },
  ];

  let meanings: string[] = verbs.map(() => '');
</script>

<div class="verb-table">
  <table>
    <thead>
      <tr>
        <th>MA</th>
        <th>DA</th>
        <th>N</th>
        <th>tähendus</th>
      </tr>
    </thead>
    <tbody>
      {#each verbs as verb, i (verb.n)}
        <tr class:highlight={verb.highlight}>
          <td>{verb.ma}</td>
          <td>{verb.da}</td>
          <td>{verb.n}</td>
          <td><input bind:value={meanings[i]} aria-label="tähendus: {verb.n}" /></td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .verb-table {
    margin-top: 30px;
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.95em;
  }

  th,
  td {
    border: 1px solid #333;
    padding: 6px 8px;
    text-align: left;
  }

  tr.highlight td {
    background-color: #7fe9ff;
    color: #111;
  }

  input {
    width: 100%;
    box-sizing: border-box;
    font: inherit;
    color: inherit;
    border: none;
    background: transparent;
    padding: 2px;
  }
</style>
