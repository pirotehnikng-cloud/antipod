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

      // Settings & Account
      "Settings": "Настройки",
      "Keyboard Shortcuts": "Сочетания клавиш",
      "User Settings": "Пользовательские настройки",
      "Workspace Settings": "Настройки рабочей области",
      "Color Theme": "Цветовая тема",
      "Themes": "Темы",
      "Profiles": "Профили",
      "Profile": "Профиль",
      "Account": "Аккаунт",
      "Accounts": "Аккаунты",
      "Sign In": "Войти",
      "Sign Out": "Выйти",
      "Sign in with Google": "Войти через Google",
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
      "Planning": "Планирование",
      "Fast": "Быстрый",
      "Model": "Модель",
      "Models": "Модели",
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
      "Thinking": "Размышление",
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
      "Browser": "Браузер",
      "Screenshot": "Скриншот",
      "Customizations": "Настройки агента",
      "MCP Servers": "MCP-серверы",
      "Manage MCPs": "Управление MCP",
      "Skills": "Навыки (Skills)",
      "Rules": "Правила",
      "Workflows": "Сценарии",
      "Quotas": "Квоты",
      "Quota": "Квота",
      "Usage": "Использование",
      "Rate limit": "Лимит запросов",
      "AI Credits": "AI-кредиты",
      "No results found": "Ничего не найдено",
      "Loading...": "Загрузка..."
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
      [/^(\d+)\s*days?\s+ago$/i, "$1 дн. назад"]
    ];

    function translateStr(raw) {
      if (!raw || typeof raw !== "string") return raw;
      const trimmed = raw.trim();
      if (!trimmed || trimmed.length > 120) return raw;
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
