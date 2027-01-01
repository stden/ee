import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ORIGIN = 'https://ee.hara.center';
// Каталог сборки: первый аргумент (его передаёт vite-плагин с учётом --outDir и тест), по умолчанию frontend/dist.
const DEFAULT_DIST_DIR = path.resolve(process.argv[2] ?? path.join(import.meta.dirname, '..', 'dist'));
const TODAY = new Date().toISOString().slice(0, 10);
export const INDEXNOW_KEY = 'be512705131169ad31aeaf055e6990f8';

export const GUIDES = [
  {
    slug: '14-kaanet',
    title: '14 падежей эстонского языка (14 käänet) — таблица и тренажёр',
    shortTitle: '14 падежей (14 käänet)',
    description:
      'Все 14 падежей эстонского языка с вопросами, окончаниями и примерами (ед. и мн. число). Бесплатный интерактивный тренажёр онлайн.',
    h1: '14 падежей эстонского языка (14 käänet)',
    lead: 'Таблица всех 14 эстонских падежей с вопросами на эстонском и русском, базовыми формами Nimetav–Omastav–Osastav и переходом к интерактивным упражнениям.',
    ctaHref: '/#kaanded',
    ctaLabel: 'Открыть тренажёр падежей',
    secondaryHref: '/#le-l-lt',
    secondaryLabel: 'Упражнения на -le / -l / -lt',
    rows: [
      ['1. Nimetav (Именительный)', 'kes? mis?', 'maja, raamat', 'основа слова'],
      ['2. Omastav (Родительный)', 'kelle? mille?', 'maja, raamatu', 'главная основа для всех следующих падежей'],
      ['3. Osastav (Партитив)', 'keda? mida?', 'maja, raamatut', '-t / -d / -da / нулевое окончание'],
      ['4. Sisseütlev (Внутрь)', 'kellesse? millesse? kuhu?', 'majja, raamatusse', '-sse или краткая форма'],
      ['5. Seesütlev (Где, внутри)', 'kelles? milles? kus?', 'majas, raamatus', 'Omastav + -s'],
      ['6. Seestütlev (Откуда)', 'kellest? millest? kust?', 'majast, raamatust', 'Omastav + -st'],
      ['7. Alaleütlev (Куда, на)', 'kellele? millele?', 'majale, raamatule', 'Omastav + -le'],
      ['8. Alalütlev (У кого, на чём)', 'kellel? millel? kus?', 'majal, raamatul', 'Omastav + -l'],
      ['9. Alaltütlev (От кого, с)', 'kellelt? millelt? kust?', 'majalt, raamatult', 'Omastav + -lt'],
      ['10. Saav (В качестве кого)', 'kelleks? milleks?', 'majaks, raamatuks', 'Omastav + -ks'],
      ['11. Rajav (До предела)', 'kelleni? milleni?', 'majani, raamatuni', 'Omastav + -ni'],
      ['12. Olev (Будучи кем)', 'kellena? millena?', 'majana, raamatuna', 'Omastav + -na'],
      ['13. Ilmaütlev (Без кого)', 'kelleta? milleta?', 'majata, raamatuta', 'Omastav + -ta'],
      ['14. Kaasaütlev (С кем/чем)', 'kellega? millega?', 'majaga, raamatuga', 'Omastav + -ga'],
    ],
    tips: [
      'Запоминайте сразу тройку основ: Nimetav — Omastav — Osastav (например: raamat — raamatu — raamatut).',
      'Падежи с 5-го по 14-й в единственном числе строятся прямо от основы Omastav.',
      'Внутренние и внешние местные падежи работают тройками: -sse / -s / -st и -le / -l / -lt.',
    ],
    faq: [
      {
        q: 'Сколько падежей в эстонском языке и какие учить первыми?',
        a: 'В эстонском языке 14 падежей. На уровне A1–A2 важнее всего освоить базовую тройку (Nimetav, Omastav, Osastav) и местные падежи места и направления (-s, -st, -sse, -l, -le, -lt), а также -ga и -ta.',
      },
      {
        q: 'Можно ли потренировать падежи бесплатно онлайн?',
        a: 'Да, в тренажёре ee.hara.center есть отдельные разделы по всем 14 падежам и внешним падежам -le/-l/-lt с мгновенной проверкой ответов.',
      },
    ],
  },
  {
    slug: 'a2-b1-eksam',
    title: 'Экзамен по эстонскому A2, B1 и B2 — подготовка онлайн',
    shortTitle: 'Подготовка к экзамену A2 / B1 / B2',
    description:
      'Подготовка к экзамену по эстонскому языку A2, B1 и B2 в Эстонии: 4 части, проходной балл 60%, лексика, грамматика и бесплатный тренажёр.',
    h1: 'Подготовка к экзамену по эстонскому языку (A2, B1, B2)',
    lead: 'Структура государственного уровневого экзамена (Tasemeeksam), темы для устной и письменной части и бесплатные модули лексики B1, чтения и грамматики.',
    ctaHref: '/#b1',
    ctaLabel: 'Тренировать слова уровня B1',
    secondaryHref: '/#lugemine',
    secondaryLabel: 'Открыть диалоги и чтение',
    rows: [
      ['Kuulamine (Аудирование)', '25% оценки', 'Объявления, звонки, диалоги', 'слушать в обычном темпе'],
      ['Lugemine (Чтение)', '25% оценки', 'Письма, инструкции, заметки', 'ищите ключевые факты и даты'],
      ['Kirjutamine (Письмо)', '25% оценки', 'Короткое сообщение или e-mail', 'чёткая структура и падежи'],
      ['Rääkimine (Говорение)', '25% оценки', 'Диалог и описание ситуации', 'бытовые фразы и прошедшее время'],
    ],
    tips: [
      'Для сдачи экзамена нужно набрать минимум 60% баллов (ни одна часть не должна быть 0).',
      'На B1 обязательно уверенно отличать olevik (настоящее) и lihtminevik (простое прошедшее), а также ma- и da-инфинитивы.',
      'Ежедневная тренировка 10–15 минут в тренажёре B1-лексики и диалогов быстрее даёт уверенность, чем зубрёжка раз в неделю.',
    ],
    faq: [
      {
        q: 'Какой минимальный балл нужен на экзамене A2 или B1 в Эстонии?',
        a: 'Для успешной сдачи государственного экзамена по эстонскому языку необходимо набрать не менее 60% от общего числа баллов (60 из 100).',
      },
      {
        q: 'Что проверить в последнюю неделю перед экзаменом B1?',
        a: 'Повторите падежи места (-s/-st/-sse и -l/-le/-lt), отрицание в прошедшем времени (ei + nud) и клише для деловых и личных писем.',
      },
    ],
  },
  {
    slug: 'tegusona-vormid',
    title: 'Глаголы в эстонском: ma/da-инфинитив и времена',
    shortTitle: 'Глаголы (ma-/da- и времена)',
    description:
      'Справочник и тренажёр эстонских глаголов: ma- и da-инфинитив, настоящее время (olevik) и прошедшее (lihtminevik) с примерами и правилами.',
    h1: 'Глаголы эстонского языка: ma-/da-инфинитив, olevik и lihtminevik',
    lead: 'Разбор главных форм эстонского глагола: когда ставится -ma, когда -da, как образуются личные окончания в настоящем времени и суффикс -si- / -i- в прошедшем.',
    ctaHref: '/#ma-da',
    ctaLabel: 'Тренировать ma- и da-инфинитив',
    secondaryHref: '/#lihtminevik',
    secondaryLabel: 'Тренировать lihtminevik',
    rows: [
      ['ma-infinitiiv', 'после глаголов движения и начала', 'hakkama, minema, pidama + -ma', 'Ma pean töötama'],
      ['da-infinitiiv', 'после модальных, чувств и оценки', 'saama, tahtma, meeldima + -da', 'Mulle meeldib lugeda'],
      ['Olevik (Настоящее)', 'сейчас / регулярно', 'основа + -n, -d, -b, -me, -te, -vad', 'Ma räägin eesti keelt'],
      ['Lihtminevik (Прошедшее)', 'завершённое действие в прошлом', '-sin, -sid, -s, -sime, -site, -sid', 'Eile ma lugesin raamatut'],
    ],
    tips: [
      'Словарная форма любого эстонского глагола в словарях даётся через -ma (tegema, minema, tulema).',
      'Отрицание в lihtminevik строится одним словом: ei + основа на -nud (ma ei teinud, ta ei läinud).',
      'Глагол meeldima требует Alaleütlev (-le) для субъекта и часто сочетается с da-инфинитивом.',
    ],
    faq: [
      {
        q: 'Когда в эстонском используется ma-инфинитив, а когда da-инфинитив?',
        a: 'После глаголов движения, намерения и необходимости (minema, tulema, hakkama, pidama) используется -ma, а после tahtma, võima, saama, oskama и bezличных конструкций (on vaja) — -da.',
      },
      {
        q: 'Как легче всего запомнить чередование ступеней (astmevaheldus)?',
        a: 'Учите глагол сразу в трёх формах (ma-инфинитив, da-инфинитив, 1-е лицо настоящего времени) и закрепляйте их на примерах в тренажёре.',
      },
    ],
  },
  {
    slug: 'igapaevased-fraasid',
    title: 'Эстонские разговорные фразы на каждый день — тренажёр',
    shortTitle: 'Разговорные фразы (быт и работа)',
    description:
      'Полезные эстонские фразы с переводом и произношением для магазина, врача, транспорта, работы и общения в Эстонии. Бесплатный онлайн-тренажёр.',
    h1: 'Повседневные фразы на эстонском языке (магазин, врач, работа)',
    lead: 'Живые выражения для ежедневного общения в Таллинне и по всей Эстонии: вежливые просьбы, запись к врачу, покупки и короткие диалоги с проверкой.',
    ctaHref: '/#fraasid',
    ctaLabel: 'Учить фразы в тренажёре',
    secondaryHref: '/#kaardid',
    secondaryLabel: 'Карточки слов с картинками',
    rows: [
      ['Вежливое начало', 'Tere! Kas te saate mind aidata?', 'Здравствуйте! Вы можете мне помочь?', 'повседневное общение'],
      ['В магазине / кафе', 'Palun üks kohv ja arve kaardiga.', 'Один кофе и счёт картой, пожалуйста.', 'покупки и сервис'],
      ['У врача', 'Mul on aeg kinni pandud kella kümneks.', 'У меня назначен приём на 10 часов.', 'поликлиника / аптека'],
      ['На работе', 'Vaatame selle üle homme hommikul.', 'Посмотрим это завтра утром.', 'рабочие диалоги'],
      ['Уточнение', 'Kas te võiksite rääkida natuke aeglasemalt?', 'Не могли бы вы говорить чуть медленнее?', 'адаптация речи'],
    ],
    tips: [
      'Прослушивайте целые фразы и повторяйте их вслух с интонацией вопроса или вежливой просьбы.',
      'Слово Palun делает любую фразу в Эстонии естественной и вежливой как в начале, так и в конце предложения.',
      'Сочетайте заучивание фраз с чтением коротких диалогов в разделе Lugemine.',
    ],
    faq: [
      {
        q: 'Сколько фраз нужно знать для уверенного бытового общения на уровне A2?',
        a: 'Активный запас из 120–150 базовых фраз покрывает большинство ежедневных ситуаций: транспорт, покупки, врач, кафе и базовые вопросы на работе.',
      },
      {
        q: 'Есть ли в тренажёре озвучка и русские переводы?',
        a: 'Да, в веб-тренажёре ee.hara.center карточки слов, диалоги и фразы сопровождаются переводом и тренировкой восприятия.',
      },
    ],
  },
];

export function escapeHtml(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

export function renderGuidePage(guide) {
  const url = `${ORIGIN}/${guide.slug}/`;
  const breadcrumbJsonLd = JSON.stringify({
    '@context': 'https://schema.org',
    '@type': 'BreadcrumbList',
    itemListElement: [
      { '@type': 'ListItem', position: 1, name: 'Eesti keele treener', item: `${ORIGIN}/` },
      { '@type': 'ListItem', position: 2, name: guide.shortTitle, item: url },
    ],
  });
  const faqJsonLd = JSON.stringify({
    '@context': 'https://schema.org',
    '@type': 'FAQPage',
    mainEntity: guide.faq.map((item) => ({
      '@type': 'Question',
      name: item.q,
      acceptedAnswer: { '@type': 'Answer', text: item.a },
    })),
  });
  const otherLinks = GUIDES.filter((g) => g.slug !== guide.slug)
    .map((g) => `<li><a href="/${g.slug}/">${escapeHtml(g.shortTitle)}</a></li>`)
    .join('\n          ');

  return `<!doctype html>
<html lang="ru">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>${escapeHtml(guide.title)}</title>
    <meta name="description" content="${escapeHtml(guide.description)}" />
    <link rel="canonical" href="${url}" />
    <link rel="icon" type="image/svg+xml" href="/favicon.svg" />
    <meta property="og:type" content="article" />
    <meta property="og:url" content="${url}" />
    <meta property="og:title" content="${escapeHtml(guide.title)}" />
    <meta property="og:description" content="${escapeHtml(guide.description)}" />
    <meta property="og:image" content="${ORIGIN}/og-image.png" />
    <meta property="og:locale" content="ru_EE" />
    <meta name="twitter:card" content="summary_large_image" />
    <meta name="twitter:title" content="${escapeHtml(guide.title)}" />
    <meta name="twitter:description" content="${escapeHtml(guide.description)}" />
    <meta name="twitter:image" content="${ORIGIN}/og-image.png" />
    <script type="application/ld+json">${breadcrumbJsonLd.replace(/</g, '\\u003c')}</script>
    <script type="application/ld+json">${faqJsonLd.replace(/</g, '\\u003c')}</script>
    <style>
      :root { color-scheme: light; font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; line-height: 1.6; color: #16202a; background: #f8fafc; }
      body { margin: 0; padding: 24px 16px 48px; }
      .wrap { max-width: 880px; margin: 0 auto; background: #fff; border: 1px solid #e2e8f0; border-radius: 16px; padding: 28px; box-shadow: 0 8px 30px rgba(15, 23, 42, .05); }
      .crumb { font-size: .9rem; color: #475569; margin-bottom: 16px; }
      .crumb a { color: #0f62fe; text-decoration: none; }
      h1 { margin: 0 0 12px; font-size: clamp(1.6rem, 3vw, 2.2rem); line-height: 1.25; }
      .lead { font-size: 1.06rem; color: #334155; margin: 0 0 20px; }
      .actions { display: flex; flex-wrap: wrap; gap: 12px; margin-bottom: 28px; }
      .btn { display: inline-block; padding: 12px 18px; border-radius: 10px; font-weight: 600; text-decoration: none; background: #0f62fe; color: #fff; }
      .btn-alt { background: #eff6ff; color: #0f62fe; border: 1px solid #bfdbfe; }
      table { width: 100%; border-collapse: collapse; margin: 18px 0 26px; font-size: .95rem; }
      th, td { border: 1px solid #e2e8f0; padding: 10px 12px; text-align: left; }
      th { background: #f1f5f9; }
      h2 { margin: 26px 0 10px; font-size: 1.25rem; }
      details { border: 1px solid #e2e8f0; border-radius: 10px; padding: 10px 14px; margin-bottom: 10px; }
      summary { cursor: pointer; font-weight: 600; }
      footer { margin-top: 28px; padding-top: 18px; border-top: 1px solid #e2e8f0; font-size: .95rem; color: #475569; }
      .links { display: flex; flex-wrap: wrap; gap: 14px; list-style: none; padding: 0; }
      .links a { color: #0f62fe; text-decoration: none; }
    </style>
  </head>
  <body>
    <main class="wrap">
      <nav class="crumb" aria-label="Навигация">
        <a href="/">Eesti keele treener</a> / <span>${escapeHtml(guide.shortTitle)}</span>
      </nav>
      <h1>${escapeHtml(guide.h1)}</h1>
      <p class="lead">${escapeHtml(guide.lead)}</p>
      <div class="actions">
        <a class="btn" href="${guide.ctaHref}">${escapeHtml(guide.ctaLabel)}</a>
        <a class="btn btn-alt" href="${guide.secondaryHref}">${escapeHtml(guide.secondaryLabel)}</a>
      </div>

      <h2>Краткий справочник и примеры</h2>
      <table>
        <tbody>
          ${guide.rows
            .map(
              (cols) =>
                `<tr>${cols.map((c) => `<td>${escapeHtml(c)}</td>`).join('')}</tr>`,
            )
            .join('\n          ')}
        </tbody>
      </table>

      <h2>Как быстрее закрепить на практике</h2>
      <ul>
        ${guide.tips.map((t) => `<li>${escapeHtml(t)}</li>`).join('\n        ')}
      </ul>

      <h2>Частые вопросы</h2>
      ${guide.faq
        .map(
          (item) => `<details open>
        <summary>${escapeHtml(item.q)}</summary>
        <p>${escapeHtml(item.a)}</p>
      </details>`,
        )
        .join('\n      ')}

      <footer>
        <p>Другие бесплатные разделы <a href="/">тренажёра эстонского языка (ee.hara.center)</a>:</p>
        <ul class="links">
          ${otherLinks}
        </ul>
      </footer>
    </main>
  </body>
</html>
`;
}

export function generateSeoPages(distDir = DEFAULT_DIST_DIR) {
  if (!fs.existsSync(distDir)) {
    throw new Error(`dist directory not found: ${distDir}`);
  }

  for (const guide of GUIDES) {
    const dir = path.join(distDir, guide.slug);
    fs.mkdirSync(dir, { recursive: true });
    fs.writeFileSync(path.join(dir, 'index.html'), renderGuidePage(guide), 'utf8');
  }

  const sitemapUrls = [`${ORIGIN}/`, ...GUIDES.map((g) => `${ORIGIN}/${g.slug}/`)];
  const sitemapXml = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${sitemapUrls
  .map(
    (loc, idx) => `  <url>
    <loc>${loc}</loc>
    <lastmod>${TODAY}</lastmod>
    <changefreq>${idx === 0 ? 'weekly' : 'monthly'}</changefreq>
    <priority>${idx === 0 ? '1.0' : '0.8'}</priority>
  </url>`,
  )
  .join('\n')}
</urlset>
`;
  fs.writeFileSync(path.join(distDir, 'sitemap.xml'), sitemapXml, 'utf8');

  const robotsTxt = `User-agent: *
Allow: /
Disallow: /api/
Disallow: /mcp
Disallow: /authorize
Disallow: /token
Disallow: /register
Disallow: /revoke

Sitemap: ${ORIGIN}/sitemap.xml
`;
  fs.writeFileSync(path.join(distDir, 'robots.txt'), robotsTxt, 'utf8');

  const llmsTxt = `# Eesti keele treener (ee.hara.center)

> Tasuta eesti keele treener (A1–B2): 14 käänet, ma-/da-infinitiiv, olevik, lihtminevik, sõnakaardid ja tasemeeksami harjutused.

## Juhendid ja harjutused
- [Eesti keele treener](${ORIGIN}/): Interaktiivne treener
${GUIDES.map((g) => `- [${g.shortTitle}](${ORIGIN}/${g.slug}/): ${g.description}`).join('\n')}
`;
  fs.writeFileSync(path.join(distDir, 'llms.txt'), llmsTxt, 'utf8');

  fs.writeFileSync(path.join(distDir, `${INDEXNOW_KEY}.txt`), `${INDEXNOW_KEY}\n`, 'utf8');

  console.log(`Generated ${sitemapUrls.length} URLs in sitemap.xml + ${GUIDES.length} SEO guides + IndexNow key ${INDEXNOW_KEY}.txt`);
  return sitemapUrls.length;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  generateSeoPages(DEFAULT_DIST_DIR);
}
