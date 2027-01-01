<script lang="ts">
  let { hash }: { hash: string } = $props();

  const sections = [
    { href: '#kaardid', label: 'Sõnakaardid', ru: 'Карточки' },
    { href: '#harjutused', label: 'Harjutused', ru: 'Слова из текста' },
    { href: '#verbid', label: 'Verbid', ru: 'Глаголы' },
    { href: '#meeldib', label: 'Meeldib', ru: 'Мне нравится' },
    { href: '#ajavormid', label: 'Ajavormid', ru: 'Времена' },
    { href: '#minevik', label: 'Minevik', ru: 'Прошедшее время' },
    { href: '#lihtminevik', label: 'Lihtminevik', ru: 'Простое прошедшее' },
    { href: '#kodutoo', label: 'Kodutöö', ru: 'Домашнее задание' },
    { href: '#kaanded', label: 'Käänded', ru: 'Падежи' },
    { href: '#le-l-lt', label: '-le, -l, -lt', ru: 'Падежные окончания' },
    { href: '#astmevaheldus', label: 'Astmevaheldus', ru: 'Чередование' },
    { href: '#ma-da', label: 'MA / DA', ru: 'Инфинитивы' },
    { href: '#kirjutamine', label: 'Kirjutamine', ru: 'Письмо' },
    { href: '#varvid', label: 'Värvid', ru: 'Цвета' },
    { href: '#arvud', label: 'Arvud', ru: 'Числа' },
    { href: '#edusammud', label: 'Edusammud', ru: 'Прогресс' },
    { href: '#koik', label: 'Kõik sõnad', ru: 'Все слова' },
    { href: '#fraasid', label: 'Fraasid', ru: 'Фразы' },
    { href: '#b1', label: 'B1', ru: 'Словарь B1' },
    { href: '#sonastik', label: 'Eesti sõnastik', ru: 'Словарь PDF' },
    { href: '#lugemine', label: 'Lugemine', ru: 'Чтение' },
    { href: '#promptid', label: 'Promptid', ru: 'Промпты' },
    { href: '/verb/', label: 'Verbitabel', ru: 'Таблица глаголов' },
  ];

  const current = $derived(sections.some((section) => section.href === hash) ? hash : '#harjutused');
</script>

<label class="mobile-navigation">
  Harjutus · Раздел
  <select onchange={(event) => { window.location.href = event.currentTarget.value; }}>
    {#each sections as section (section.href)}
      <option value={section.href} selected={section.href === current}>{section.label} · {section.ru}</option>
    {/each}
  </select>
</label>

<nav class="desktop-navigation" aria-label="Harjutused">
  {#each sections as section (section.href)}
    <a href={section.href} aria-current={current === section.href ? 'page' : undefined}>{section.label}</a>
  {/each}
</nav>

<style>
  .mobile-navigation { display: none; }

  .desktop-navigation {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px 12px;
  }

  a {
    padding: 4px 0;
    text-underline-offset: 3px;
  }

  a[aria-current='page'] {
    color: #b5340b;
    font-weight: 600;
  }

  @media (max-width: 640px), (pointer: coarse) {
    .desktop-navigation { display: none; }

    .mobile-navigation {
      display: grid;
      gap: 6px;
      text-align: left;
      font-size: 14px;
      line-height: 1.4;
    }

    select {
      box-sizing: border-box;
      min-width: 0;
      width: 100%;
      min-height: 48px;
      padding: 10px 12px;
      border: 1px solid #b9b9b9;
      border-radius: 8px;
      background: #fff;
      color: #111;
      font: inherit;
      font-size: 16px;
    }
  }
</style>
