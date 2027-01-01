<script lang="ts">
  import atlas from '../assets/wordcards-atlas.png';
  import type { WordCard } from './wordCards';
  import { wordPicturesPath } from './wordPicturesPath';

  let { card, label, lang = 'ru' }: {
    card: Pick<WordCard, 'index' | 'picture'>;
    label: string;
    lang?: string;
  } = $props();
</script>

{#if card.picture}
  <img class="illustration" src={`${wordPicturesPath}${card.picture}.webp`}
    alt={label} {lang} width="320" height="320" loading="lazy" decoding="async" />
{:else if card.index !== undefined}
  <span
    class="illustration"
    role="img"
    aria-label={label}
    {lang}
    style:background-image={`url(${atlas})`}
    style:background-position={`${(card.index % 4) * 100 / 3}% ${Math.floor(card.index / 4) * 100 / 3}%`}
  ></span>
{/if}

<style>
  .illustration {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 1;
    background-color: #fffaf2;
    background-size: 400% 400%;
    background-repeat: no-repeat;
  }

  img { object-fit: contain; }
</style>
