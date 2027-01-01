<script lang="ts">
  import QuizTrainer from './QuizTrainer.svelte';
  import { single, type QuizItem } from './quiz';

  // Эстонское предложение — ответ; английский и русский перевод — подсказка.
  const sentences = [
    { et: 'Mulle meeldib töötada kodukontoris.', en: 'I like working from home.', ru: 'Мне нравится работать из дома.' },
    { et: 'Mulle meeldib juua kanget kohvi.', en: 'I like drinking strong coffee.', ru: 'Мне нравится пить крепкий кофе.' },
    { et: 'Mulle ei meeldi oodata kedagi.', en: "I don't like waiting for someone.", ru: 'Мне не нравится кого-либо ждать.' },
    { et: 'Mulle meeldib kohtuda töökaaslastega.', en: 'I like meeting my colleagues.', ru: 'Мне нравится встречаться с коллегами.' },
    { et: 'Mulle ei meeldi istuda öösel netis.', en: "I don't like being online at night.", ru: 'Мне не нравится сидеть ночью в интернете.' },
    { et: 'Mulle meeldib süüa midagi eksootilist.', en: 'I like eating something exotic.', ru: 'Мне нравится есть что-нибудь экзотическое.' },
    { et: 'Mulle meeldib käia turul.', en: 'I like going to the market.', ru: 'Мне нравится ходить на рынок.' },
    { et: 'Mulle meeldib vaadata seebiseriaale.', en: 'I like watching soap operas.', ru: 'Мне нравится смотреть сериалы.' },
    { et: 'Mulle meeldib treenida jõusaalis.', en: 'I like working out at the gym.', ru: 'Мне нравится тренироваться в спортзале.' },
    { et: 'Mulle ei meeldi jalutada surnuaias.', en: "I don't like walking in a cemetery.", ru: 'Мне не нравится гулять по кладбищу.' },
    { et: 'Mulle meeldib näidata sõbrale oma puhkuse fotosid.', en: 'I like showing my holiday photos to a friend.', ru: 'Мне нравится показывать другу фотографии из отпуска.' },
    { et: 'Mulle meeldib käia poodides.', en: 'I like going shopping.', ru: 'Мне нравится ходить по магазинам.' },
  ];

  const items: QuizItem[] = sentences.map((sentence) => single(`${sentence.en} · ${sentence.ru}`, sentence.et));
</script>

<QuizTrainer title="Treening: Mulle meeldib / ei meeldi · Мне нравится / не нравится" {items} />
