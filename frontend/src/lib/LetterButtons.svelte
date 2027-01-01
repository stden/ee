<script lang="ts">
  // Кнопки эстонских букв: вставляют букву в активное поле на место курсора.
  export let target: HTMLInputElement | null = null;

  const letters = ['õ', 'ä', 'ö', 'ü', 'š', 'ž'];

  function insert(letter: string) {
    if (!target || target.disabled) return;
    const start = target.selectionStart ?? target.value.length;
    const end = target.selectionEnd ?? start;
    target.value = target.value.slice(0, start) + letter + target.value.slice(end);
    // Событие input нужно, чтобы bind:value в родителе увидел изменение.
    target.dispatchEvent(new Event('input', { bubbles: true }));
    target.focus();
    target.setSelectionRange(start + letter.length, start + letter.length);
  }
</script>

<div class="letters" role="group" aria-label="Eesti tähed">
  {#each letters as letter}
    <button type="button" onmousedown={(event) => event.preventDefault()} onclick={() => insert(letter)} lang="et">{letter}</button>
  {/each}
</div>

<style>
  .letters {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 0.4em 0 0.8em;
  }

  button {
    font: inherit;
    font-size: 1.15em;
    min-width: 44px;
    min-height: 44px;
    box-sizing: border-box;
    padding: 6px 10px;
    border: 1px solid #777;
    border-radius: 6px;
    background: #f4f4f4;
    color: inherit;
    cursor: pointer;
  }

  button:hover {
    background: #e6e6e6;
  }
</style>
