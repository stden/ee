# Источники слов из диалогов

`2026-10-29-visiting-friends.et.txt` — расшифровка изображения, присланного
пользователем 29 октября 2026 года: знакомство, приглашение в гости и
предложение угощения. Сохранены видимые реплики, имя Mart и выделенная
строка `PAKKUMA PAKKUDA PAKUN offer`. Последний видимый вопрос —
`Mis sa tahad?`; продолжение в источнике отсутствует.

Слова добавлены в `EXERCISES` бэкенда с русскими и английскими переводами:
72 новые самостоятельные записи и 14 выражений. Ещё восемь слов уже
присутствовали в словаре. Регистр и пунктуация не создают новые записи;
грамматические формы (`töötad`, `kooki`, `tuttavaks`) сохранены.
`offer` — английский перевод `pakkuma`, отдельного эстонского упражнения
для него нет. `pakkuma / pakkuda / pakun` добавлено также в таблицу глаголов.

Написание `tutt-uus` сохранено по изображению; словарное написание
[tuttuus](https://sonaveeb.ee/search/unif/dlall/dsall/tuttuus/1/est?uilang=en)
указано в переводе. Значения выражения
[saame tuttavaks](https://sonaveeb.ee/search/lite/dlall/tuttavaks%20saama/1/est?uilang=en)
и глагола [pakkuma](https://sonaveeb.ee/search/unif/dlall/dsall/pakkuma/1/est)
сверены с Sõnaveeb.

Проверка покрытия вызывает только обработчики `/exercises` и `/verbs`
через Actix test service; PostgreSQL и пользовательский прогресс не меняются:

```bash
ctx-wire run cargo test --locked --offline --manifest-path backend/eesti-trainer-backend/Cargo.toml
```
