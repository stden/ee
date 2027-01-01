<script lang="ts">
  export let en: string | undefined = undefined;
  export let ru: string | undefined = undefined;
  export let tr: string | undefined = undefined;

  $: translations = [{ lang: 'en', text: en }, { lang: 'ru', text: ru }, { lang: 'tr', text: tr }].filter((entry) => entry.text);
</script>

{#each translations as entry, index}{#if index > 0}{' · '}{/if}<span lang={entry.lang}>{entry.text}</span>{/each}
