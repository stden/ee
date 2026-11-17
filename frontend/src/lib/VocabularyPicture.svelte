<script lang="ts">
  import { wordIllustration } from './wordIllustrations';

  let {
    word,
    hint = '',
    picture = null,
    size = 48,
  }: { word: string; hint?: string; picture?: string | null; size?: number } = $props();

  const picturesPath = `${import.meta.env.BASE_URL}word-pictures/`;
  const illustration = $derived(wordIllustration(word, hint));
</script>

{#if picture?.startsWith('#')}
  <span class="picture swatch" role="img" aria-label={hint || 'Värv'} style:width={`${size}px`} style:height={`${size}px`} style:background={picture}></span>
{:else if illustration}
  <span class="picture drawing" role="img" aria-label={hint || 'Sõna illustratsioon'} style:width={`${size}px`} style:height={`${size}px`}>
    <img src={`${picturesPath}${illustration.icon}.webp`} alt="" width={size} height={size} loading="lazy" decoding="async" />
    {#if illustration.badge}<span class="badge" aria-hidden="true" style:font-size={`${size * 0.23}px`}>{illustration.badge}</span>{/if}
  </span>
{:else if picture}
  <span class="picture emoji" role="img" aria-label={hint || 'Sõna illustratsioon'} style:width={`${size}px`} style:height={`${size}px`} style:font-size={`${size * 0.7}px`}>{picture}</span>
{/if}

<style>
  .picture {
    display: inline-flex;
    flex: 0 0 auto;
    align-items: center;
    justify-content: center;
    vertical-align: middle;
    box-sizing: border-box;
  }

  .drawing {
    position: relative;
    background: #fffaf2;
    border: 1px solid #e8dfd1;
    border-radius: 12px;
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
    padding: 2px;
    box-sizing: border-box;
  }

  .badge {
    position: absolute;
    right: -3px;
    bottom: -3px;
    display: grid;
    place-items: center;
    min-width: 44%;
    height: 44%;
    padding: 0 2px;
    box-sizing: border-box;
    border: 1.5px solid #fffaf2;
    border-radius: 50%;
    background: #334155;
    color: #fff;
    font-weight: 700;
    line-height: 1;
  }

  .swatch {
    border: 1px solid #888;
    border-radius: 12px;
  }
</style>
