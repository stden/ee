<script lang="ts">
  import { sonaveebUrl } from './sources';

  export let word: string;
</script>

<a href={sonaveebUrl(word)} target="_blank" rel="noopener" lang="et" title="Sõnaveeb: {word}">{word}</a>

<style>
  a {
    color: inherit;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }

  a:hover {
    text-decoration-style: solid;
  }
</style>
