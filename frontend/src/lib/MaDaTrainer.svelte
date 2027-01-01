<script lang="ts">
  import QuizTrainer from './QuizTrainer.svelte';
  import { meeldibItems } from './meeldibItems';
  import { single, type QuizItem } from './quiz';

  // DA после tahan / oskan / meeldib, MA после pean / hakkan / lähen.
  const sentences = [
    { prompt: 'Ma tahan ___ (work)', answer: 'töötada' },
    { prompt: 'Ma oskan ___ (write)', answer: 'kirjutada' },
    { prompt: 'Ma pean ___ (work)', answer: 'töötama' },
    { prompt: 'Ma hakkan ___ (write)', answer: 'kirjutama' },
    { prompt: 'Ma lähen ___ (play)', answer: 'mängima' },
  ];

  const items: QuizItem[] = [
    ...sentences.map(({ prompt, answer }) => single(prompt, answer)),
    // У глаголов с двумя допустимыми ответами здесь принимается только первый.
    ...meeldibItems.map((item) => single(`Mulle meeldib ___ ${item.rest}. (${item.en})`, item.answers[0])),
  ];
</script>

<QuizTrainer title="Treening: MA või DA infinitiiv · MA или DA инфинитив" {items} />
