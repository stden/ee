# language: ru
Функция: Статические SEO-гайды, sitemap, llms.txt и IndexNow для ee.hara.center
  После сборки в dist/ опубликованы 4 статические SEO-страницы с каноническими ссылками, разметкой и глубокими якорями в тренажёр, а также sitemap.xml, robots.txt, llms.txt и ключ IndexNow.

  Сценарий: Статические гайды содержат canonical, OG/Twitter, JSON-LD и глубокие ссылки в тренажёр
    Дано прочитана директория сборки dist тренажёра ee.hara.center
    Тогда каждый SEO-гайд имеет canonical, OG/Twitter, JSON-LD FAQPage и BreadcrumbList и ссылку в тренажёр:
      | slug                | anchor    |
      | 14-kaanet           | #kaanded  |
      | a2-b1-eksam         | #b1       |
      | tegusona-vormid     | #ma-da    |
      | igapaevased-fraasid | #fraasid  |

  Сценарий: Sitemap, robots.txt, llms.txt, IndexNow и fallback-ссылки в index.html согласованы
    Дано прочитана директория сборки dist тренажёра ee.hara.center
    Тогда в файле "sitemap.xml" из dist содержатся все 5 канонических URL гайдов и главной страницы
    И в файле "robots.txt" из dist указан "Sitemap: https://ee.hara.center/sitemap.xml"
    И в файле "llms.txt" из dist перечислены все 4 гайда
    И файл ключа IndexNow "be512705131169ad31aeaf055e6990f8.txt" из dist содержит 32-символьный ключ
    И исходный index.html содержит ссылки на все 4 гайда внутри контейнера приложения
