<script lang="ts">
  import VocabularyPicture from './VocabularyPicture.svelte';

  type Prompt = {
    en: string;
    ru: string;
    da: string;
    rest: string;
  };

  const prompts: Prompt[] = [
    { en: 'to live in a big city', ru: 'жить в большом городе', da: 'elada', rest: 'suures linnas' },
    { en: 'to write memoirs', ru: 'писать мемуары', da: 'kirjutada', rest: 'memuaare' },
    { en: 'to work at home', ru: 'работать дома', da: 'töötada', rest: 'kodus' },
    { en: 'to play with a dog or a cat', ru: 'играть с собакой или кошкой', da: 'mängida', rest: 'koera või kassiga' },
    { en: 'to sit in a café', ru: 'сидеть в кафе', da: 'istuda', rest: 'kohvikus' },
    { en: 'to walk in a forest or a park', ru: 'гулять в лесу или в парке', da: 'kõndida', rest: 'metsas või pargis' },
    { en: 'to clean the bathroom', ru: 'убирать ванную', da: 'koristada', rest: 'vannituba' },
    { en: 'to travel by plane', ru: 'путешествовать самолётом', da: 'reisida', rest: 'lennukiga' },
    { en: 'to be late for the Estonian class', ru: 'опаздывать на урок эстонского', da: 'hilineda', rest: 'eesti keele tundi' },
    { en: 'to call mother every day', ru: 'звонить маме каждый день', da: 'helistada', rest: 'emale iga päev' },
    { en: 'to dream about a nice life', ru: 'мечтать о красивой жизни', da: 'unistada', rest: 'ilusast elust' },
    { en: 'to swim in cold water', ru: 'плавать в холодной воде', da: 'ujuda', rest: 'külmas vees' },
    { en: 'to take pictures with a phone', ru: 'фотографировать на телефон', da: 'teha', rest: 'pilte telefoniga' },
    { en: 'to meet the boss', ru: 'встречаться с начальником', da: 'kohtuda', rest: 'ülemusega' },
  ];

  let choices: string[] = prompts.map(() => 'meeldib');
</script>

<div class="meeldib">
  <h2>MULLE MEELDIB / MULLE EI MEELDI + DA</h2>

  <ol>
    {#each prompts as prompt, i (prompt.da)}
      <li>
        <div class="prompt">
          <VocabularyPicture word={prompt.da} hint={prompt.en + ' · ' + prompt.ru} size={40} />
          <div class="sentence-content">
            <select bind:value={choices[i]} aria-label="meeldib või ei meeldi: {prompt.en}">
              <option value="meeldib">meeldib</option>
              <option value="ei meeldi">ei meeldi</option>
            </select>
            <span class="sentence">Mulle {choices[i]} {prompt.da} {prompt.rest}.</span>
            <span class="hint">({prompt.en} · {prompt.ru})</span>
          </div>
        </div>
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

  .prompt {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .sentence-content {
    flex: 1;
    min-width: 0;
    line-height: 1.6;
    overflow-wrap: anywhere;
  }

  select {
    box-sizing: border-box;
    max-width: 100%;
    font: inherit;
    margin-right: 0.4em;
  }

  @media (max-width: 480px) {
    .prompt {
      align-items: flex-start;
    }

    select {
      margin-bottom: 0.3em;
    }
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
