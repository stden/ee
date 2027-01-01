import { describe, test } from 'vitest';
import { acceptedAnswers, blankParts, completeSentence, kaandedItems } from '../../src/lib/kaanded';
import { isCorrect, normalizeAnswer } from '../../src/lib/lihtminevik';
import { NUMBER_POOL, numberToEstonian } from '../../src/lib/numbers';
import { pastSentences, templateParts } from '../../src/lib/pastSentences';

describe('ee.hara.center Estonian trainer benchmarks', () => {
  test('numbers, cases, and sentence templates', async ({ bench }) => {
    await bench.compare(
      bench('numberToEstonian across NUMBER_POOL', () => {
        for (const n of NUMBER_POOL) {
          numberToEstonian(n);
        }
      }),
      bench('kaanded blankParts + acceptedAnswers + completeSentence', () => {
        for (const item of kaandedItems) {
          blankParts(item);
          acceptedAnswers(item);
          completeSentence(item);
        }
      }),
      bench('pastSentences templateParts + normalizeAnswer/isCorrect', () => {
        for (const sentence of pastSentences) {
          templateParts(sentence.template);
        }
        isCorrect(normalizeAnswer('Mina läksin eile koju'), 'mina läksin eile koju');
      }),
    );
  });
});
