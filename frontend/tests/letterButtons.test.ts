import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render } from '@testing-library/svelte';
import LetterButtons from '../src/lib/LetterButtons.svelte';
import SonaveebLink from '../src/lib/SonaveebLink.svelte';

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
});

function inputWithValue(value: string): HTMLInputElement {
  const input = document.createElement('input');
  input.value = value;
  document.body.append(input);
  return input;
}

describe('Eesti tähed', () => {
  it('renders all six letters and safely ignores clicks without a target', async () => {
    const view = render(LetterButtons);
    expect(view.getByRole('group', { name: 'Eesti tähed' })).toBeTruthy();
    expect(view.getAllByRole('button').map((button) => button.textContent)).toEqual(['õ', 'ä', 'ö', 'ü', 'š', 'ž']);
    await fireEvent.click(view.getByRole('button', { name: 'õ' }));
    expect(document.activeElement).toBe(document.body);
  });

  it('leaves a disabled target unchanged', async () => {
    const input = inputWithValue('töö');
    input.disabled = true;
    const view = render(LetterButtons, { props: { target: input } });
    await fireEvent.click(view.getByRole('button', { name: 'ö' }));
    expect(input.value).toBe('töö');
  });

  it('replaces the selection, emits a bubbling input event and restores the caret and focus', async () => {
    const input = inputWithValue('kala');
    input.setSelectionRange(1, 3);
    const onInput = vi.fn();
    document.body.addEventListener('input', onInput);
    const view = render(LetterButtons, { props: { target: input } });

    await fireEvent.click(view.getByRole('button', { name: 'ü' }));

    expect(input.value).toBe('küa');
    expect(input.selectionStart).toBe(2);
    expect(input.selectionEnd).toBe(2);
    expect(document.activeElement).toBe(input);
    expect(onInput).toHaveBeenCalledOnce();
    expect(onInput.mock.calls[0][0].bubbles).toBe(true);
    document.body.removeEventListener('input', onInput);
  });

  it('inserts at a collapsed caret without deleting neighbouring letters', async () => {
    const input = inputWithValue('to');
    input.setSelectionRange(1, 1);
    const view = render(LetterButtons, { props: { target: input } });
    await fireEvent.click(view.getByRole('button', { name: 'ö' }));
    expect(input.value).toBe('töo');
    expect(input.selectionStart).toBe(2);
  });

  it('appends to email inputs but reports InvalidStateError because they do not support a caret', async () => {
    const input = inputWithValue('tere@example.ee');
    input.type = 'email';
    expect(input.selectionStart).toBeNull();
    expect(input.selectionEnd).toBeNull();
    const onInput = vi.fn();
    input.addEventListener('input', onInput);
    const errors: unknown[] = [];
    const captureError = (event: ErrorEvent) => {
      errors.push(event.error);
      event.preventDefault();
    };
    const view = render(LetterButtons, { props: { target: input } });
    window.addEventListener('error', captureError, true);
    try {
      await fireEvent.click(view.getByRole('button', { name: 'š' }));
      expect(input.value).toBe('tere@example.eeš');
      expect(onInput).toHaveBeenCalledOnce();
      expect(document.activeElement).toBe(input);
      expect(errors).toHaveLength(1);
      expect(errors[0]).toBeInstanceOf(DOMException);
      expect(errors[0]).toMatchObject({ name: 'InvalidStateError' });
      expect(input.selectionStart).toBeNull();
      expect(input.selectionEnd).toBeNull();
    } finally {
      window.removeEventListener('error', captureError, true);
      input.removeEventListener('input', onInput);
    }
  });

  it('cancels mousedown so choosing a letter keeps the active input selected', async () => {
    const input = inputWithValue('t');
    input.focus();
    const view = render(LetterButtons, { props: { target: input } });
    const event = new MouseEvent('mousedown', { bubbles: true, cancelable: true });
    view.getByRole('button', { name: 'ä' }).dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(input);
  });
});

it('links each Estonian word to its encoded Sõnaveeb article in a separate tab', async () => {
  const view = render(SonaveebLink, { word: 'ära minema' });
  const link = view.getByRole('link', { name: 'ära minema' });
  expect(link.getAttribute('href')).toBe('https://sonaveeb.ee/search/unif/dlall/dsall/%C3%A4ra%20minema');
  expect(link.getAttribute('target')).toBe('_blank');
  expect(link.getAttribute('rel')).toBe('noopener');
  expect(link.getAttribute('lang')).toBe('et');
  expect(link.getAttribute('title')).toBe('Sõnaveeb: ära minema');

  await view.rerender({ word: 'süüa' });
  expect(view.getByRole('link', { name: 'süüa' }).getAttribute('href')).toBe('https://sonaveeb.ee/search/unif/dlall/dsall/s%C3%BC%C3%BCa');
});
