<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import { type Word, fetchJson, wordItems } from './sources';

  let exercises: Word[] = [];
  let errorMessage = '';

  $: items = wordItems(exercises);

  onMount(async () => {
    try {
      // Caddy will proxy /api/exercises to the Rust backend
      exercises = await fetchJson<Word[]>('/api/exercises');
    } catch (error: any) {
      errorMessage = `Failed to fetch exercises: ${error.message}`;
      console.error(errorMessage);
    }
  });
</script>

{#if errorMessage}
  <p style="color: red;">{errorMessage}</p>
{:else if exercises.length === 0}
  <p>Laen sõnu...</p>
{:else}
  <QuizTrainer title="Kirjutamine: kõik sõnad" {items} />
{/if}
