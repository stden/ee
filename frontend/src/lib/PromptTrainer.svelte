<script lang="ts">
  import { onMount } from 'svelte';
  import { dialogueLines } from './readingDialogue';
  import { type Verb, type Vocabulary, fetchJson } from './sources';
  import {
    buildPrompt,
    exercisesFor,
    MAX_COUNT,
    type ExerciseKind,
    type PromptData,
    type SourceKind,
  } from './chatgptPrompt';

  const topics = [
    ['Vaba vestlus · Свободный разговор', 'Talk with me about everyday life, hobbies and plans.'],
    ['Kohvik · Кафе', 'Role-play a waiter in an Estonian café. Let me order, ask questions and pay.'],
    ['Pood · Магазин', 'Role-play a shop assistant in Estonia. Practise prices, quantities and asking for help.'],
    ['Tutvumine · Знакомство', 'Role-play a friendly person meeting me for the first time.'],
    ['Töö · Работа', 'Role-play a colleague. Practise discussing tasks, meetings and plans.'],
    ['Arsti juures · У врача', 'Role-play a receptionist or doctor. Practise making an appointment and describing symptoms, without giving medical advice.'],
    ['Eksam · Экзамен', 'Simulate an Estonian speaking practice exam appropriate to my level, without claiming to be an official exam.'],
    ['Minu teema · Своя тема', '']
  ] as const;
  let level = $state('A2');
  let topic = $state(0);
  let customTopic = $state('');
  let feedback = $state('after');
  let minutes = $state('10');
  let conversation = $state('');
  let conversationMessage = $state('');
  let conversationArea: HTMLTextAreaElement;

  function generateConversation() {
    const scenario = topic === topics.length - 1 ? customTopic.trim() : topics[topic][1];
    conversation = [
      'Act as my Estonian conversation partner and teacher. My CEFR level is ' + level + '.',
      'Scenario: ' + scenario,
      'Aim for approximately ' + minutes + ' minutes of practice. Use natural Estonian appropriate to my level. In voice mode, speak clearly and at a manageable pace.',
      'Ask one short question at a time and wait for my answer. Do not answer for me or interrupt me while I am speaking.',
      feedback === 'after' ? 'After each answer, briefly correct important mistakes: show the natural Estonian version and explain the main mistake in Russian. Then continue the conversation.' : 'Keep the conversation flowing. Save corrections and Russian explanations until I ask for a summary or the session ends.',
      'If I get stuck, offer a short hint or two possible Estonian replies. If I ask what something means, explain briefly in Russian, then return to Estonian.',
      'At the end, give me five useful Estonian phrases with Russian translations and a short review of my mistakes.',
      'Start now with a greeting and one question in Estonian.'
    ].join('\n\n');
    conversationMessage = '';
  }

  async function copyConversation() {
    try {
      await navigator.clipboard.writeText(conversation);
      conversationMessage = 'Промпт скопирован. Вставьте его в новый чат и включите голосовой режим.';
    } catch {
      conversationArea?.focus();
      conversationArea?.select();
      conversationMessage = 'Автоматическое копирование недоступно. Скопируйте выделенный текст вручную.';
    }
  }

  const SOURCE_LABELS: Record<SourceKind, string> = {
    verbs: 'Глаголы MA / DA / N',
    words: 'Словарь B1',
    dialogue: 'Диалог с листа',
  };
  const EXERCISE_LABELS: Record<ExerciseKind, string> = {
    gap: 'Пропуск слова',
    translate: 'Перевод на эстонский',
    'ma-da': 'MA или DA',
    dialogue: 'Ответ в диалоге',
  };

  let data = $state<PromptData>({
    verbs: [],
    words: [],
    dialogue: dialogueLines.map((line) => line.et),
  });
  let loadError = $state('');
  let source = $state<SourceKind>('verbs');
  let exercise = $state<ExerciseKind>('gap');
  let count = $state(5);
  let prompt = $state('');
  let message = $state('');
  let generateError = $state('');
  let available = $derived(exercisesFor(source));

  onMount(async () => {
    generateConversation();
    try {
      // Caddy will proxy /api/verbs and /api/vocabulary to the Rust backend
      const [verbs, vocabulary] = await Promise.all([
        fetchJson<Verb[]>('/api/verbs'),
        fetchJson<Vocabulary>('/api/vocabulary'),
      ]);
      data = {
        ...data,
        verbs: verbs.map((verb) => ({ ma: verb.ma, da: verb.da, n: verb.n, en: verb.en, ru: verb.ru, tr: verb.tr })),
        words: vocabulary.themes.flatMap((theme) => theme.words),
      };
    } catch (error: any) {
      loadError = `Не удалось загрузить материал: ${error.message}. Диалог доступен и без сервера.`;
      console.error(loadError);
    }
  });

  // Тип упражнения меняется вместе с материалом, если выбранный тип к нему не подходит.
  function chooseSource(next: SourceKind) {
    source = next;
    if (!exercisesFor(next).includes(exercise)) {
      exercise = exercisesFor(next)[0];
    }
  }

  function generate() {
    message = '';
    generateError = '';
    try {
      prompt = buildPrompt({ source, exercise, count }, data);
    } catch (error: any) {
      prompt = '';
      generateError = error.message;
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(prompt);
      message = 'Промпт скопирован. Вставьте его в чат ChatGPT.';
    } catch {
      message = 'Не удалось скопировать автоматически: выделите текст в поле и скопируйте вручную.';
    }
  }
</script>

<section class="prompts" lang="ru">
  <h2>Промпты для ChatGPT · Prompts for ChatGPT</h2>
  <p class="intro">
    Выберите материал и тип упражнения, получите текст и вставьте его в ChatGPT. Сам сайт в чат не пишет.
  </p>

  <div class="conversation">
    <h3 lang="et">Rääkimine · Разговорная практика</h3>
    <p>Настройте сценарий, отредактируйте текст, скопируйте его в ChatGPT и включите голосовой режим.</p>
    <div class="form">
      <label>Уровень
        <select onchange={(event) => (level = event.currentTarget.value)}><option selected={level === 'A1'}>A1</option><option selected={level === 'A2'}>A2</option><option selected={level === 'B1'}>B1</option><option selected={level === 'B2'}>B2</option></select>
      </label>
      <label>Сценарий
        <select onchange={(event) => (topic = Number(event.currentTarget.value))}>
          {#each topics as item, index (index)}<option value={index} selected={topic === index}>{item[0]}</option>{/each}
        </select>
      </label>
      {#if topic === topics.length - 1}
        <label class="result">Своя тема
          <textarea rows="2" bind:value={customTopic} placeholder="Например, разговор с коллегой"></textarea>
        </label>
      {/if}
      <label>Длительность
        <select onchange={(event) => (minutes = event.currentTarget.value)}><option value="5" selected={minutes === '5'}>5 минут</option><option value="10" selected={minutes === '10'}>10 минут</option><option value="20" selected={minutes === '20'}>20 минут</option></select>
      </label>
      <label>Исправление ошибок
        <select onchange={(event) => (feedback = event.currentTarget.value)}><option value="after" selected={feedback === 'after'}>После каждого ответа</option><option value="end" selected={feedback === 'end'}>В конце разговора</option></select>
      </label>
      <button type="button" disabled={topic === topics.length - 1 && !customTopic.trim()} onclick={generateConversation}>Создать / обновить промпт</button>
    </div>
    <label class="result">Редактируемый промпт
      <textarea rows="14" bind:this={conversationArea} bind:value={conversation} oninput={() => (conversationMessage = '')}></textarea>
    </label>
    <div class="actions conversation-actions">
      <button type="button" disabled={!conversation.trim()} onclick={copyConversation}>Копировать промпт</button>
      <a href="https://chatgpt.com/" target="_blank" rel="noopener noreferrer">Открыть ChatGPT ↗</a>
    </div>
    <p role="status" class="note">{conversationMessage}</p>
  </div>
  <h3>Грамматические упражнения</h3>
  {#if loadError}
    <p class="warn">{loadError}</p>
  {/if}

  <div class="form">
    <label>
      Материал
      <select onchange={(event) => chooseSource(event.currentTarget.value as SourceKind)}>
        {#each Object.keys(SOURCE_LABELS) as key (key)}
          <option value={key} selected={source === key}>{SOURCE_LABELS[key as SourceKind]}</option>
        {/each}
      </select>
    </label>

    <label>
      Упражнение
      <select onchange={(event) => (exercise = event.currentTarget.value as ExerciseKind)}>
        {#each available as kind (kind)}
          <option value={kind} selected={exercise === kind}>{EXERCISE_LABELS[kind]}</option>
        {/each}
      </select>
    </label>

    <label>
      Сколько строк материала взять (1–{MAX_COUNT})
      <input type="number" min="1" max={MAX_COUNT} bind:value={count} />
    </label>

    <button type="button" onclick={generate}>Сгенерировать промпт</button>
  </div>

  {#if generateError}
    <p class="warn">{generateError}</p>
  {/if}

  {#if prompt}
    <label class="result">
      Текст промпта
      <textarea rows="14" bind:value={prompt} oninput={() => (message = '')}></textarea>
    </label>
    <div class="actions">
      <button type="button" disabled={!prompt.trim()} onclick={copy}>Копировать</button>
    </div>
    {#if message}
      <p class="note" role="status">{message}</p>
    {/if}
  {/if}
</section>

<style>
  .prompts {
    margin-top: 30px;
    text-align: left;
  }

  .conversation { margin: 1rem 0 2rem; padding: 1rem; border: 1px solid #777; border-radius: 12px; }
  .conversation-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; }
  .conversation-actions a { display: inline-flex; align-items: center; min-height: 44px; }
  button, select, input { min-height: 44px; box-sizing: border-box; }
  textarea { resize: vertical; font-size: 16px; }
  button:disabled { opacity: 0.55; cursor: default; }
  .intro {
    opacity: 0.85;
  }

  .form {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    align-items: flex-end;
    margin: 1em 0;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 0.95em;
  }

  select,
  input,
  textarea {
    font: inherit;
    padding: 6px 10px;
    border: 1px solid #777;
    border-radius: 6px;
    background: transparent;
    color: inherit;
  }

  input {
    width: 6em;
  }

  textarea {
    width: 100%;
    max-width: 48em;
    box-sizing: border-box;
    font-size: 0.95em;
    line-height: 1.4;
  }

  .result {
    width: 100%;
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

  button:focus-visible,
  select:focus-visible,
  input:focus-visible,
  textarea:focus-visible {
    outline: 2px solid currentColor;
    outline-offset: 2px;
  }

  .actions {
    margin: 0.6em 0;
  }

  .warn {
    color: #b26a00;
  }

  .note {
    font-weight: 600;
  }

  @media (max-width: 640px) {
    .prompts {
      margin-top: 16px;
    }

    .intro {
      font-size: 16px;
      line-height: 1.5;
    }

    .form {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
    }

    label {
      min-width: 0;
      font-size: 16px;
    }

    select, input, textarea, button {
      width: 100%;
      min-width: 0;
      max-width: 100%;
      box-sizing: border-box;
      font-size: 16px;
    }

    textarea {
      resize: vertical;
    }
  }
</style>
