(function () {
  try {
    if (typeof window === "undefined") return;
    if (window.__antipodRuPatchActive) return;
    window.__antipodRuPatchActive = true;

    const DICT = {
      // Top menu bar & File/Edit/View menus
      "File": "Файл",
      "Edit": "Правка",
      "Selection": "Выделение",
      "View": "Вид",
      "Go": "Переход",
      "Run": "Выполнение",
      "Terminal": "Терминал",
      "Help": "Справка",
      "New File...": "Новый файл...",
      "New Text File": "Новый текстовый файл",
      "New Window": "Новое окно",
      "New Window with Profile": "Новое окно с профилем",
      "Open File...": "Открыть файл...",
      "Open Folder...": "Открыть папку...",
      "Open Workspace from File...": "Открыть рабочую область...",
      "Open Recent": "Открыть недавние",
      "Add Folder to Workspace...": "Добавить папку в рабочую область...",
      "Save": "Сохранить",
      "Save As...": "Сохранить как...",
      "Save All": "Сохранить всё",
      "Auto Save": "Автосохранение",
      "Preferences": "Параметры",
      "Revert File": "Вернуть файл",
      "Close Editor": "Закрыть редактор",
      "Close Folder": "Закрыть папку",
      "Close Window": "Закрыть окно",
      "Exit": "Выход",
      "Undo": "Отменить",
      "Redo": "Повторить",
      "Cut": "Вырезать",
      "Copy": "Копировать",
      "Paste": "Вставить",
      "Find": "Найти",
      "Replace": "Заменить",
      "Find in Files": "Найти в файлах",
      "Replace in Files": "Заменить в файлах",
      "Select All": "Выделить всё",
      "Command Palette...": "Палитра команд...",
      "Open View...": "Открыть представление...",
      "Appearance": "Внешний вид",
      "Editor Layout": "Макет редактора",
      "Word Wrap": "Перенос по словам",
      "Zoom In": "Увеличить",
      "Zoom Out": "Уменьшить",
      "Reset Zoom": "Сбросить масштаб",
      "Full Screen": "Полноэкранный режим",
      "Toggle Terminal": "Переключить терминал",
      "New Terminal": "Новый терминал",
      "Split Terminal": "Разделить терминал",

      // Activity bar, sidebar & panels
      "Explorer": "Проводник",
      "Files": "Файлы",
      "Search": "Поиск",
      "Source Control": "Контроль версий",
      "Run and Debug": "Запуск и отладка",
      "Extensions": "Расширения",
      "Testing": "Тестирование",
      "Problems": "Проблемы",
      "Output": "Вывод",
      "Debug Console": "Консоль отладки",
      "Ports": "Порты",
      "Outline": "Структура",
      "Timeline": "Шкала времени",
      "Open Editors": "Открытые редакторы",
      "No Folder Opened": "Папка не открыта",
      "Open Folder": "Открыть папку",
      "Clone Repository": "Клонировать репозиторий",
      "Open Repository": "Открыть репозиторий",
      "Commit": "Коммит",
      "Sync Changes": "Синхронизировать",
      "Push": "Отправить",
      "Pull": "Получить",
      "Changes": "Изменения",
      "Staged Changes": "Индексированные изменения",
      "Discard Changes": "Отменить изменения",

      // Settings categories & Antigravity Settings UI
      "Settings": "Настройки",
      "Antigravity Settings": "Настройки Antigravity",
      "General": "Общие",
      "Commonly Used": "Часто используемые",
      "Text Editor": "Текстовый редактор",
      "Workbench": "Рабочая среда",
      "Features": "Функции",
      "Application": "Приложение",
      "Security": "Безопасность",
      "Keyboard Shortcuts": "Сочетания клавиш",
      "User Settings": "Пользовательские настройки",
      "Workspace Settings": "Настройки рабочей области",
      "Default": "По умолчанию",
      "Custom": "Свой",
      "Enabled": "Включено",
      "Disabled": "Отключено",
      "On": "Вкл",
      "Off": "Выкл",
      "Always": "Всегда",
      "Never": "Никогда",
      "Ask": "Спрашивать",
      "Auto": "Авто",
      "Manual": "Вручную",
      "Recommended": "Рекомендуется",
      "Experimental": "Экспериментально",
      "Preview": "Предпросмотр",
      "Beta": "Бета",
      "New": "Новое",
      "Color Theme": "Цветовая тема",
      "File Icon Theme": "Тема значков файлов",
      "Themes": "Темы",
      "Language": "Язык",
      "Display Language": "Язык интерфейса",
      "Font Size": "Размер шрифта",
      "Font Family": "Шрифт",
      "Tab Size": "Размер табуляции",
      "Auto Save Delay": "Задержка автосохранения",
      "Cursor": "Курсор",
      "Minimap": "Миникарта",
      "Breadcrumbs": "Навигационная цепочка",
      "Notifications": "Уведомления",
      "Telemetry": "Телеметрия",
      "Privacy": "Конфиденциальность",
      "Updates": "Обновления",
      "Update": "Обновить",
      "Reset": "Сбросить",
      "Reset Settings": "Сбросить настройки",
      "Search settings": "Поиск настроек",
      "Search settings...": "Поиск настроек...",
      "Import": "Импорт",
      "Export": "Экспорт",

      // Antigravity Agent / Tab / Browser / Terminal Policies in Settings
      "Tab": "Автодополнение (Tab)",
      "Autocomplete": "Автодополнение",
      "Terminal Execution": "Выполнение в терминале",
      "Terminal Command Auto Execution": "Автовыполнение команд терминала",
      "Review Policy": "Политика проверки",
      "Always Proceed": "Всегда выполнять",
      "Request Review": "Запрашивать проверку",
      "Agent Driven": "По решению агента",
      "Off (Never Auto-Run)": "Выкл (не запускать автоматически)",
      "Browser Tools": "Инструменты браузера",
      "Browser": "Браузер",
      "Browser Control": "Управление браузером",
      "Allow Browser": "Разрешить браузер",
      "Allowlist": "Белый список",
      "Denylist": "Чёрный список",
      "Knowledge": "База знаний",
      "Memory": "Память",
      "Context": "Контекст",
      "Auto-Continue": "Автопродолжение",
      "Sound Notifications": "Звуковые уведомления",
      "Desktop Notifications": "Уведомления рабочего стола",

      // Account, Plan & Quotas
      "Account": "Аккаунт",
      "Accounts": "Аккаунты",
      "Profiles": "Профили",
      "Profile": "Профиль",
      "Plan": "Тариф",
      "Subscription": "Подписка",
      "Free": "Бесплатный",
      "Pro": "Pro",
      "Team": "Команда",
      "Enterprise": "Корпоративный",
      "Upgrade": "Улучшить тариф",
      "Manage Account": "Управление аккаунтом",
      "Manage Subscription": "Управление подпиской",
      "Sign In": "Войти",
      "Sign Out": "Выйти",
      "Sign in with Google": "Войти через Google",
      "Quotas": "Квоты",
      "Quota": "Квота",
      "Usage": "Использование",
      "Usage & Quotas": "Использование и квоты",
      "Rate limit": "Лимит запросов",
      "Rate Limit": "Лимит запросов",
      "AI Credits": "AI-кредиты",
      "Credits": "Кредиты",
      "Remaining": "Осталось",
      "Used": "Использовано",
      "Unlimited": "Безлимитно",
      "Check for Updates...": "Проверить обновления...",
      "About": "О программе",
      "Reload Window": "Перезагрузить окно",
      "Restart": "Перезапустить",
      "Close": "Закрыть",
      "Cancel": "Отмена",
      "Confirm": "Подтвердить",
      "Continue": "Продолжить",
      "Proceed": "Продолжить",
      "Back": "Назад",
      "Next": "Далее",
      "Done": "Готово",
      "Delete": "Удалить",
      "Remove": "Удалить",
      "Rename": "Переименовать",
      "Refresh": "Обновить",
      "Clear": "Очистить",
      "Open": "Открыть",
      "Edit": "Редактировать",
      "View": "Просмотр",
      "Copy Path": "Копировать путь",
      "Reveal in File Explorer": "Показать в проводнике",

      // Models & Model Picker
      "Model": "Модель",
      "Models": "Модели",
      "Select Model": "Выбрать модель",
      "Choose Model": "Выбор модели",
      "Default Model": "Модель по умолчанию",
      "Model Selection": "Выбор модели",
      "Reasoning": "Рассуждение",
      "Thinking": "Мышление",
      "High": "Высокий",
      "Medium": "Средний",
      "Low": "Низкий",
      "Fast": "Быстрый",
      "Planning": "Планирование",
      "Standard": "Стандартный",
      "Best for complex tasks": "Лучше всего для сложных задач",
      "Fast and efficient": "Быстрая и эффективная",
      "Balanced speed and quality": "Баланс скорости и качества",
      "Deep reasoning": "Глубокое рассуждение",
      "Lightweight": "Лёгкая",
      "Context Window": "Окно контекста",
      "Image": "Изображения",
      "Vision": "Зрение",
      "Tools": "Инструменты",

      // Antigravity Agent, Conversations & Artifacts
      "Agent": "Агент",
      "Agent Manager": "Менеджер агентов",
      "New Conversation": "Новый диалог",
      "New Chat": "Новый чат",
      "Conversation": "Диалог",
      "Conversations": "Диалоги",
      "Recent Conversations": "Недавние диалоги",
      "History": "История",
      "Ask anything": "Спросите что угодно",
      "Ask anything...": "Спросите что угодно...",
      "Type a message...": "Введите сообщение...",
      "Submit": "Отправить",
      "Send": "Отправить",
      "Stop": "Стоп",
      "Stop generating": "Остановить генерацию",
      "Retry": "Повторить",
      "Regenerate": "Сгенерировать заново",
      "Artifacts": "Артефакты",
      "Artifact": "Артефакт",
      "Task": "Задача",
      "Implementation Plan": "План реализации",
      "Walkthrough": "Итоги",
      "Review changes": "Просмотреть изменения",
      "Review": "Обзор",
      "Accept all": "Принять всё",
      "Accept": "Принять",
      "Reject all": "Отклонить всё",
      "Reject": "Отклонить",
      "Allow": "Разрешить",
      "Allow Once": "Разрешить один раз",
      "Always Allow": "Разрешать всегда",
      "Deny": "Запретить",
      "Approve": "Одобрить",
      "Approved": "Одобрено",
      "Rejected": "Отклонено",
      "Waiting for approval": "Ожидание подтверждения",
      "Needs approval": "Требуется подтверждение",
      "Thinking...": "Думаю...",
      "Generating...": "Генерация...",
      "Working...": "Выполняется...",
      "Running...": "Выполняется...",
      "Ran command": "Выполнена команда",
      "Run command": "Выполнить команду",
      "Read file": "Прочитан файл",
      "Edited file": "Изменён файл",
      "Created file": "Создан файл",
      "Deleted file": "Удалён файл",
      "Searched": "Поиск выполнен",
      "Searching...": "Поиск...",
      "Copied": "Скопировано",
      "Screenshot": "Скриншот",
      "Customizations": "Настройки агента",
      "MCP Servers": "MCP-серверы",
      "Manage MCPs": "Управление MCP",
      "Skills": "Навыки (Skills)",
      "Rules": "Правила",
      "Workflows": "Сценарии",
      "No results found": "Ничего не найдено",
      "Loading...": "Загрузка...",

      // Settings sidebar & sections (from screenshots)
      "Voice": "Голос",
      "Permissions": "Разрешения",
      "Environments": "Окружения",
      "SYSTEM": "СИСТЕМА",
      "NOT IN PROJECT": "ВНЕ ПРОЕКТА",
      "Give Feedback": "Оставить отзыв",
      "Shortcuts": "Сочетания клавиш",
      "Navigation": "Навигация",
      "Automations": "Автоматизация",
      "Layout Controls": "Управление макетом",
      "Advanced": "Дополнительно",
      "Advanced Settings": "Расширенные настройки",
      "Learn more.": "Подробнее.",
      "Learn more": "Подробнее",

      // Permissions
      "Control what the agent can access and run without asking for approval.": "Управление доступом и действиями агента без запроса подтверждения.",
      "Configure what the agent can do in local and remote conversations.": "Настройка разрешений агента в локальных и удалённых диалогах.",
      "This computer": "Этот компьютер",
      "Controls the actions the agent can take.": "Управляет действиями, которые может выполнять агент.",
      "Auto needs the terminal sandbox, which isn't available on this host.": "Режим Авто требует песочницы терминала, которая недоступна на этом компьютере.",
      "Remote": "Удалённые",
      "Controls permissions for remote conversations.": "Управляет разрешениями для удалённых диалогов.",

      // Environments
      "Configure remote control, network secrets, environment variables, and runtime settings for your local and remote environments.": "Настройка удалённого управления, сетевых секретов, переменных окружения и параметров среды выполнения.",
      "Remote Control": "Удалённое управление",
      "Enable Remote Control": "Включить удалённое управление",
      "Work with local agents from another device.": "Работа с локальными агентами с другого устройства.",
      "Network secrets": "Сетевые секреты",
      "+ Add secret": "+ Добавить секрет",
      "Never exposed inside your environment. Injected by the proxy only on requests to allowed hosts.": "Никогда не раскрываются внутри окружения. Подставляются прокси только для разрешённых хостов.",
      "No global network secrets saved yet.": "Глобальные сетевые секреты пока не сохранены.",
      "Environment variables": "Переменные окружения",
      "+ Add variable": "+ Добавить переменную",
      "Available directly inside your environment. Code running in the environment can read these values.": "Доступны напрямую внутри окружения. Код в среде выполнения может читать эти значения.",
      "No global environment variables saved yet.": "Глобальные переменные окружения пока не сохранены.",

      // Browser
      "Configure built-in browser, link opening, and browser subagent preferences.": "Настройка встроенного браузера, открытия ссылок и параметров браузерного субагента.",
      "Built-in Browser": "Встроенный браузер",
      "Open links in": "Открывать ссылки в",
      "Choose where links open by default when clicked.": "Выберите, где открывать ссылки по умолчанию при клике.",
      "External Browser": "Внешний браузер",
      "Download location": "Папка загрузок",
      "Folder where files downloaded in the built-in browser are saved.": "Папка для сохранения файлов, скачанных во встроенном браузере.",
      "Change...": "Изменить...",
      "Browsing data": "Данные браузера",
      "Clear history, cookies and site data from the built-in browser, or manage cookies for each site.": "Очистить историю, куки и данные сайтов во встроенном браузере или управлять куками для каждого сайта.",
      "Manage": "Управление",
      "Browser Subagent": "Браузерный субагент",
      "Browser actuation rules": "Правила работы браузера",
      "Configure allowed and denied URLs for the browser subagent. It runs in the built-in browser, so no separate browser install is needed.": "Настройка разрешённых и запрещённых URL для браузерного субагента. Работает во встроенном браузере, отдельная установка не требуется.",

      // Conversations / Plugins
      "Settings for conversations outside of projects.": "Настройки для диалогов вне проектов.",
      "Plugins": "Плагины",
      "The breakdown below shows token usage from customizations like rules, skills, and MCP. If a budget is exceeded, large rules are demoted to path pointers and large customizations are excluded automatically.": "Ниже показано использование токенов настройками (правила, навыки и MCP). При превышении бюджета крупные правила заменяются ссылками, а крупные расширения автоматически исключаются.",

      // Usage
      "Manage your plan, model quota, and credits.": "Управление тарифом, квотой моделей и кредитами.",
      "Upgrade to AI Ultra": "Перейти на AI Ultra",
      "You can upgrade to a Google AI Ultra plan to receive higher rate limits.": "Вы можете перейти на Google AI Ultra для получения более высоких лимитов.",
      "Model Credits": "Кредиты моделей",
      "Enable AI credit overages": "Разрешить AI-кредиты сверх квоты",
      "When toggled on, Antigravity will use your AI credits to fulfill model requests once you're out of model quota. Antigravity will always use your model quota first before using AI credits.": "Если включено, Antigravity будет использовать ваши AI-кредиты после исчерпания основной квоты моделей.",
      "Gemini Models": "Модели Gemini",
      "Claude and GPT models": "Модели Claude и GPT",
      "Weekly Limit Remaining": "Остаток недельного лимита",
      "Five Hour Limit Remaining": "Остаток 5-часового лимита",

      // Models & Orchestrator
      "Configure model selection, orchestrator routing, and API keys.": "Настройка выбора моделей, маршрутизации оркестратора и API-ключей.",
      "Orchestrator Settings": "Настройки оркестратора",
      "Choose the models Orchestrator uses. A larger, smarter orchestrator model with a faster, cheaper executor gives high quality for fewer tokens.": "Выберите модели для оркестратора. Мощная модель-оркестратор и быстрый исполнитель дают высокое качество при меньшем расходе токенов.",
      "Orchestrator Model": "Модель-оркестратор",
      "Plans the work, makes design decisions, and reviews the result. Pick a top-tier model. You can also pick one per conversation from the Orchestrator row in the model menu.": "Планирует работу, принимает архитектурные решения и проверяет результат. Выберите топовую модель.",
      "Executor Model": "Модель-исполнитель",
      "Carries out the plan: searches, edits, builds, and tests. Pick a faster, cheaper model.": "Выполняет план: ищет, редактирует, собирает и тестирует. Выберите более быструю и дешёвую модель.",
      "API Keys": "API-ключи",
      "Gemini API Key": "API-ключ Gemini",
      "Enter API key": "Введите API-ключ",
      "your Google AI Studio key": "ваш ключ Google AI Studio",

      // Notifications
      "Manage your notification preferences.": "Управление параметрами уведомлений.",
      "Enable notifications for agent": "Включить уведомления агента",
      "Show system notifications when your action is needed or the agent finishes.": "Показывать системные уведомления, когда требуется ваше действие или агент завершил работу.",
      "Sound": "Звук",
      "Enable sounds for agent": "Включить звуки агента",
      "Play a sound when your action is needed or the agent finishes.": "Воспроизводить звук, когда требуется ваше действие или агент завершил работу.",
      "Volume": "Громкость",
      "Set the volume of agent sounds.": "Настройка громкости звуков агента.",
      "How loud Antigravity's voice is.": "Громкость голоса Antigravity.",
      "Notification settings": "Настройки уведомлений",
      "To modify notification settings, open your operating system's system preferences.": "Чтобы изменить параметры уведомлений, откройте системные настройки ОС.",
      "Open System Preferences": "Открыть системные настройки",

      // Shortcuts
      "Keyboard shortcuts for quick navigation and control.": "Горячие клавиши для быстрой навигации и управления.",
      "Search shortcuts...": "Поиск сочетаний клавиш...",
      "Focus Input": "Фокус на ввод",
      "Submit Prompt (Alternate to Enter)": "Отправить запрос (альтернатива Enter)",
      "Enter always submits. This adds a second shortcut.": "Enter всегда отправляет. Это добавляет второе сочетание.",
      "Jump to Previous Prompt": "К предыдущему запросу",
      "Jump to Next Prompt": "К следующему запросу",
      "Cancel Generation": "Отменить генерацию",
      "Toggle Model Selector": "Переключить выбор модели",
      "Toggle Project Selector": "Переключить выбор проекта",
      "Toggle Environment Selector": "Переключить выбор окружения",
      "Toggle Voice Recording": "Переключить запись голоса",
      "Mute Voice Mic": "Выключить микрофон",
      "Mute Voice Speaker": "Выключить звук голоса",
      "Find in Conversation": "Найти в диалоге",
      "Find in Pane": "Найти в панели",
      "Add to Chat/Quote": "Добавить в чат / цитату",
      "Comment on Selection": "Комментарий к выделению",
      "Side Question Selection": "Побочный вопрос по выделению",
      "Split Conversation Horizontally": "Разделить диалог по горизонтали",
      "Split Conversation Vertically": "Разделить диалог по вертикали",
      "Pin / Unpin Conversation": "Закрепить / открепить диалог",
      "Archive This Conversation": "Архивировать диалог",
      "Toggle Sidebar": "Переключить боковую панель",
      "Toggle Side Panel": "Переключить правую панель",
      "Toggle Maximize Side Panel": "Развернуть правую панель",
      "Toggle Overview Panel": "Переключить панель обзора",
      "New Terminal Tab": "Новая вкладка терминала",
      "Terminal: Add to Chat": "Терминал: добавить в чат",
      "Terminal: Select All": "Терминал: выделить всё",
      "Open Conversation Picker": "Открыть выбор диалога",
      "Open File Search": "Открыть поиск файлов",
      "Open Command Palette": "Открыть палитру команд",
      "Close Tab": "Закрыть вкладку",
      "Go Back": "Назад",
      "Go Forward": "Вперёд",
      "New Tab": "Новая вкладка",
      "Reopen Closed Tab": "Восстановить закрытую вкладку",
      "Select Previous Conversation": "Выбрать предыдущий диалог",
      "Select Next Conversation": "Выбрать следующий диалог",
      "Move Conversation Up": "Переместить диалог вверх",
      "Move Conversation Down": "Переместить диалог вниз",
      "Previous Side Panel Tab": "Предыдущая вкладка боковой панели",
      "Next Side Panel Tab": "Следующая вкладка боковой панели",
      "Open Keyboard Shortcuts": "Открыть сочетания клавиш",
      "Open Settings": "Открыть настройки",

      // Voice
      "Configure voice mode and speech dictation preferences.": "Настройка голосового режима и диктовки.",
      "Voice mode": "Голосовой режим",
      "The voice used in Voice mode. Powered by Gemini Live.": "Голос для голосового режима (работает на Gemini Live).",
      "Not set": "Не выбран",
      "Change": "Изменить",
      "Microphone": "Микрофон",
      "Input device for voice mode and dictation.": "Устройство ввода для голосового режима и диктовки.",
      "System default": "Системный по умолчанию",

      // General
      "Configure your interface layout, chat input, application behavior, and workspace defaults.": "Настройка макета интерфейса, поля ввода, поведения приложения и параметров по умолчанию.",
      "Interface Layout": "Макет интерфейса",
      "Knowledge Work": "Работа со знаниями",
      "Simplified interface for research, writing, and everyday tasks.": "Упрощённый интерфейс для исследований, текстов и повседневных задач.",
      "Software Engineering": "Разработка ПО",
      "Full interface for coding, developer tools, and managing agents.": "Полный интерфейс для кода, инструментов разработчика и управления агентами.",
      "Input Box": "Поле ввода",
      "Queued messages": "Очередь сообщений",
      "Configure when follow-up messages are sent.": "Настройка момента отправки последующих сообщений.",
      "Queue": "В очередь",
      "Send Immediately": "Отправлять сразу",
      "Send message": "Отправка сообщения",
      "Choose which key sends a message in the chat composer.": "Выберите клавишу для отправки сообщения в чате.",
      "Prevent sleep": "Запретить спящий режим",
      "Prevent the computer from sleeping while the app is running.": "Не давать компьютеру засыпать во время работы приложения.",
      "Keep in menu bar": "Держать в трее",
      "Keep the app accessible from the menu bar and running in the background when all windows are closed.": "Оставлять приложение в трее и в фоне при закрытии всех окон.",
      "Automatic check for updates": "Автопроверка обновлений",
      "Automatically prompt you to restart the app when a new update is available. When disabled, you can check for updates manually from the app menu.": "Автоматически предлагать перезапуск при выходе новой версии.",
      "Version": "Версия",
      "App version": "Версия приложения",

      // Appearance
      "Configure the agent's visual theme and display preferences.": "Настройка визуальной темы и отображения агента.",
      "Chat": "Чат",
      "Conversation steps": "Шаги диалога",
      "Choose how much detail is shown during a conversation.": "Выберите уровень детализации шагов в диалоге.",
      "Verbose": "Подробно",
      "Theme": "Тема",
      "Contrast": "Контраст",
      "Strong": "Высокий",
      "Font": "Шрифт",
      "Font size": "Размер шрифта",
      "Seasonal touches": "Сезонное оформление",
      "Small holiday details through Jan 1": "Небольшие праздничные детали до 1 января",
      "Dark Theme": "Тёмная тема",
      "Preset": "Предустановка",
      "Default Dark": "Стандартная тёмная",
      "Background": "Фон",
      "Foreground": "Текст",
      "Accent": "Акцент",
      "Code Preview": "Предпросмотр кода",

      // Home screen & composer
      "Build me a web app": "Создай веб-приложение",
      "Add a Gemini feature to my app": "Добавь функцию Gemini в приложение",
      "Bring over my setup from other Agentic Developer Tools": "Перенеси настройки из других AI-инструментов",
      "This Computer": "Этот компьютер",
      "No Project": "Без проекта",
      "Ask anything, @ to mention, / for actions": "Спросите что угодно, @ для упоминания, / для действий",

      // Appearance (extra)
      "Conversation Width": "Ширина диалога",
      "Wide": "Широкая",
      "Narrow": "Узкая",
      "Accessibility": "Специальные возможности",

      // Sidebar filter/sort menu & Automations
      "Group By": "Группировка",
      "Sort By": "Сортировка",
      "Status": "Статус",
      "Project": "Проект",
      "None": "Нет",
      "Last Activity": "Последняя активность",
      "Conversation": "Диалог",
      "Archived Only": "Только архивные",
      "Subtitles": "Подзаголовки",
      "Full Response": "Полный ответ",
      "Show Plugins": "Показывать плагины",
      "Create with Prompt": "Создать по промпту",
      "No automations yet": "Автоматизаций пока нет",
      "+ Add automation": "+ Добавить автоматизацию"
    };

    const REGEX_RULES = [
      [/^Thought for (.+)$/i, "Размышлял $1"],
      [/^(\d+)\s+files?\s+changed$/i, "Изменено файлов: $1"],
      [/^(\d+)\s+problems?$/i, "Проблем: $1"],
      [/^(\d+)\s+results?$/i, "Результатов: $1"],
      [/^Step\s+(\d+)\s+of\s+(\d+)$/i, "Шаг $1 из $2"],
      [/^(\d+)\s*seconds?\s+ago$/i, "$1 сек. назад"],
      [/^(\d+)\s*minutes?\s+ago$/i, "$1 мин. назад"],
      [/^(\d+)\s*hours?\s+ago$/i, "$1 ч. назад"],
      [/^(\d+)\s*days?\s+ago$/i, "$1 дн. назад"],
      [/^Resets in (.+)$/i, "Сброс через $1"],
      [/^(.+?)\s*\(High\)$/i, "$1 (Высокий)"],
      [/^(.+?)\s*\(Medium\)$/i, "$1 (Средний)"],
      [/^(.+?)\s*\(Low\)$/i, "$1 (Низкий)"],
      [/^(.+?)\s*\(Thinking\)$/i, "$1 (Мышление)"],
      [/^(.+?)\s*\(Fast\)$/i, "$1 (Быстрый)"],
      [/^(.+?)\s*\(Recommended\)$/i, "$1 (Рекомендуется)"],
      [/^(.+?)\s*\(Preview\)$/i, "$1 (Предпросмотр)"],
      [/^(.+?)\s*\(New\)$/i, "$1 (Новое)"],
      [/^Edited\s+(.+)$/i, "Изменён: $1"],
      [/^Created\s+(.+)$/i, "Создан: $1"],
      [/^Viewed\s+(.+)$/i, "Просмотрен: $1"],
      [/^Deleted\s+(.+)$/i, "Удалён: $1"],
      [/^Analyzed\s+(.+)$/i, "Проанализирован: $1"],
      [/^Show\s+(\d+)\s+breakdowns?$/i, "Показать детализацию ($1)"],
      [/^Your plan:\s*(.+)$/i, "Ваш тариф: $1"],
      [/^You have used some of your weekly limit, it will fully refresh in (.+)\.$/i, "Часть недельного лимита использована, полное обновление через $1."],
      [/^You have used some of your 5-hour limit, it will fully refresh in (.+)\.$/i, "Часть 5-часового лимита использована, полное обновление через $1."],
      [/^(.+?)\s+High$/i, "$1 Высокий"],
      [/^(.+?)\s+Medium$/i, "$1 Средний"],
      [/^(.+?)\s+Low$/i, "$1 Низкий"],
      [/^Hey\s+(.+?),\s*what should we build today\?$/i, "Привет, $1! Что создадим сегодня?"],
      [/^Good to see you,\s*(.+?)\.\s*What's next\?$/i, "Рады видеть, $1! Что дальше?"]
    ];

    function translateStr(raw) {
      if (!raw || typeof raw !== "string") return raw;
      const trimmed = raw.trim();
      if (!trimmed || trimmed.length > 400) return raw;
      const exact = DICT[trimmed];
      if (exact) return raw.replace(trimmed, exact);
      for (let i = 0; i < REGEX_RULES.length; i++) {
        const [re, rep] = REGEX_RULES[i];
        if (re.test(trimmed)) {
          return raw.replace(trimmed, trimmed.replace(re, rep));
        }
      }
      return raw;
    }

    const ATTRS = ["placeholder", "title", "aria-label", "data-tooltip"];

    function translateElementAttrs(el) {
      if (!el || !el.getAttribute) return;
      for (let i = 0; i < ATTRS.length; i++) {
        const attr = ATTRS[i];
        const val = el.getAttribute(attr);
        if (val) {
          const next = translateStr(val);
          if (next !== val) el.setAttribute(attr, next);
        }
      }
      if (el.tagName === "INPUT" && (el.type === "button" || el.type === "submit") && el.value) {
        const nextVal = translateStr(el.value);
        if (nextVal !== el.value) el.value = nextVal;
      }
    }

    function walk(root) {
      if (!root) return;
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, null);
      let node;
      while ((node = walker.nextNode())) {
        if (node.nodeType === Node.ELEMENT_NODE) {
          const tag = node.tagName;
          if (tag === "SCRIPT" || tag === "STYLE" || tag === "CODE" || tag === "PRE") continue;
          if (node.closest && node.closest(".monaco-editor")) continue;
          translateElementAttrs(node);
          if (node.shadowRoot) {
            walk(node.shadowRoot);
          }
        } else if (node.nodeType === Node.TEXT_NODE) {
          const parent = node.parentElement;
          if (!parent) continue;
          const tag = parent.tagName;
          if (tag === "SCRIPT" || tag === "STYLE" || tag === "CODE" || tag === "PRE" || tag === "TEXTAREA" || tag === "INPUT") continue;
          if (parent.closest && parent.closest(".monaco-editor, code, pre, [contenteditable='true']")) continue;
          const next = translateStr(node.nodeValue);
          if (next !== node.nodeValue) {
            node.nodeValue = next;
          }
        }
      }
    }

    let scheduled = false;
    function scheduleWalk() {
      if (scheduled) return;
      scheduled = true;
      requestAnimationFrame(() => {
        scheduled = false;
        if (document.body) walk(document.body);
      });
    }

    const start = () => {
      if (!document.body) {
        setTimeout(start, 250);
        return;
      }
      walk(document.body);
      const obs = new MutationObserver(scheduleWalk);
      obs.observe(document.body, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: ATTRS
      });
    };

    if (document.readyState === "loading") {
      window.addEventListener("DOMContentLoaded", start);
    } else {
      start();
    }
  } catch (_) {}
})();
