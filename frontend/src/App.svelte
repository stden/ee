<script lang="ts">
  import { onMount } from 'svelte';
  import VerbTable from './lib/VerbTable.svelte';
  import MeeldibExercises from './lib/MeeldibExercises.svelte';
  import MeeldibForm from './lib/MeeldibForm.svelte';
  import MeeldibSentenceTrainer from './lib/MeeldibSentenceTrainer.svelte';
  import WordCards from './lib/WordCards.svelte';
  import VerbForms from './lib/VerbForms.svelte';
  import VerbTrainer from './lib/VerbTrainer.svelte';
  import { pastTenses } from './lib/verbForms';
  import GradationTable from './lib/GradationTable.svelte';
  import MaDaInfographic from './lib/MaDaInfographic.svelte';
  import MaDaTrainer from './lib/MaDaTrainer.svelte';
  import ReadingTrainer from './lib/ReadingTrainer.svelte';
  import PromptTrainer from './lib/PromptTrainer.svelte';
  import VerbFormRecall from './lib/VerbFormRecall.svelte';
  import MaDaPictureTrainer from './lib/MaDaPictureTrainer.svelte';
  import WordTrainer from './lib/WordTrainer.svelte';
  import ColorTrainer from './lib/ColorTrainer.svelte';
  import NumberTrainer from './lib/NumberTrainer.svelte';
  import PastSentences from './lib/PastSentences.svelte';
  import LihtminevikTrainer from './lib/LihtminevikTrainer.svelte';
  import HomeworkPage from './lib/HomeworkPage.svelte';
  import KaandedTrainer from './lib/KaandedTrainer.svelte';
  import ProgressTable from './lib/ProgressTable.svelte';
  import AllWordsTrainer from './lib/AllWordsTrainer.svelte';
  import B1Vocabulary from './lib/B1Vocabulary.svelte';
  import SonaveebLink from './lib/SonaveebLink.svelte';
  import Accuracy from './lib/Accuracy.svelte';
  import VocabularyPicture from './lib/VocabularyPicture.svelte';
  import SectionNavigation from './lib/SectionNavigation.svelte';
  import DictionaryTranslations from './lib/DictionaryTranslations.svelte';
  import { translationText } from './lib/dictionaryTranslations.js';

  let hash = window.location.hash;

  type Exercise = {
    id: number;
    word: string;
    translation: string;
    ru: string;
    tr?: string;
    difficulty: string;
  };

  let exercises: Exercise[] = [];
  let errorMessage: string = '';

  const knownOtherHashes = new Set([
    '#kaardid', '#verbid', '#meeldib', '#ajavormid', '#minevik',
    '#lihtminevik', '#kodutoo', '#kaanded', '#le-l-lt', '#astmevaheldus',
    '#ma-da', '#kirjutamine', '#varvid', '#arvud', '#edusammud',
    '#koik', '#fraasid', '#b1', '#sonastik', '#lugemine', '#promptid',
  ]);

  function needsExercises(currentHash: string): boolean {
    return !knownOtherHashes.has(currentHash);
  }

  async function loadExercises() {
    if (exercises.length > 0) return;
    errorMessage = '';
    try {
      // Caddy will proxy /api/exercises to the Rust backend
      const response = await fetch('/api/exercises');
      if (!response.ok) {
        throw new Error(`HTTP error! status: ${response.status}`);
      }
      exercises = await response.json();
    } catch (error: any) {
      errorMessage = `Failed to fetch exercises: ${error.message}`;
      console.error(errorMessage);
    }
  }

  onMount(() => {
    if (needsExercises(hash)) {
      loadExercises();
    }
  });
</script>

<svelte:window onhashchange={() => {
  hash = window.location.hash;
  window.scrollTo(0, 0);
  if (needsExercises(hash)) {
    loadExercises();
  }
}} />

<main>
  <h1>Eesti keele treener</h1>

  <SectionNavigation {hash} />

  {#if hash === '#kaardid'}
    <WordCards />
  {:else if hash === '#verbid'}
    <VerbTable />
  {:else if hash === '#meeldib'}
    <MeeldibExercises />
    <MeeldibForm />
    <MeeldibSentenceTrainer />
  {:else if hash === '#ajavormid'}
    <VerbForms />
    <VerbTrainer />
  {:else if hash === '#minevik'}
    <VerbTrainer tenses={pastTenses} title="Treening: past tense · прошедшее время" />
    <PastSentences />
  {:else if hash === '#lihtminevik'}
    <LihtminevikTrainer />
  {:else if hash === '#kodutoo'}
    <HomeworkPage />
  {:else if hash === '#kaanded'}
    <KaandedTrainer />
  {:else if hash === '#le-l-lt'}
    {#await import('./lib/ExternalCaseTrainer.svelte')}
      <p role="status">Laen harjutust…</p>
    {:then { default: ExternalCaseTrainer }}
      <ExternalCaseTrainer />
    {:catch}
      <p role="alert">Harjutust ei õnnestunud avada.</p>
    {/await}
  {:else if hash === '#astmevaheldus'}
    <GradationTable />
  {:else if hash === '#ma-da'}
    <MaDaInfographic />
    <MaDaPictureTrainer />
    <VerbFormRecall />
    <MaDaTrainer />
  {:else if hash === '#kirjutamine'}
    <WordTrainer />
  {:else if hash === '#varvid'}
    <ColorTrainer />
  {:else if hash === '#arvud'}
    <NumberTrainer />
  {:else if hash === '#edusammud'}
    <ProgressTable />
  {:else if hash === '#koik'}
    <AllWordsTrainer />
  {:else if hash === '#fraasid'}
    <AllWordsTrainer kind="phrases" />
  {:else if hash === '#b1'}
    <B1Vocabulary />
  {:else if hash === '#sonastik'}
    {#await import('./lib/DictionaryReader.svelte')}
      <p role="status">Laen sõnastikku…</p>
    {:then { default: DictionaryReader }}
      <DictionaryReader />
    {:catch}
      <p role="alert">Sõnastikku ei õnnestunud avada.</p>
      <a href="/api/dictionary.pdf?download=1" download="eesti-sonastik.pdf">Laadi PDF alla</a>
    {/await}
  {:else if hash === '#lugemine'}
    <ReadingTrainer />
  {:else if hash === '#promptid'}
    <PromptTrainer />
  {:else if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if exercises.length === 0}
    <p>Laen harjutusi...</p>
  {:else}
    <div class="exercise-list">
      {#each exercises as exercise (exercise.id)}
        <div class="exercise-item">
          <VocabularyPicture word={exercise.word} hint={translationText(exercise.translation, exercise.ru, exercise.tr)} size={56} />
          <div class="exercise-content">
            <h2><SonaveebLink word={exercise.word} /> <Accuracy word={exercise.word} /></h2>
            <p>Tõlge: <DictionaryTranslations en={exercise.translation} ru={exercise.ru} tr={exercise.tr} /></p>
            <p>Tase: {exercise.difficulty}</p>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</main>

<style>
  main {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    text-align: center;
    padding: 1em;
    max-width: 600px;
    margin: 0 auto;
  }

  h1 {
    color: #ff3e00;
    text-transform: uppercase;
    font-size: 4em;
    font-weight: 100;
    line-height: 1.15;
  }

  .exercise-list {
    display: flex;
    flex-direction: column;
    gap: 20px;
    margin-top: 30px;
  }

  .exercise-item {
    display: flex;
    align-items: center;
    gap: 16px;
    text-align: left;
    background-color: #f0f0f0;
    padding: 15px;
    border-radius: 8px;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  }

  .exercise-content {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .exercise-item h2 {
    color: #333;
    margin-top: 0;
    margin-bottom: 5px;
  }

  .exercise-item p {
    color: #555;
    font-size: 0.9em;
  }

  @media (max-width: 640px), (pointer: coarse) {
    main {
      padding: 12px 12px max(24px, env(safe-area-inset-bottom));
    }

    h1 {
      margin: 4px 0 16px;
      font-size: 24px;
      font-weight: 500;
      letter-spacing: 0;
      text-transform: none;
    }

    .exercise-list {
      margin-top: 20px;
      gap: 12px;
    }

    .exercise-item {
      gap: 12px;
      padding: 12px;
    }
  }

  @media (min-width: 640px) {
    main {
      max-width: none;
    }
  }
</style>
