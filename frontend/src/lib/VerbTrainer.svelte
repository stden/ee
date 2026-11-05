<script lang="ts">
  import QuizTrainer from './QuizTrainer.svelte';
  import { allTenses, verbQuizItems, type Tense } from './verbForms';

  export let tenses: Tense[] = allTenses;
  export let title = 'Treening';

  $: items = verbQuizItems(tenses);
</script>

<QuizTrainer {title} {items} />
