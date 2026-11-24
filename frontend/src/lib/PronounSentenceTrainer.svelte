<script lang="ts">
  // Предложения с двух карточек урока; короткие формы также принимаются.
  const tasks = [
  [
    "sina",
    "Miks ta kardab ___?",
    "sind",
    "Why is he afraid of you?",
    "Почему он боится тебя?",
    "keda?"
  ],
  [
    "sina",
    "___ on alati lõbus.",
    "sinuga|suga",
    "It is always fun with you.",
    "С тобой всегда весело.",
    "kellega?"
  ],
  [
    "sina",
    "Kas lapsed küsivad ___ raha?",
    "sinult|sult",
    "Do children ask you for money?",
    "Дети просят у тебя деньги?",
    "kellelt?"
  ],
  [
    "sina",
    "Mis kell ___ tuled?",
    "sa|sina",
    "What time are you coming?",
    "Во сколько ты придёшь?",
    "kes?"
  ],
  [
    "sina",
    "___ on hea palk.",
    "sul|sinul",
    "You have a good salary.",
    "У тебя хорошая зарплата.",
    "kellel?"
  ],
  [
    "sina",
    "Ma mõtlen ___ iga päev.",
    "sinust",
    "I think about you every day.",
    "Я думаю о тебе каждый день.",
    "kellest?"
  ],
  [
    "sina",
    "Nad saadavad ___ info e-postiga.",
    "sulle|sinule",
    "They send you information by email.",
    "Они отправляют тебе информацию по электронной почте.",
    "kellele?"
  ],
  [
    "sina",
    "Kas need on ___ asjad?",
    "sinu|su",
    "Are these your things?",
    "Это твои вещи?",
    "kelle?"
  ],
  [
    "sina",
    "Me ei lähe sinna ilma ___.",
    "sinuta",
    "We will not go there without you.",
    "Мы не пойдём туда без тебя.",
    "kelleta?"
  ],
  [
    "sina",
    "Ta ootab ___ kodus.",
    "sind",
    "He is waiting for you at home.",
    "Он ждёт тебя дома.",
    "keda?"
  ],
  [
    "see",
    "Mis sa ___ teed?",
    "sellega",
    "What are you doing with this?",
    "Что ты с этим делаешь?",
    "millega?"
  ],
  [
    "see",
    "Ära räägi mulle ___!",
    "sellest",
    "Don't tell me about this!",
    "Не рассказывай мне об этом!",
    "millest?"
  ],
  [
    "see",
    "Ma ei usu ___.",
    "seda",
    "I don't believe that.",
    "Я в это не верю.",
    "mida?"
  ],
  [
    "see",
    "Kas te elate ___ majas?",
    "selles",
    "Do you live in this house?",
    "Вы живёте в этом доме?",
    "milles?"
  ],
  [
    "see",
    "Ilma ___ on elu raske.",
    "selleta",
    "Life is difficult without this.",
    "Без этого жизнь трудна.",
    "milleta?"
  ],
  [
    "see",
    "Anna ___ mehele raha.",
    "sellele",
    "Give this man money.",
    "Дай этому мужчине деньги.",
    "kellele?"
  ],
  [
    "see",
    "___ aastal on soe suvi.",
    "sellel|sel",
    "This year the summer is warm.",
    "В этом году тёплое лето.",
    "millal?"
  ],
  [
    "see",
    "Küsi ___ naiselt.",
    "sellelt",
    "Ask this woman.",
    "Спроси у этой женщины.",
    "kellelt?"
  ],
  [
    "see",
    "Mis ___ on?",
    "see",
    "What is this?",
    "Что это?",
    "mis?"
  ],
  [
    "see",
    "Mis ___ firma aadress on?",
    "selle",
    "What is this company's address?",
    "Какой адрес у этой фирмы?",
    "mille?"
  ],
  [
    "see",
    "Keegi ei tea ___.",
    "seda",
    "Nobody knows this.",
    "Никто этого не знает.",
    "mida?"
  ]
].map(([group, sentence, forms, en, ru, hint], id) => ({group, sentence, forms: forms.split('|'), en, ru, hint, id}));
  const choices = {sina: ['sa','sinu','sind','sinust','sulle','sul','sinult','sinuga','sinuta'], see: ['see','selle','seda','selles','sellest','sellele','sellel','sellelt','selleta','sellega']};
  let group = $state('all');
  let mode = $state('easy');
  let queue = $state(tasks);
  let pos = $state(0);
  let answer = $state('');
  let results = $state<boolean[]>([]);
  let hintVisible = $state(false);
  const current = $derived(queue[pos]);
  const checked = $derived(pos < results.length);
  const score = $derived(results.filter(Boolean).length);
  const missed = $derived(queue.filter((_, i) => results[i] === false));
  function restart(items = tasks.filter(t => group === 'all' || t.group === group)) {
    queue = [...items];
    pos = 0; answer = ''; results = []; hintVisible = false;
  }
  function check(event: SubmitEvent) {
    event.preventDefault();
    if (!current || checked || !answer.trim()) return;
    results.push(current.forms.includes(answer.trim().normalize('NFC').toLocaleLowerCase('et')));
  }
  function next() { if (!checked) return; pos++; answer = ''; hintVisible = false; }
</script>

<section aria-labelledby="sentence-pronouns">
  <h2 id="sentence-pronouns">Asesõnad lausetes · SINA / SEE</h2>
  <p>A1–A2 · Vali või kirjuta õige vorm.</p>
  <div class="settings">
    <label>Asesõna <select bind:value={group} onchange={() => restart()}><option value="all">Kõik (21)</option><option value="sina">SINA (10)</option><option value="see">SEE (11)</option></select></label>
    <label>Režiim <select bind:value={mode}><option value="easy">Tõlkega</option><option value="hard">Tõlketa</option><option value="write">Kirjutamine</option></select></label>
  </div>
  <p>Õigeid: {score} / {queue.length}</p>
  <progress value={results.length} max={queue.length} aria-label="Edenemine"></progress>
  {#if current}
    <form onsubmit={check}>
      <p>{pos + 1} / {queue.length} · {current.group.toUpperCase()}</p>
      <h3 lang="et">{current.sentence.replace('___', checked ? current.forms[0] : '_____')}</h3>
      {#if mode === 'easy' || hintVisible || checked}
        <p lang="en">{current.en}</p><p lang="ru">{current.ru}</p>
      {/if}
      {#if hintVisible || checked}<p lang="et">{current.hint}</p>{/if}
      {#if mode === 'write'}
        <label>Vastus <input bind:value={answer} disabled={checked} autocomplete="off" autocapitalize="none" spellcheck={false}/></label>
      {:else}
        <div class="choices">
          {#each choices[current.group as keyof typeof choices] as form}
            <button type="button" disabled={checked} aria-pressed={answer === form} onclick={() => answer = form}>{form}</button>
          {/each}
        </div>
      {/if}
      <div role="status">
        {#if checked}
          <p class:correct={results[pos]} class:incorrect={!results[pos]}>{results[pos] ? 'Õige! · Верно!' : 'Vale! · Неверно'}</p>
          <p>Õige vastus: {current.forms.join(' / ')}</p>
          {#if current.id === 20}<p lang="ru">Sellest возможно в значении «об этом»; здесь тренируем seda — «это».</p>{/if}
        {/if}
      </div>
      {#if checked}<button class="primary" type="button" onclick={next}>Edasi</button>
      {:else}<button class="primary" type="submit" disabled={!answer.trim()}>Kontrolli</button><button type="button" onclick={() => hintVisible = !hintVisible}>Vihje</button>{/if}
    </form>
  {:else}
    <h3>Tulemus: {score} / {queue.length}</h3>
    {#if missed.length}
      <ul>{#each missed as task (task.id)}<li>{task.sentence.replace('___', task.forms[0])}</li>{/each}</ul>
      <button type="button" onclick={() => restart(missed)}>Korda vigu ({missed.length})</button>
    {/if}
  {/if}
  <button type="button" onclick={() => restart()}>Alusta uuesti</button>
  <details><summary>Meelespea · Формы</summary>
    <p>SINA: {choices.sina.join(' · ')}</p><p>SEE: {choices.see.join(' · ')}</p>
  </details>
</section>

<style>
  section { max-width: 40rem; margin: 1rem auto; text-align: left; color: #252321; background: #fffaf4; padding: 1rem; border: 1px solid #ded4c9; border-radius: 12px; }
  .settings { display: flex; flex-wrap: wrap; gap: .6rem; }
  label { display: grid; gap: .25rem; }
  progress { width: 100%; accent-color: #a63615; }
  .choices { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: .4rem; }
  button, input, select { min-height: 44px; font: inherit; font-size: 1rem; padding: .4rem; border: 1px solid #b9aaa0; border-radius: 8px; color: #252321; background: white; box-sizing: border-box; }
  button { margin: .25rem 0; cursor: pointer; }
  button[aria-pressed='true'], .primary { background: #a63615; color: white; }
  button:disabled { opacity: .75; cursor: default; }
  button:focus-visible, input:focus-visible, select:focus-visible { outline: 3px solid #a63615; outline-offset: 2px; }
  .correct { color: #20643d; } .incorrect { color: #9e2b20; }
  summary { cursor: pointer; min-height: 44px; padding-top: .5rem; }
  @media (prefers-color-scheme: dark) {
    section { background: #242322; color: #f5efe7; border-color: #5e554e; }
    button, input, select { background: #383431; color: #f5efe7; border-color: #83746b; }
    .correct { color: #8de0a8; } .incorrect { color: #ffaaa0; }
  }
</style>
