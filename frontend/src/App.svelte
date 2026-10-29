<script lang="ts">
  import { onMount } from 'svelte';
  import VerbTable from './lib/VerbTable.svelte';
  import MeeldibExercises from './lib/MeeldibExercises.svelte';

  let hash = window.location.hash;

  type Exercise = {
    id: number;
    word: string;
    translation: string;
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
    <a href="#harjutused">Harjutused</a> | <a href="#verbid">Verbid</a> | <a href="#meeldib">Meeldib</a>
  </nav>

  {#if hash === '#verbid'}
    <VerbTable />
  {:else if hash === '#meeldib'}
    <MeeldibExercises />
  {:else if errorMessage}
    <p style="color: red;">{errorMessage}</p>
  {:else if exercises.length === 0}
    <p>Laen harjutusi...</p>
  {:else}
    <div class="exercise-list">
      {#each exercises as exercise (exercise.id)}
        <div class="exercise-item">
          <h2>{exercise.word}</h2>
          <p>Tõlge: {exercise.translation}</p>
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

  @media (min-width: 640px) {
    main {
      max-width: none;
    }
  }
</style>
