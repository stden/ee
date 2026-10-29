<script lang="ts">
  type Prompt = {
    en: string;
    da: string;
    rest: string;
  };

  const prompts: Prompt[] = [
    { en: 'to live in a big city', da: 'elada', rest: 'suures linnas' },
    { en: 'to write memoirs', da: 'kirjutada', rest: 'memuaare' },
    { en: 'to work at home', da: 'töötada', rest: 'kodus' },
    { en: 'to play with a dog or a cat', da: 'mängida', rest: 'koera või kassiga' },
    { en: 'to sit in a café', da: 'istuda', rest: 'kohvikus' },
    { en: 'to walk in a forest or a park', da: 'kõndida', rest: 'metsas või pargis' },
    { en: 'to clean the bathroom', da: 'koristada', rest: 'vannituba' },
    { en: 'to travel by plane', da: 'reisida', rest: 'lennukiga' },
    { en: 'to be late for the Estonian class', da: 'hilineda', rest: 'eesti keele tundi' },
    { en: 'to call mother every day', da: 'helistada', rest: 'emale iga päev' },
    { en: 'to dream about a nice life', da: 'unistada', rest: 'ilusast elust' },
    { en: 'to swim in cold water', da: 'ujuda', rest: 'külmas vees' },
    { en: 'to take pictures with a phone', da: 'teha', rest: 'pilte telefoniga' },
    { en: 'to meet the boss', da: 'kohtuda', rest: 'ülemusega' },
  ];

  let choices: string[] = prompts.map(() => 'meeldib');
</script>

<div class="meeldib">
  <h2>MULLE MEELDIB / MULLE EI MEELDI + DA</h2>

  <ol>
    {#each prompts as prompt, i (prompt.da)}
      <li>
        <select bind:value={choices[i]} aria-label="meeldib või ei meeldi: {prompt.en}">
          <option value="meeldib">meeldib</option>
          <option value="ei meeldi">ei meeldi</option>
        </select>
        <span class="sentence">Mulle {choices[i]} {prompt.da} {prompt.rest}.</span>
        <span class="hint">({prompt.en})</span>
      </li>
    {/each}
  </ol>

  <p class="story">
    SIIS KUI ... EI TÖÖTA, AGA ON PALJU RAHA, MÄNGIN TERVE PÄEV IGA PÄEV, REISIN KOGU AEG, MAGAN JA PUHKAN PALJU;
    SUUR JA ILUS KODU, KORISTAJA, KALLIS AUTO, JOON ÕLUT IGA PÄEV.
  </p>
</div>

<style>
  .meeldib {
    margin-top: 30px;
    text-align: left;
  }

  ol {
    padding-left: 1.5em;
  }

  li {
    margin-bottom: 0.6em;
  }

  select {
    font: inherit;
    margin-right: 0.4em;
  }

  .hint {
    opacity: 0.7;
    font-size: 0.9em;
  }

  .story {
    margin-top: 1.5em;
    line-height: 1.5;
  }
</style>
