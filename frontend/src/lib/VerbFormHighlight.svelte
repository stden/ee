<script lang="ts">
  import { verbColors } from './verbColors';

  let { word }: { word: string } = $props();
  let resolvedColor = $derived(verbColors[word]);
</script>

<span
  lang="et"
  class:green={resolvedColor === 'green'}
  class:yellow={resolvedColor === 'yellow'}
  class:cyan={resolvedColor === 'cyan'}
>{word}</span>

<style>
  span { padding: 1px 2px; box-decoration-break: clone; -webkit-box-decoration-break: clone; }
  .green, .yellow, .cyan { color: #000; }
  .green { background-color: #00ff00; }
  .yellow { background-color: #ffff00; }
  .cyan { background-color: #00ffff; }
</style>
