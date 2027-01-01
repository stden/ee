import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { test } from 'node:test';

const generatorUrl = new URL('./gen_verb_pictures.ts', import.meta.url);

async function generator() {
  assert.ok(existsSync(generatorUrl), 'Picture exporter is missing');
  return import('./gen_verb_pictures');
}

test('uses the exact idiom picture before a literal head picture', async () => {
  const { resolvePicture } = await generator();
  assert.deepEqual(resolvePicture('välja nägema', { nägema: { icon: 'eye' } }),
    { icon: 'face' });
  assert.deepEqual(resolvePicture('aru saama', {
    'aru saama': { icon: 'thought', badge: '✓' },
  }), { icon: 'thought', badge: '✓' });
});

test('keeps a semantic badge and uses small arrows for unbadged compound scenes', async () => {
  const { resolvePicture } = await generator();
  assert.deepEqual(resolvePicture('välja surema', {
    surema: { icon: 'person', badge: '×' },
  }), { icon: 'person', badge: '×' });
  assert.deepEqual(resolvePicture('üles lugema', {}), { icon: 'read', badge: '↑' });
});

test('fails for an uncurated word instead of choosing a generic icon', async () => {
  const { resolvePicture } = await generator();
  assert.throws(() => resolvePicture('tundmatuverbma', {}), /tundmatuverbma/);
});

test('rejects picture IDs absent from the shared sprite', async () => {
  const { resolvePicture, validatePicture } = await generator();
  assert.throws(() => validatePicture('uskuma', { icon: 'invented-icon' }, new Set(['thought'])),
    /invented-icon/);
  assert.throws(() => validatePicture('uskuma', { icon: 'thought', badge: 123 as unknown as string }, new Set(['thought'])),
    /Некорректный знак/);
  assert.doesNotThrow(() => validatePicture('uskuma', { icon: 'thought' }, new Set(['thought'])));
  assert.deepEqual(resolvePicture('sisse lugema', {}), { icon: 'read', badge: '→' });
  assert.deepEqual(resolvePicture('välja tundmatuhead', { tundmatuhead: { icon: 'person', badge: '!' } }), { icon: 'person', badge: '!' });
});
