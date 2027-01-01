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
,

  [
    "worksheet",
    "Kas sa armastad ___?",
    "mind",
    "Do you love me?",
    "Ты любишь меня?",
    "mina · keda?"
  ],
  [
    "worksheet",
    "___ tütar õpib koolis.",
    "tema|ta",
    "His or her daughter studies at school.",
    "Его или её дочь учится в школе.",
    "tema · kelle?"
  ],
  [
    "worksheet",
    "Me elame ___ majas juba ammu.",
    "selles",
    "We have lived in this house for a long time.",
    "Мы давно живём в этом доме.",
    "see · milles?"
  ],
  [
    "worksheet",
    "___ sa vaatad?",
    "keda",
    "Who are you looking at?",
    "На кого ты смотришь?",
    "kes · keda?"
  ],
  [
    "worksheet",
    "Ta puhkab koos ___ Hispaanias.",
    "temaga|taga",
    "He is on holiday with him or her in Spain.",
    "Он отдыхает вместе с ним или с ней в Испании.",
    "tema · kellega?"
  ],
  [
    "worksheet",
    "Millal tuleb ___ arst?",
    "meie",
    "When is our doctor coming?",
    "Когда придёт наш врач?",
    "meie · kelle?"
  ],
  [
    "worksheet",
    "___ õde räägib mulle kogu aeg sellest poisist.",
    "minu|mu",
    "My sister keeps telling me about this boy.",
    "Моя сестра постоянно рассказывает мне об этом мальчике.",
    "mina · kelle?"
  ],
  [
    "worksheet",
    "Minu õde räägib mulle kogu aeg ___ poisist.",
    "sellest",
    "My sister keeps telling me about this boy.",
    "Моя сестра постоянно рассказывает мне об этом мальчике.",
    "see · millisest?"
  ],
  [
    "worksheet",
    "___ on ilus kodu.",
    "teil",
    "You have a beautiful home.",
    "У вас красивый дом.",
    "teie · kellel?"
  ],
  [
    "worksheet",
    "___ meeldivad meie lapsed.",
    "neile|nendele",
    "They like our children.",
    "Им нравятся наши дети.",
    "nemad · kellele?"
  ],
  [
    "worksheet",
    "Ära anna ___ midagi.",
    "talle|temale",
    "Do not give him or her anything.",
    "Не давай ему или ей ничего.",
    "tema · kellele?"
  ],
  [
    "worksheet",
    "Miks sa kardad ___?",
    "meid",
    "Why are you afraid of us?",
    "Почему ты боишься нас?",
    "meie · keda?"
  ],
  [
    "worksheet",
    "___ on ilusad sinised silmad.",
    "tal|temal",
    "He or she has beautiful blue eyes.",
    "У него или неё красивые голубые глаза.",
    "tema · kellel?"
  ],
  [
    "worksheet",
    "Millal me saame ___ midagi?",
    "teilt",
    "When will we get something from you?",
    "Когда мы получим что-нибудь от вас?",
    "teie · kellelt?"
  ],
  [
    "worksheet",
    "___ mehel on väga huvitav töö.",
    "minu|mu",
    "My husband has a very interesting job.",
    "У моего мужа очень интересная работа.",
    "mina · kelle?"
  ],
  [
    "worksheet",
    "Anna ___ midagi.",
    "neile|nendele",
    "Give them something.",
    "Дай им что-нибудь.",
    "nemad · kellele?"
  ],
  [
    "worksheet",
    "Kas keegi ei armasta ___?",
    "teda",
    "Does nobody love him or her?",
    "Неужели никто его или её не любит?",
    "tema · keda?"
  ],
  [
    "worksheet",
    "Kes ___ räägib inglise keelt?",
    "teist",
    "Which of you speaks English?",
    "Кто из вас говорит по-английски?",
    "teie · kellest?"
  ],
  [
    "worksheet",
    "Ma tunnen ___.",
    "sind",
    "I know you.",
    "Я тебя знаю.",
    "sina · keda?"
  ],
  [
    "worksheet",
    "___ naabrid on väga lõbusad.",
    "nende",
    "Their neighbours are very fun.",
    "Их соседи очень весёлые.",
    "nemad · kelle?"
  ],
  [
    "worksheet",
    "Keegi ei tea ___.",
    "seda|sellest",
    "Nobody knows this or about this.",
    "Никто этого не знает / не знает об этом.",
    "see · mida? / millest?"
  ],
  [
    "worksheet",
    "___ asjad on laual.",
    "meie",
    "Our things are on the table.",
    "Наши вещи на столе.",
    "meie · kelle?"
  ],
  [
    "worksheet",
    "Kõik armastavad ___.",
    "teid",
    "Everybody loves you.",
    "Все вас любят.",
    "teie · keda?"
  ],
  [
    "worksheet",
    "Räägime ___!",
    "meist",
    "Let's talk about us!",
    "Поговорим о нас!",
    "meie · kellest?"
  ],
  [
    "worksheet",
    "___ räägivad kõik.",
    "sellest",
    "Everybody talks about this.",
    "Все об этом говорят.",
    "see · millest?"
  ],
  [
    "worksheet",
    "Millal ___ sünnipäev on?",
    "tema|ta",
    "When is his or her birthday?",
    "Когда у него или неё день рождения?",
    "tema · kelle?"
  ],
  [
    "worksheet",
    "Ilma ___ ma ei jaluta metsas.",
    "teieta",
    "I do not walk in the forest without you.",
    "Без вас я не гуляю в лесу.",
    "teie · kelleta?"
  ],
  [
    "worksheet",
    "Me teame ___ palju.",
    "sinust",
    "We know a lot about you.",
    "Мы много знаем о тебе.",
    "sina · kellest?"
  ],
  [
    "worksheet",
    "___ sõber on minu sõber.",
    "sinu|su",
    "Your friend is my friend.",
    "Твой друг — мой друг.",
    "sina · kelle?"
  ],
  [
    "worksheet",
    "Sinu sõber on ___ sõber.",
    "minu|mu",
    "Your friend is my friend.",
    "Твой друг — мой друг.",
    "mina · kelle?"
  ],
  [
    "worksheet",
    "Keegi ei mõtle ___.",
    "nendest|neist",
    "Nobody thinks about them.",
    "Никто о них не думает.",
    "nemad · kellest?"
  ],
  [
    "worksheet",
    "Ma saan ___ raha.",
    "nendelt|neilt",
    "I get money from them.",
    "Я получаю от них деньги.",
    "nemad · kellelt?"
  ],
  [
    "worksheet",
    "Küsi ___.",
    "nendelt|neilt",
    "Ask them.",
    "Спроси у них.",
    "nemad · kellelt?"
  ],
  [
    "worksheet",
    "Räägi mulle ___.",
    "temast",
    "Tell me about him or her.",
    "Расскажи мне о нём или о ней.",
    "tema · kellest?"
  ],
  [
    "worksheet",
    "Jookse ___ natuke.",
    "meiega",
    "Run with us for a bit.",
    "Побегай немного с нами.",
    "meie · kellega?"
  ],
  [
    "worksheet",
    "Kirjuta ___ kiri.",
    "mulle|minule",
    "Write me a letter.",
    "Напиши мне письмо.",
    "mina · kellele?"
  ],
  [
    "worksheet",
    "Kas sa lähed ___ kohvikusse?",
    "nendega",
    "Are you going to the café with them?",
    "Ты идёшь с ними в кафе?",
    "nemad · kellega?"
  ],
  [
    "worksheet",
    "Osta ___ midagi.",
    "talle|temale",
    "Buy him or her something.",
    "Купи ему или ей что-нибудь.",
    "tema · kellele?"
  ],
  [
    "worksheet",
    "Kas ___ on lemmikloom?",
    "sul|sinul",
    "Do you have a pet?",
    "У тебя есть домашнее животное?",
    "sina · kellel?"
  ],
  [
    "worksheet",
    "See on ___ perekond.",
    "nende",
    "This is their family.",
    "Это их семья.",
    "nemad · kelle?"
  ],
  [
    "worksheet",
    "Joonista ___ midagi.",
    "meile",
    "Draw us something.",
    "Нарисуй нам что-нибудь.",
    "meie · kellele?"
  ],
  [
    "worksheet",
    "Kes jalutab ___ õhtul?",
    "nendega",
    "Who walks with them in the evening?",
    "Кто гуляет с ними вечером?",
    "nemad · kellega?"
  ],
  [
    "worksheet",
    "___ lilled on väga ilusad.",
    "need",
    "These flowers are very beautiful.",
    "Эти цветы очень красивые.",
    "need · mis?"
  ],
  [
    "worksheet",
    "Ilma ___ on elu kurb.",
    "selleta",
    "Life is sad without this.",
    "Без этого жизнь грустна.",
    "see · milleta?"
  ],
  [
    "worksheet",
    "___ meeldib minu sõbra maja.",
    "mulle|minule",
    "I like my friend's house.",
    "Мне нравится дом моего друга.",
    "mina · kellele?"
  ],
  [
    "worksheet",
    "Mulle meeldib ___ sõbra maja.",
    "minu|mu",
    "I like my friend's house.",
    "Мне нравится дом моего друга.",
    "mina · kelle?"
  ],
  [
    "worksheet",
    "Tule koos ___.",
    "temaga|taga",
    "Come with him or her.",
    "Приходи вместе с ним или с ней.",
    "tema · kellega?"
  ],
  [
    "worksheet",
    "___ sõbrad on meie sõbrad.",
    "teie",
    "Your friends are our friends.",
    "Ваши друзья — наши друзья.",
    "teie · kelle?"
  ],
  [
    "worksheet",
    "Teie sõbrad on ___ sõbrad.",
    "meie",
    "Your friends are our friends.",
    "Ваши друзья — наши друзья.",
    "meie · kelle?"
  ],
  [
    "worksheet",
    "Keegi ___ läheb sinna.",
    "meist",
    "One of us is going there.",
    "Кто-то из нас пойдёт туда.",
    "meie · kellest?"
  ],
  [
    "worksheet",
    "Kas ta on ___?",
    "teiega",
    "Is he or she with you?",
    "Он или она с вами?",
    "teie · kellega?"
  ],
  [
    "worksheet",
    "Kas ___ meeldivad lõbusad filmid?",
    "teile",
    "Do you like funny films?",
    "Вам нравятся весёлые фильмы?",
    "teie · kellele?"
  ],
  [
    "worksheet",
    "___ ei maitse kuivad veinid.",
    "neile|nendele",
    "They do not like dry wines.",
    "Им не нравятся сухие вина.",
    "nemad · kellele?"
  ]

].map(([group, sentence, forms, en, ru, hint], id) => ({group, sentence, forms: forms.split('|'), en, ru, hint, id}));
  const choices = {sina: ['sa','sinu','sind','sinust','sulle','sul','sinult','sinuga','sinuta'], see: ['see','selle','seda','selles','sellest','sellele','sellel','sellelt','selleta','sellega']};
  let group = $state('all');
  const worksheetChoices: Record<string,string[]> = {mina:['ma','minu','mind','minust','mulle','mul','minult','minuga','minuta'],sina:choices.sina,see:choices.see,tema:['ta','tema','teda','temast','talle','tal','temalt','temaga','temata'],meie:['me','meie','meid','meist','meile','meil','meilt','meiega','meieta'],teie:['te','teie','teid','teist','teile','teil','teilt','teiega','teieta'],nemad:['nad','nende','neid','neist','neile','neil','neilt','nendega','nendeta'],kes:['kes','kelle','keda','kellest','kellele','kellel','kellelt','kellega','kelleta'],need:['need','nende','neid','nendest','nendele','nendel','nendelt','nendega','nendeta']};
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
    if (checked || !answer.trim()) return;
    results.push(current.forms.includes(answer.trim().normalize('NFC').toLocaleLowerCase('et')));
  }
  function next() { pos++; answer = ''; hintVisible = false; }
</script>

<section aria-labelledby="sentence-pronouns">
  <h2 id="sentence-pronouns">Asesõnad lausetes · SINA / SEE / Tööleht</h2>
  <p>A1–A2 · Vali või kirjuta õige vorm.</p>
  <div class="settings">
    <label>Asesõna <select onchange={(event) => { group = event.currentTarget.value; restart(); }}><option value="all" selected={group === 'all'}>Kõik (74)</option><option value="sina" selected={group === 'sina'}>SINA (10)</option><option value="see" selected={group === 'see'}>SEE (11)</option><option value="worksheet" selected={group === 'worksheet'}>Tööleht (53)</option></select></label>
    <label>Režiim <select onchange={(event) => (mode = event.currentTarget.value)}><option value="easy" selected={mode === 'easy'}>Tõlkega</option><option value="hard" selected={mode === 'hard'}>Tõlketa</option><option value="write" selected={mode === 'write'}>Kirjutamine</option></select></label>
  </div>
  <p>Õigeid: {score} / {queue.length}</p>
  <progress value={results.length} max={queue.length} aria-label="Edenemine"></progress>
  {#if current}
    <form onsubmit={check}>
      <p>{pos + 1} / {queue.length} · {current.group === 'worksheet' ? current.hint.split(' · ')[0].toUpperCase() : current.group.toUpperCase()}</p>
      <h3 lang="et">{current.sentence.replace('___', checked ? current.forms[0] : '_____')}</h3>
      {#if mode === 'easy' || hintVisible || checked}
        <p lang="en">{current.en}</p><p lang="ru">{current.ru}</p>
      {/if}
      {#if hintVisible || checked}<p lang="et">{current.hint}</p>{/if}
      {#if mode === 'write'}
        <label>Vastus <input bind:value={answer} disabled={checked} autocomplete="off" autocapitalize="none" spellcheck={false}/></label>
      {:else}
        <div class="choices">
          {#each (current.group === 'worksheet' ? worksheetChoices[current.hint.split(' · ')[0]] : choices[current.group as keyof typeof choices]) as form}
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
