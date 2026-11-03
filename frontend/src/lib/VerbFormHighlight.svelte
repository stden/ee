<script lang="ts">
  import type { VerbColor } from './sources';
  import './formColors.css';

  let { word, color }: { word: string; color: VerbColor | null } = $props();
</script>

<span lang="et" class={color ? `form-${color}` : undefined}>{word}</span>
