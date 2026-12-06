import { readFileSync } from 'node:fs';
import { beforeEach, expect, it } from 'vitest';

function search(value: string) {
  const input = document.querySelector<HTMLInputElement>('#verb-search')!;
  input.value = value;
  input.dispatchEvent(new Event('input'));
  return [...document.querySelectorAll<HTMLElement>('.card')]
    .filter((card) => !card.hidden)
    .map((card) => card.dataset.lemma);
}

beforeEach(() => {
  document.body.innerHTML = `
    <input id="verb-search" type="search">
    <output id="verb-count"></output>
    <p id="verb-empty" hidden>Ühtegi vastet ei leitud.</p>
    <div id="verb-cards">
      <section class="card" data-lemma="uskuma"><h2>uskuma · believe</h2><p>uskuda</p><p>usun</p></section>
      <section class="card" data-lemma="minema"><h2>minema</h2><p>lähen</p><p>mine!</p></section>
      <section class="card" data-lemma="aru saama"><h2>aru saama</h2><p>saan aru</p></section>
    </div>`;
  const script = readFileSync('public/verb/search.js', 'utf8');
  new Function('document', script)(document);
});

it('finds verbs by their infinitive, conjugated form and supplied meaning', () => {
  expect(search('uskuda')).toEqual(['uskuma']);
  expect(search('believe')).toEqual(['uskuma']);
  expect(search('  LÄHEN  ')).toEqual(['minema']);
  expect(document.querySelector('#verb-count')!.textContent).toBe('1 / 3 verbi');
});

it('matches multiword verbs regardless of the form’s word order', () => {
  expect(search('saan aru')).toEqual(['aru saama']);
  expect(search('aru saan')).toEqual(['aru saama']);
});

it('shows an empty result and restores all cards when search is cleared', () => {
  expect(search('zzzz')).toEqual([]);
  expect(document.querySelector<HTMLElement>('#verb-empty')!.hidden).toBe(false);
  expect(document.querySelector('#verb-count')!.textContent).toBe('0 / 3 verbi');
  expect(search('')).toEqual(['uskuma', 'minema', 'aru saama']);
  expect(document.querySelector<HTMLElement>('#verb-empty')!.hidden).toBe(true);
});
