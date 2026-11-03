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
  import VerbFormRecall from './lib/VerbFormRecall.svelte';
  import MaDaPictureTrainer from './lib/MaDaPictureTrainer.svelte';
  import WordTrainer from './lib/WordTrainer.svelte';
  import ColorTrainer from './lib/ColorTrainer.svelte';
  import NumberTrainer from './lib/NumberTrainer.svelte';
  import PastSentences from './lib/PastSentences.svelte';
  import ProgressTable from './lib/ProgressTable.svelte';
  import AllWordsTrainer from './lib/AllWordsTrainer.svelte';
  import B1Vocabulary from './lib/B1Vocabulary.svelte';
  import SonaveebLink from './lib/SonaveebLink.svelte';
  import Accuracy from './lib/Accuracy.svelte';

  let hash = window.location.hash;

  type Exercise = {
    id: number;
    word: string;
    translation: string;
    ru: string;
    difficulty: string;
  };

  let exercises: Exercise[] = [];
  let errorMessage: string = '';

  onMount(async () => {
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
  });
</script>

<svelte:window onhashchange={() => (hash = window.location.hash)} />

<main>
  <h1>Eesti keele treener</h1>

  <nav>
    <a href="#kaardid">Sõnakaardid</a> |
    <a href="#harjutused">Harjutused</a> | <a href="#verbid">Verbid</a> | <a href="#meeldib">Meeldib</a> | <a href="#ajavormid">Ajavormid</a> | <a href="#minevik">Minevik</a> | <a href="#astmevaheldus">Astmevaheldus</a> | <a href="#ma-da">MA / DA</a> | <a href="#kirjutamine">Kirjutamine</a> | <a href="#varvid">Värvid</a> | <a href="#arvud">Arvud</a> | <a href="#edusammud">Edusammud</a> | <a href="#koik">Kõik sõnad</a> | <a href="#fraasid">Fraasid</a> | <a href="#b1">B1</a> | <a href="#lugemine">Lugemine</a>
  </nav>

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
  {:else if hash === '#lugemine'}
    <ReadingTrainer />
  {:else if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if exercises.length === 0}
    <p>Laen harjutusi...</p>
  {:else}
    <div class="exercise-list">
      {#each exercises as exercise (exercise.id)}
        <div class="exercise-item">
          <h2><SonaveebLink word={exercise.word} /> <Accuracy word={exercise.word} /></h2>
          <p>Tõlge: {exercise.translation} · {exercise.ru}</p>
          <p>Tase: {exercise.difficulty}</p>
        </div>
      {/each}
    </div>
  {/if}
</main>

<style>
  main {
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
    background-color: #f0f0f0;
    padding: 15px;
    border-radius: 8px;
    box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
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

  @media (max-width: 639px) {
    h1 {
      font-size: 2.25rem;
    }
  }

  @media (min-width: 640px) {
    main {
      max-width: none;
    }
  }
</style>
