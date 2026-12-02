const input = document.querySelector('#verb-search');
const counter = document.querySelector('#verb-count');
const empty = document.querySelector('#verb-empty');
const levelButtons = [...document.querySelectorAll('[data-level-filter]')];
const cards = [...document.querySelectorAll('#verb-cards .card')].map((card) => ({
  element: card,
  level: card.dataset.level || '',
  text: card.textContent.normalize('NFC').toLocaleLowerCase('et'),
}));

let selectedLevel = '';

function filterVerbs() {
  const words = input.value.normalize('NFC').toLocaleLowerCase('et').trim().split(/\s+/).filter(Boolean);
  let visible = 0;

  for (const { element, level, text } of cards) {
    const matchesLevel = !selectedLevel || level === selectedLevel;
    const matchesQuery = words.every((word) => text.includes(word));
    element.hidden = !(matchesLevel && matchesQuery);
    if (!element.hidden) visible += 1;
  }

  counter.textContent = `${visible} / ${cards.length} verbi`;
  empty.hidden = visible > 0;
}

for (const button of levelButtons) {
  button.addEventListener('click', () => {
    selectedLevel = button.dataset.levelFilter || '';
    for (const item of levelButtons) {
      item.setAttribute('aria-pressed', String(item === button));
    }
    filterVerbs();
  });
}

input.form?.addEventListener('submit', (event) => event.preventDefault());
input.addEventListener('input', filterVerbs);
filterVerbs();
