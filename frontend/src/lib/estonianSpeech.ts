type RecognitionResult = ArrayLike<{ transcript: string }> & { isFinal: boolean };

type Recognition = {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  maxAlternatives: number;
  onresult: ((event: { resultIndex: number; results: ArrayLike<RecognitionResult> }) => void) | null;
  onerror: ((event: { error: string }) => void) | null;
  onend: (() => void) | null;
  start: () => void;
  abort: () => void;
};

type RecognitionConstructor = new () => Recognition;

const ERROR_MESSAGES: Record<string, string> = {
  'not-allowed': 'Разрешите доступ к микрофону в настройках браузера.',
  'service-not-allowed': 'Распознавание речи недоступно в этом браузере.',
  'audio-capture': 'Микрофон недоступен. Проверьте подключение и настройки.',
  'no-speech': 'Речь не слышна. Попробуйте ещё раз.',
  'language-not-supported': 'Браузер не поддерживает распознавание эстонского языка.',
  network: 'Не удалось распознать речь. Проверьте интернет.',
};

export function createEstonianRecognition(callbacks: {
  onResult: (alternatives: string[]) => void;
  onError: (message: string) => void;
  onEnd: () => void;
}): { start: () => void; abort: () => void } | null {
  if (typeof window === 'undefined') return null;

  const browser = window as Window & {
    SpeechRecognition?: RecognitionConstructor;
    webkitSpeechRecognition?: RecognitionConstructor;
  };
  const Constructor = browser.SpeechRecognition ?? browser.webkitSpeechRecognition;
  if (!Constructor) return null;

  const recognition = new Constructor();
  recognition.lang = 'et-EE';
  recognition.continuous = false;
  recognition.interimResults = false;
  recognition.maxAlternatives = 3;
  recognition.onresult = event => {
    for (let index = event.resultIndex; index < event.results.length; index += 1) {
      const result = event.results[index];
      if (!result.isFinal) continue;
      callbacks.onResult(Array.from(result, alternative => alternative.transcript));
    }
  };
  recognition.onerror = event => {
    if (event.error === 'aborted') return;
    callbacks.onError(ERROR_MESSAGES[event.error] ?? 'Не удалось распознать речь. Попробуйте ещё раз.');
  };
  recognition.onend = callbacks.onEnd;

  // Запись запускается вызывающим кодом только после нажатия кнопки микрофона.
  return {
    start: () => recognition.start(),
    abort: () => recognition.abort(),
  };
}
