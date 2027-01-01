<script lang="ts">
  const maForms = ['elama', 'kirjutama', 'töötama', 'mängima'];
  const daForms = ['elada', 'kirjutada', 'töötada', 'mängida'];

  const maExamples = [
    { et: 'Ma lähen mängima.', ru: 'Я иду играть.', en: "I'm going to play." },
    { et: 'Ma pean töötama.', ru: 'Я должен работать.', en: 'I must work.' },
    { et: 'Ma hakkan kirjutama.', ru: 'Я начинаю писать.', en: "I'm starting to write." },
  ];

  const daExamples = [
    { et: 'Ma tahan töötada.', ru: 'Я хочу работать.', en: 'I want to work.' },
    { et: 'Ma oskan kirjutada.', ru: 'Я умею писать.', en: 'I know how to write.' },
    { et: 'Mulle meeldib elada suures linnas.', ru: 'Мне нравится жить в большом городе.', en: 'I like living in a big city.' },
  ];

  const mistakes = [
    { wrong: 'Ma tahan töötama', right: 'Ma tahan töötada' },
    { wrong: 'Ma pean töötada', right: 'Ma pean töötama' },
  ];
</script>

<div class="infographic">
  <h2>MA and DA infinitive: which one when · MA- и DA-инфинитив: какой когда</h2>

  <svg viewBox="0 0 760 320" role="img" aria-label="Схема: какой инфинитив стоит после глагола" font-family="system-ui, 'Segoe UI', Roboto, sans-serif">
    <defs>
      <marker id="ma-da-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
        <path d="M 0 0 L 10 5 L 0 10 z" fill="#888" />
      </marker>
    </defs>
    <rect x="200" y="12" width="360" height="66" rx="12" fill="#fff59d" />
    <text x="380" y="40" text-anchor="middle" font-size="17" font-weight="600" fill="#111">Verb before the infinitive</text>
    <text x="380" y="62" text-anchor="middle" font-size="14" fill="#444">Глагол перед инфинитивом</text>
    <path d="M 300 78 L 195 150" fill="none" stroke="#888" stroke-width="2" marker-end="url(#ma-da-arrow)" />
    <path d="M 460 78 L 565 150" fill="none" stroke="#888" stroke-width="2" marker-end="url(#ma-da-arrow)" />
    <rect x="20" y="154" width="350" height="150" rx="12" fill="#b9f6ca" />
    <text x="195" y="188" text-anchor="middle" font-size="21" font-weight="700" fill="#111">MA (-ma)</text>
    <text x="195" y="218" text-anchor="middle" font-size="15" fill="#111">pean, hakkan, lähen, tulen</text>
    <text x="195" y="250" text-anchor="middle" font-size="14" fill="#111">purpose, obligation, start of an action</text>
    <text x="195" y="274" text-anchor="middle" font-size="14" fill="#444">цель, обязанность, начало действия</text>
    <rect x="390" y="154" width="350" height="150" rx="12" fill="#b2ebf2" />
    <text x="565" y="188" text-anchor="middle" font-size="21" font-weight="700" fill="#111">DA (-da)</text>
    <text x="565" y="218" text-anchor="middle" font-size="15" fill="#111">tahan, oskan, saan, võin, meeldib</text>
    <text x="565" y="250" text-anchor="middle" font-size="14" fill="#111">wish, skill, possibility, feeling</text>
    <text x="565" y="274" text-anchor="middle" font-size="14" fill="#444">желание, умение, возможность, чувство</text>
  </svg>

  <div class="cards">
    <article class="card ma">
      <h3>MA-infinitive · MA-инфинитив (-ma)</h3>
      <div class="chips">
        {#each maForms as form}<span class="chip">{form}</span>{/each}
      </div>
      <p><strong>Meaning · Значение:</strong> purpose, obligation, start of an action · цель, обязанность, начало действия</p>
      <p>
        <strong>Hints · Подсказки:</strong> pean (must · должен), hakkan (start · начинаю), lähen / tulen (go / come + purpose · иду / прихожу + цель)
      </p>
      <ul>
        {#each maExamples as example}
          <li><span lang="et">{example.et}</span> — {example.en} · {example.ru}</li>
        {/each}
      </ul>
    </article>

    <article class="card da">
      <h3>DA-infinitive · DA-инфинитив (-da)</h3>
      <div class="chips">
        {#each daForms as form}<span class="chip">{form}</span>{/each}
      </div>
      <p><strong>Meaning · Значение:</strong> wish, skill, possibility, feeling · желание, умение, возможность, чувство</p>
      <p>
        <strong>Hints · Подсказки:</strong> tahan (want · хочу), oskan (know how · умею), saan / võin (can, may · могу, можно), meeldib (like · нравится)
      </p>
      <ul>
        {#each daExamples as example}
          <li><span lang="et">{example.et}</span> — {example.en} · {example.ru}</li>
        {/each}
      </ul>
    </article>
  </div>

  <div class="mistakes">
    <h3>Common mistake · Частая ошибка</h3>
    <ul>
      {#each mistakes as mistake}
        <li><s lang="et">{mistake.wrong}</s> → <strong lang="et">{mistake.right}</strong></li>
      {/each}
    </ul>
  </div>

  <p class="rule">
    Ask yourself: <strong>purpose, obligation or start</strong> (MA) — or <strong>wish, skill, possibility, feeling</strong> (DA)?
    · Спроси себя: это цель, обязанность или начало (MA) или желание, умение, возможность, чувство (DA)?
  </p>

  <p class="note">
    The DA form is not always -da · DA-форма не всегда строится с -da: minema → minna, sööma → süüa, tegema → teha.
  </p>

  <p class="note">
    Obligation with pean takes MA, but «on vaja» and «tuleb» take DA · обязанность с pean — MA, но с «on vaja» и «tuleb» — DA:
    <span lang="et">Mul on vaja minna. Mul tuleb minna.</span>
  </p>
</div>

<style>
  .infographic {
    margin-top: 30px;
    text-align: left;
  }

  svg {
    display: block;
    width: 100%;
    max-width: 760px;
    height: auto;
    margin: 16px 0;
  }

  .cards {
    display: grid;
    grid-template-columns: 1fr;
    gap: 16px;
  }

  @media (min-width: 640px) {
    .cards {
      grid-template-columns: 1fr 1fr;
    }
  }

  @media (max-width: 639px) {
    svg {
      display: none;
    }
  }

  .card {
    padding: 16px;
    border-radius: 10px;
    background: rgba(128, 128, 128, 0.12);
    border-top: 6px solid;
  }

  .card.ma {
    border-color: #2ecc71;
  }

  .card.da {
    border-color: #00bcd4;
  }

  .card h3 {
    margin: 0 0 0.5em;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0.4em 0 0.8em;
  }

  .chip {
    padding: 2px 10px;
    border-radius: 999px;
    background: rgba(128, 128, 128, 0.25);
  }

  .card ul {
    padding-left: 1.2em;
    margin: 0.4em 0 0;
  }

  .card li {
    margin-bottom: 0.4em;
  }

  .mistakes {
    margin-top: 20px;
  }

  .rule {
    margin-top: 20px;
    padding: 14px 16px;
    border-radius: 10px;
    background: rgba(255, 221, 51, 0.2);
  }

  .note {
    margin-top: 16px;
    opacity: 0.8;
    font-size: 0.95em;
  }
</style>
