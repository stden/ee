<script lang="ts">
  import atlas from '../assets/wordcards-atlas.png';

  let { index, label, lang = 'ru' }: { index: number; label: string; lang?: string } = $props();
</script>

<span
  class="illustration"
  role="img"
  aria-label={label}
  {lang}
  style:background-image={`url(${atlas})`}
  style:background-position={`${(index % 4) * 100 / 3}% ${Math.floor(index / 4) * 100 / 3}%`}
></span>

<style>
  .illustration {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    background-color: #fffaf2;
    background-size: 400% 400%;
    background-repeat: no-repeat;
  }
</style>
