# Changelog

Все заметные изменения в **AntiPod** документируются в этом файле.
Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.1.0/), нумерация версий — [SemVer](https://semver.org/lang/ru/).

---

## [v2.3.2] — 2026-12-23

### Исправлено и улучшено
- **Мгновенное применение патча RU:** убран блокирующий запуск `Antigravity.exe --install-extension`, из-за которого при нажатии «Применить патч RU» открывалось лишнее окно Antigravity и интерфейс AntiPod ждал его закрытия.
- **Перевод стартового экрана и поля ввода:** добавлены фразы `Hey <name>, what should we build today?`, `Build me a web app`, `Add a Gemini feature to my app`, `Bring over my setup from other Agentic Developer Tools`, `This Computer`, `No Project`, `Ask anything, @ to mention, / for actions`.

---

## [v2.3.1] — 2026-12-23

### Изменено
- **Полный перевод всех разделов настроек Antigravity (`ru_patch.js`):** добавлено 150+ строк и динамических правил для всех экранов настроек — `Общие`, `Внешний вид`, `Голос`, `Сочетания клавиш`, `Уведомления`, `Модели` (включая оркестратор/исполнитель и уровни моделей), `Использование` (лимиты 5ч / неделя), `Разрешения`, `Браузер`, `Окружения` и `Плагины`.

---

## [v2.3.0] — 2026-12-23

### Добавлено и улучшено
- **Полная русификация настроек, моделей и квот:** при нажатии **Применить патч RU** AntiPod теперь автоматически устанавливает официальный языковой пакет `ms-ceintl.vscode-language-pack-ru` (переводящий все стандартные настройки и меню VS Code/IDE), а [ru_patch.js](crates/antipod-core/src/ru_patch.js) расширен словарём настроек Antigravity, моделей (`(High)`, `(Medium)`, `(Low)`, `(Thinking)`, `(Fast)`), квот, политик терминала и лимитов до 400 символов.

---

## [v2.2.0] — 2026-12-23

### Изменено
- **Полноценная русификация Antigravity IDE (`ru_patch.js`):** словарь расширен до 180+ ключевых фраз (верхнее меню, проводник, Git, настройки, все панели и статусы агента Antigravity), добавлены регулярные выражения для динамических счётчиков (`Thought for ...`, `N files changed`, `Step X of Y`, `N min ago`), перевод атрибутов (`placeholder`, `title`, `aria-label`, `data-tooltip`) и поддержка Shadow DOM.

---

## [v2.1.1] — 2026-12-23

### Исправлено
- **Патч русификации Antigravity IDE (`app.asar`):** добавлен нативный парсер и патчер `resources/app.asar` на чистом Rust (с обновлением SHA-256 `integrity`, смещений и автоматическим бэкапом `app.asar.antipod.bak`), так как в Windows-сборках Antigravity файлы интерфейса упакованы в `app.asar`, а не лежат в открытой папке `out/`.

---

## [v2.1.0] — 2026-12-23

### Добавлено
- **Выбор вида главного окна (3 обложки):** переключатель в шапке между **Сетка** (карточки), **Сайдбар** (боковое меню вкладок без прокрутки) и **Таблица** (компактный список с быстрым фильтром).
- **Скрипт очистки хвостов сторонних расширений:** добавлен [cleanup-crossmem.ps1](scripts/cleanup-crossmem.ps1) для удаления `crossmem` и `antigravity-features-v2`, остановки их фоновых `node.exe` процессов и очистки `mcp_config.json` (не затрагивая `antipod-memory`).

---

## [v2.0.0] — 2026-12-23

### Добавлено
- **Поиск по чатам всех профилей (SQLite FTS5):** встроенная база `antipod_memory.db` индексирует диалоги и артефакты (`brain/*/task.md`, `implementation_plan.md`, `walkthrough.md`) по всем профилям в `AntiPodProfiles/`, с мгновенным поиском и переходом к нужному окну.
- **Встроенный MCP-сервер памяти (`antipod-memory`):** лёгкий stdio JSON-RPC MCP-сервер на Rust (`antipod mcp-memory` / `AntiPod.exe --mcp-memory`), который автоматически прописывается в `mcp_config.json` каждого профиля и даёт агентам во всех аккаунтах инструменты `memory_search`, `memory_save`, `memory_list`, `memory_delete`.
- **«Эстафета аккаунтов» (Handoff):** кнопка на карточке профиля собирает конспект последнего диалога и карточек памяти (с опциональным сжатием через бесплатный Gemini API, `0%` квоты IDE) для мгновенного переноса контекста в другой аккаунт.
- **Опциональный патч-русификатор Antigravity IDE:** обратимый патч `workbench.desktop.main.js` (с резервной копией `.antipod.bak` и кнопкой отката) + настройка `locale.json` (`ru`) для перевода интерфейса и панелей Antigravity IDE.

---

## [v1.6.1] — 2026-12-21

### Исправлено
- Редактирование профиля (**Ред.**): при сохранении и переименовании теперь обновляется существующий профиль (вместе с переименованием папки в `AntiPodProfiles/`), а не создаётся дубликат. Добавлены кнопка **Отмена** и явный режим редактирования в форме.

---

## [v1.6.0] — 2026-12-21

### Добавлено
- **Импорт системного аккаунта («Импорт из системы»):** перенос уже установленного в системе основного аккаунта Antigravity (`%APPDATA%\Antigravity`, `~/.gemini` и `~/.antigravity/extensions`) в изолированный профиль AntiPod в 1 клик с автоматическим пропуском тяжёлых кэшей и lock-файлов.

---

## [v1.5.1] — 2026-12-21

### Исправлено
- Добавлен автоматический проброс папок `.crossmem` и `.antigravity-features-v2` из основного профиля Windows внутрь изолированного `home` каждого профиля через NTFS junction (по аналогии с `.ssh`), что устраняет ошибку `CrossMem Self-Diagnostics` при запуске через AntiPod.

---

## [v1.5.0] — 2026-12-02

### Добавлено
- **Индивидуальный антидетект-браузер на профиль:** в настройках каждого профиля можно выбрать отдельный провайдер (или использовать глобальный по умолчанию).
- **Универсальная поддержка антидетект-браузеров (Local API):** добавлена интеграция с **MostLogin**, **AdsPower**, **Dolphin{anty}**, **Octo Browser**, **GoLogin**, **BitBrowser**, **Undetectable**, **Linken Sphere** и **Multilogin** (с автоподстановкой портов и маршрутизацией OAuth через CDP).
- **Кнопка «Фокус» на карточке профиля:** мгновенно разворачивает (если свёрнуто) и переводит на передний план окно выбранного запущенного профиля через Win32 API.
- **Подменю в системном трее:** для активных профилей доступны действия **«Переключиться к окну»** и **«Остановить»**.
- **Пакетная панель действий:** кнопки **Запустить все**, **Остановить все** и **Тест всех прокси** с отображением статуса прокси (IP, страна, пинг или ошибка) прямо на карточках.
- **Очистка кэша профиля («Кэш»):** удаление временных папок Chromium/Electron (`Cache`, `Code Cache`, `GPUCache`, `DawnCache`, `CachedData`, `logs`, `Crashpad`) без потери авторизации и куки.
- **Дублирование профиля («Копия»):** быстрое клонирование настроек существующего профиля в форму.
- **Экспорт и импорт конфигурации:** сохранение и восстановление `profiles.toml` через системный диалог выбора файла.
- **Проверка обновлений:** кнопка **Обновления** на панели инструментов и в окне «О программе» (через GitHub Releases API).
- **Журнал событий:** сворачиваемая панель внизу интерфейса с историей запусков, остановок, проверок прокси и перехватов OAuth.

### Изменено
- Версия в окне «О программе» (`ⓘ`) теперь подтягивается динамически через `getVersion()`.
- Обновлены [README.md](README.md) и [README.en.md](README.en.md) с подробными раскрывающимися разделами по настройке и обновлению портативной сборки.

### Исправлено
- Гарантирована видимость значка в системном трее Windows (`app.manage(tray)`, `set_visible(true)`, fallback-иконка из `assets/icon.png`) и восстановление свёрнутого окна через `unminimize()`.
- Исправлено несовпадение версий `@tauri-apps/api` и `tauri` в workflow сборки релиза.

---

## [v1.3.4] — 2026-11-29

### Исправлено
- Улучшена подготовка изолированных директорий пользователя (`Desktop`, `Documents`, `Downloads`) при запуске профилей в [launcher.rs](crates/antipod-core/src/launcher.rs).
- Обновлена вёрстка и адаптивность интерфейса GUI (`App.tsx`, `styles.css`).
- Обновлён pipeline релиза в `.github/workflows/release.yml`.

---

## [v1.3.3] — 2026-11-28

### Добавлено
- Окно «О программе» (`ⓘ`) с информацией о версии, лицензии и ссылкой на GitHub.
- Обновлённая документация и англоязычный [README.en.md](README.en.md).

### Исправлено
- Адаптивная вёрстка карточек для длинных имён и email-адресов.

---

## [v1.3.2] — 2026-11-27

### Добавлено
- Портативный режим через `portable.flag` рядом с `AntiPod.exe`.
- Скриншоты и оформление [README.md](README.md) и [README.en.md](README.en.md).

---

## [v1.3.0] — [v1.3.1] — 2026-11-27

### Добавлено
- Нативная интеграция с **MostLogin Local API** (`getProfiles`, `openBrowser`, `closeProfiles`).
- Автоматический перехват OAuth-ссылок из Antigravity IDE в буфер обмена и открытое окно браузера через CDP (`/json/new`).
- Выбор стороннего `.exe` браузера и автопоиск установленных браузеров (`Chrome → Edge → Brave → Firefox`).

---

## [v1.1.0] — [v1.2.0] — 2026-11-27

### Добавлено
- Встроенный локальный прокси-мост (`HTTP` / `HTTPS` / `SOCKS5` с авторизацией) и защита от утечек DNS.
- Кнопка **Тест прокси** с проверкой внешнего IP, страны, города и пинга.
- Работа в системном трее Windows и автозапуск с `--minimized`.

---

## [v1.0.0] — [v1.0.2] — 2026-11-27

### Добавлено
- Первый релиз **AntiPod** на Rust + Tauri v2 (`antipod-core`, `antipod-cli`, `antipod-gui`).
- Полная изоляция профилей Google Antigravity (`IDE` и `Standalone App`), цветовая маркировка заголовка, автоматический `git worktree`, мониторинг ОЗУ и управление деревом процессов через Windows Job Objects.

[v2.3.2]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.3.2
[v2.3.1]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.3.1
[v2.3.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.3.0
[v2.2.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.2.0
[v2.1.1]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.1.1
[v2.1.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.1.0
[v2.0.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v2.0.0
[v1.6.1]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.6.1
[v1.6.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.6.0
[v1.5.1]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.5.1
[v1.5.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.5.0
[v1.3.4]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.3.4
[v1.3.3]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.3.3
[v1.3.2]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.3.2
[v1.3.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.3.0
[v1.1.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.1.0
[v1.0.0]: https://github.com/pirotehnikng-cloud/antipod/releases/tag/v1.0.0
