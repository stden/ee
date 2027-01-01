<script lang="ts">
  import { onMount } from 'svelte';
  import QuizTrainer from './QuizTrainer.svelte';
  import { maDaPictureItems } from './maDaPictureItems';
  import { type Verb, fetchJson } from './sources';

  let verbs: Verb[] = [];
  let loaded = false;
  let errorMessage = '';

  $: items = maDaPictureItems(verbs);

  onMount(async () => {
    try {
      // Caddy will proxy /api/verbs to the Rust backend
      verbs = await fetchJson<Verb[]>('/api/verbs');
      loaded = true;
    } catch (error: any) {
      errorMessage = `Failed to fetch verbs: ${error.message}`;
      console.error(errorMessage);
    }
  });
</script>

{#if errorMessage}
  <p style="color: red;">{errorMessage}</p>
{:else if !loaded}
  <p>Laen verbe...</p>
{:else}
  <QuizTrainer title="Treening: MA või DA pildiga · MA или DA с картинками" {items} />
{/if}
