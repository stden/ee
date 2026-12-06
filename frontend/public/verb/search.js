const input = document.querySelector('#verb-search');
const counter = document.querySelector('#verb-count');
const empty = document.querySelector('#verb-empty');
const cards = [...document.querySelectorAll('#verb-cards .card')].map((card) => ({
  element: card,
  text: card.textContent.normalize('NFC').toLocaleLowerCase('et'),
}));

function filterVerbs() {
  const words = input.value.normalize('NFC').toLocaleLowerCase('et').trim().split(/\s+/).filter(Boolean);
  let visible = 0;

  for (const { element, text } of cards) {
    element.hidden = !words.every((word) => text.includes(word));
    if (!element.hidden) visible += 1;
  }

  counter.textContent = `${visible} / ${cards.length} verbi`;
  empty.hidden = visible > 0;
}

input.addEventListener('input', filterVerbs);
filterVerbs();
