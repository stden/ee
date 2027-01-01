import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';
import { createEstonianRecognition } from '../src/lib/estonianSpeech.ts';

const originalWindow = Object.getOwnPropertyDescriptor(globalThis, 'window');

afterEach(() => {
  if (originalWindow) Object.defineProperty(globalThis, 'window', originalWindow);
  else delete globalThis.window;
});

function setup(apiName = 'SpeechRecognition') {
  const instances = [];
  class FakeRecognition {
    starts = 0;
    aborts = 0;
    constructor() { instances.push(this); }
    start() { this.starts += 1; }
    abort() { this.aborts += 1; }
  }
  globalThis.window = { [apiName]: FakeRecognition };
  const results = [];
  const errors = [];
  let ends = 0;
  const controller = createEstonianRecognition({
    onResult: alternatives => results.push(alternatives),
    onError: message => errors.push(message),
    onEnd: () => { ends += 1; },
  });
  return { controller, recognition: instances[0], results, errors, get ends() { return ends; } };
}

function result(isFinal, ...transcripts) {
  return Object.assign(transcripts.map(transcript => ({ transcript })), { isFinal });
}

test('returns null without a browser window', () => {
  delete globalThis.window;
  assert.equal(createEstonianRecognition({ onResult() {}, onError() {}, onEnd() {} }), null);
});

test('returns null when the browser has no speech recognition API', () => {
  globalThis.window = {};
  assert.equal(createEstonianRecognition({ onResult() {}, onError() {}, onEnd() {} }), null);
});

for (const apiName of ['SpeechRecognition', 'webkitSpeechRecognition']) {
  test(`configures ${apiName} for one Estonian answer without recording immediately`, () => {
    const { controller, recognition } = setup(apiName);
    assert.ok(controller);
    assert.equal(recognition.lang, 'et-EE');
    assert.equal(recognition.continuous, false);
    assert.equal(recognition.interimResults, false);
    assert.equal(recognition.maxAlternatives, 3);
    assert.equal(recognition.starts, 0);
    controller.start();
    assert.equal(recognition.starts, 1);
  });
}

test('prefers the standard API when both constructors exist', () => {
  const { controller } = setup();
  globalThis.window.webkitSpeechRecognition = class {
    constructor() { assert.fail('prefixed API should not be selected'); }
  };
  assert.ok(controller);
  assert.ok(createEstonianRecognition({ onResult() {}, onError() {}, onEnd() {} }));
});

test('forwards only new final alternatives, preserving all candidate transcripts', () => {
  const { recognition, results } = setup();
  recognition.onresult({ resultIndex: 1, results: [
    result(true, 'previous result'),
    result(false, 'unfinished'),
    result(true, 'õun', 'õun.', 'õuna'),
  ] });
  assert.deepEqual(results, [['õun', 'õun.', 'õuna']]);
});

test('forwards the browser end event without ending before it occurs', () => {
  const state = setup();
  state.controller.start();
  assert.equal(state.ends, 0);
  state.recognition.onend();
  assert.equal(state.ends, 1);
});

test('abort delegates to the active recognizer and aborted events stay silent', () => {
  const state = setup();
  state.controller.start();
  state.controller.abort();
  assert.equal(state.recognition.aborts, 1);
  state.recognition.onerror({ error: 'aborted' });
  state.recognition.onend();
  assert.deepEqual(state.errors, []);
  assert.equal(state.ends, 1);
});

test('lets the caller handle synchronous start failures', () => {
  const { controller, recognition } = setup();
  const failure = new Error('permission blocked');
  recognition.start = () => { throw failure; };
  assert.throws(() => controller.start(), error => error === failure);
});

for (const [error, message] of [
  ['not-allowed', 'Разрешите доступ к микрофону в настройках браузера.'],
  ['service-not-allowed', 'Распознавание речи недоступно в этом браузере.'],
  ['audio-capture', 'Микрофон недоступен. Проверьте подключение и настройки.'],
  ['no-speech', 'Речь не слышна. Попробуйте ещё раз.'],
  ['language-not-supported', 'Браузер не поддерживает распознавание эстонского языка.'],
  ['network', 'Не удалось распознать речь. Проверьте интернет.'],
  ['unknown-error', 'Не удалось распознать речь. Попробуйте ещё раз.'],
]) {
  test(`shows a usable Russian message for ${error}`, () => {
    const { recognition, errors } = setup();
    recognition.onerror({ error });
    assert.deepEqual(errors, [message]);
  });
}
