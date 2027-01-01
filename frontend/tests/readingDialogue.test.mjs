import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dialogueLines, normalizeSentence, segments } from '../src/lib/readingDialogue.ts';

test('ответ совпадает с текстом без регистра, знаков и лишних пробелов', () => {
  assert.equal(normalizeSentence('  Ära siis aita,  kui sa selline oled... '), 'ära siis aita kui sa selline oled');
  assert.equal(normalizeSentence('KAS TÕESTI?'), 'kas tõesti');
  assert.notEqual(normalizeSentence('Kas tõesti'), normalizeSentence('Kas testi'));
});

test('выделение на листе попадает в текст реплики', () => {
  for (const line of dialogueLines.filter((entry) => entry.mark)) {
    assert.ok(line.et.includes(line.mark.text), `выделение не найдено в: ${line.et}`);
  }
  const parts = segments(dialogueLines[5]);
  assert.deepEqual(parts.map((part) => part.text).join(''), dialogueLines[5].et);
  assert.equal(parts[1].color, 'magenta');
});

test('диалог содержит 18 реплик без тире в начале', () => {
  assert.equal(dialogueLines.length, 18);
  assert.ok(dialogueLines.every((line) => !line.et.startsWith('-')));
});
