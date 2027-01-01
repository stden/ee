import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { pronounRows } from '../src/lib/externalCasePronouns';
import { kaandedItems, memoryRules } from '../src/lib/kaanded';
import { expectedAnswers, persons } from '../src/lib/lihtminevik';
import { lihtminevikVerbs } from '../src/lib/lihtminevikForms';
import { meeldibItems } from '../src/lib/meeldibItems';
import { numberToEstonian } from '../src/lib/numbers';
import { pastSentences } from '../src/lib/pastSentences';
import { LEARNED_STREAK } from '../src/lib/quiz';

const leanDir = resolve(dirname(fileURLToPath(import.meta.url)), '../../lean/EestiSpec');

function stripLeanComments(source: string): string {
  let out = '';
  let i = 0;
  let commentDepth = 0;
  let inString = false;
  while (i < source.length) {
    const ch = source[i];
    const next = source[i + 1];
    if (commentDepth > 0) {
      if (ch === '/' && next === '-') {
        commentDepth += 1;
        i += 2;
      } else if (ch === '-' && next === '/') {
        commentDepth -= 1;
        i += 2;
        if (commentDepth === 0) out += ' ';
      } else {
        if (ch === '\n') out += '\n';
        i += 1;
      }
      continue;
    }
    if (inString) {
      out += ch;
      if (ch === '\\' && next !== undefined) {
        out += next;
        i += 2;
      } else if (ch === '"') {
        inString = false;
        i += 1;
      } else {
        i += 1;
      }
      continue;
    }
    if (ch === '/' && next === '-') {
      commentDepth = 1;
      i += 2;
    } else if (ch === '-' && next === '-') {
      while (i < source.length && source[i] !== '\n') i += 1;
    } else {
      if (ch === '"') inString = true;
      out += ch;
      i += 1;
    }
  }
  return out;
}

function readLean(file: string): string {
  return stripLeanComments(readFileSync(resolve(leanDir, file), 'utf8'));
}

function readAllGrammarLean(): string {
  return [
    'Grammar/Phonology.lean',
    'Grammar/Nominals.lean',
    'Grammar/PronounsAndNumerals.lean',
    'Grammar/Verbs.lean',
    'Grammar/Syntax.lean',
  ]
    .map(readLean)
    .join('\n');
}

describe('Lean 4 formal specification conformance', () => {
  it('matches LEARNED_STREAK and core enum definitions in Lean', () => {
    const core = readLean('Core.lean');
    expect(core).toContain(`def LEARNED_STREAK : Nat := ${LEARNED_STREAK}`);
    for (const color of ['green', 'yellow', 'cyan', 'magenta']) {
      expect(core).toContain(`=> "${color}"`);
    }
    for (const level of ['A1', 'A2', 'B1']) {
      expect(core).toContain(`=> "${level}"`);
    }
  });

  it('covers all 9 kaanded cases and ni-na-ta-ga noun-phrase examples in Lean', () => {
    const nominals = readLean('Grammar/Nominals.lean');
    const uniqueCases = [...new Set(kaandedItems.map((item) => item.case))];
    expect(uniqueCases).toHaveLength(9);
    for (const caseName of uniqueCases) {
      expect(nominals).toContain(`.${caseName}`);
    }
    for (const rule of memoryRules) {
      expect(nominals).toContain(`"${rule.ending.replace(/^-/, '')}"`);
    }
    for (const example of [
      'uues majas',
      'väikesesse kohvikusse',
      'pimedal tänaval',
      'imeliku sugulasega',
      'huvitava raamatuta',
      'selle kõrge valge majani',
    ]) {
      expect(kaandedItems.some((item) => item.answer === example)).toBe(true);
      expect(nominals).toContain(`"${example}"`);
    }
  });

  it('verifies plural rules (de/te, i-plural, partitive plural) and phonological gradation in Lean', () => {
    const grammar = readAllGrammarLean();
    for (const marker of [
      'inductive PluralGenKind',
      'inductive PluralPartKind',
      'inductive PluralStyle',
      'def Case.supportsIPlural',
      'theorem deTe_semantic_case_from_plGen',
      'theorem iPlural_falls_back_to_plGen_on_ninataga',
      'def weakenStem',
      'theorem gradation_catalog_verified',
    ]) {
      expect(grammar).toContain(marker);
    }
    for (const form of [
      'need majad',
      'uued majad',
      'uutes majades',
      'uute majadega',
      'huvitavate raamatuteta',
      'uusis majus',
      'raamatuis',
      'raamatuist',
      'majule',
      'majadega',
      'maju',
      'raamatuid',
      'uusi',
      'tordid',
      'kurgid',
      'vaibad',
      'kapid',
      'potid',
      'tekid',
      'kuked',
      'peod',
      'toad',
      'noad',
      'loe',
    ]) {
      expect(grammar).toContain(`"${form}"`);
    }
  });

  it('verifies lihtminevik person set, sa === nad syncretism, and ei negation invariant', () => {
    const pronouns = readLean('Grammar/PronounsAndNumerals.lean');
    const verbs = readLean('Grammar/Verbs.lean');
    expect([...persons]).toEqual(['ma', 'sa', 'ta', 'me', 'te', 'nad']);
    for (const p of persons) {
      expect(pronouns).toContain(`.${p}`);
    }
    for (const verbName of ['lugema', 'rääkima', 'vaatama', 'puhkama', 'õppima', 'kinkima']) {
      const verb = lihtminevikVerbs.find((item) => item.ma === verbName);
      expect(verb, `missing verb ${verbName}`).toBeDefined();
      expect(verb!.forms.sa).toBe(verb!.forms.nad);
      expect(verb!.negative.startsWith('ei ')).toBe(true);
      expect(expectedAnswers(verb!).negative).toBe(verb!.negative.slice(3));
      expect(verbs).toContain(`"${verbName}"`);
    }
  });

  it('matches external case pronoun forms with Lean specification', () => {
    const pronouns = readLean('Grammar/PronounsAndNumerals.lean');
    const byPronoun = new Map(pronounRows.map((row) => [row.pronoun, row]));
    for (const key of ['mina', 'sina', 'tema', 'meie', 'teie', 'nemad']) {
      const row = byPronoun.get(key);
      expect(row, `missing pronoun ${key}`).toBeDefined();
      expect(pronouns).toContain(`"${key}"`);
      for (const caseId of ['le', 'l', 'lt', 'ga', 'ta'] as const) {
        const primary = row!.forms[caseId][0];
        expect(pronouns).toContain(`"${primary}"`);
      }
    }
  });

  it('verifies Estonian 32-letter alphabet, 6 special letters, and assimilative gradation in Lean', () => {
    const phonology = readLean('Grammar/Phonology.lean');
    expect(phonology).toContain('def ESTONIAN_ALPHABET : String := "abcdefghijklmnopqrsšzžtuvwõäöüxy"');
    for (const ch of ['õ', 'ä', 'ö', 'ü', 'š', 'ž']) {
      expect(phonology).toContain(`'${ch}'`);
    }
    for (const marker of [
      'def PRIMARY_STRESS_SYLLABLE : Nat := 1',
      'def toLowerCharEstonian',
      'theorem estonian_uppercase_diacritics_verified',
      'theorem estonian_alphabet_order_verified',
      'theorem consonantLoss_requires_surrounding_vowels',
      'def applyAssimilationRev',
      'def strengthenStem',
      'theorem assimilative_gradation_verified',
    ]) {
      expect(readLean('Core.lean') + '\n' + phonology).toContain(marker);
    }
  });

  it('verifies adjective comparison degrees and short illative rules in Lean', () => {
    const nominals = readLean('Grammar/Nominals.lean');
    for (const marker of [
      'inductive CaseGroup',
      'theorem case_groups_partition',
      'def Noun.declineSgWithIllative',
      'theorem short_illative_examples_verified',
      'inductive ComparisonDegree',
      'theorem comparison_examples_verified',
    ]) {
      expect(nominals).toContain(marker);
    }
    for (const form of ['majja', 'koju', 'tuppa', 'kätte', 'uuem', 'ilusam', 'vanem', 'suurem', 'parem', 'parim']) {
      expect(nominals).toContain(`"${form}"`);
    }
  });

  it('verifies Estonian numerals 0..1000 and numeral case agreement against numbers.ts', () => {
    const pronouns = readLean('Grammar/PronounsAndNumerals.lean');
    const samples = [0, 1, 2, 10, 11, 19, 20, 21, 34, 42, 99, 100, 101, 150, 200, 365, 999, 1000];
    for (const n of samples) {
      const word = numberToEstonian(n);
      expect(pronouns).toContain(`some "${word}"`);
    }
    for (const marker of [
      'theorem numberToEstonian_out_of_range',
      'theorem numeral_one_governs_nominative_sg',
      'theorem numeral_other_governs_partitive_sg',
      'theorem numeral_agreement_examples',
    ]) {
      expect(pronouns).toContain(marker);
    }
  });

  it('verifies all 4 moods, impersonal voice, 5 supine cases, i-past, and phrasal verbs in Lean', () => {
    const verbs = readLean('Grammar/Verbs.lean');
    for (const verbName of ['panema', 'saama', 'andma', 'naerma']) {
      const verb = lihtminevikVerbs.find((item) => item.ma === verbName);
      expect(verb, `missing past verb ${verbName}`).toBeDefined();
      expect(verbs).toContain(`"${verb!.forms.ma}"`);
      expect(verbs).toContain(`"${verb!.forms.ta}"`);
    }
    for (const marker of [
      'inductive PastStemKind',
      'sIsPast',
      'inductive ImperativeSlot',
      'inductive SupineCase',
      'def VerbLexeme.conjugateTingiv',
      'def VerbLexeme.conjugateKaudne',
      'def VerbLexeme.conjugateImpersonal',
      'theorem impersonal_is_person_invariant',
      'theorem all_textbook_verbs_have_impersonal',
      'theorem supine_suffixes_verified',
      '"pannes"',
      'theorem phrasal_verb_aru_saama_verified',
    ]) {
      expect(verbs).toContain(marker);
    }
  });

  it('verifies MA/DA infinitive triggers, sihitis object case, questions, and negative concord in Lean', () => {
    const syntax = readLean('Grammar/Syntax.lean');
    expect(meeldibItems.some((item) => item.answers[0] === 'lugeda')).toBe(true);
    expect(pastSentences.some((s) => s.estonian.includes('ei hilinenud kunagi'))).toBe(true);
    for (const marker of [
      'inductive InfinitiveTrigger',
      'theorem obligation_pean_vs_onVaja_tuleb',
      'theorem ma_da_infographic_examples_verified',
      'theorem external_case_roles_distinct',
      'theorem negation_always_forces_partitive',
      'theorem plural_total_object_is_nominative',
      'theorem impersonal_total_object_is_nominative',
      'def possessionClauseMass',
      'def existentialClauseMass',
      'def numeralTotalObjectCase',
      'def impersonalModalObjectCase',
      'theorem yesNoQuestion_normalizes_initial_cap',
      '"Kas sa loed?"',
      'structure NegativeConcord',
      'theorem syntax_examples',
    ]) {
      expect(syntax).toContain(marker);
    }
  });
});
