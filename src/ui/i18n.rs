use std::sync::atomic::{AtomicU8, Ordering};

static UI_LANGUAGE: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiLanguage {
    English,
    Russian,
}

impl UiLanguage {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code {
            "ru" => Self::Russian,
            _ => Self::English,
        }
    }
}

pub(crate) fn set_ui_language(language: UiLanguage) {
    UI_LANGUAGE.store(u8::from(language == UiLanguage::Russian), Ordering::Relaxed);
}

pub(crate) fn tr(russian: &'static str) -> &'static str {
    if UI_LANGUAGE.load(Ordering::Relaxed) == 1 {
        return russian;
    }
    match russian {
        "Sticky" => "Sticky",
        "Твои идеи. Всегда рядом." => "Your ideas. Always within reach.",
        "⌕  Поиск…" => "⌕  Search…",
        "ПРОСТРАНСТВО ДЛЯ ИДЕЙ" => "A SPACE FOR IDEAS",
        "Идеи" => "Ideas",
        "Заметки" => "Notes",
        "Рисунки" => "Drawings",
        "Собирай заметки\nв одном месте" => "Keep your notes\ntogether",
        "Рисуй то,\nчто сложно сказать" => "Draw what is\ndifficult to say",
        "Дай идеям\nпространство расти" => "Give ideas room\nto grow",
        "Разложи мысли по стикерам, соединяй их и двигай по свободной доске." => {
            "Arrange thoughts on notes, connect them, and move them around the board."
        }
        "Быстрые наброски и линии от руки — прямо рядом с твоими заметками." => {
            "Quick sketches and freehand lines, right next to your notes."
        }
        "Свободный холст для заметок, фотографий, набросков и планов — без папок и лишних шагов." => {
            "A freeform canvas for notes, photos, sketches, and plans — without folders or extra steps."
        }
        "Интерактивные доски" => "Interactive boards",
        "Связи" => "Connections",
        "Совместная работа" => "Collaboration",
        "Тёмная тема" => "Dark theme",
        "Светлая тема" => "Light theme",
        "Размытие и преломление" => "Blur and refraction",
        "Пустая доска" => "Empty board",
        "Подробнее" => "More",
        "Только что" => "Just now",
        "мин. назад" => "min ago",
        "Сегодня" => "Today",
        "Вчера" => "Yesterday",
        "Подключиться к Sticky" => "Connect to Sticky",
        "Общее пространство" => "Shared space",
        "Введите пароль сессии, установленный на другом компьютере." => {
            "Enter the session password set on the other computer."
        }
        "Пароль сессии" => "Session password",
        "Введите пароль комнаты, установленный её создателем." => {
            "Enter the room password set by its host."
        }
        "Название комнаты должно быть от 1 до 60 символов." => {
            "Room name must be between 1 and 60 characters."
        }
        "Пароль комнаты должен содержать не менее 8 символов." => {
            "Room password must contain at least 8 characters."
        }
        "Сначала выбери проект для комнаты." => {
            "Choose a project for the room first."
        }
        "Выбранный проект больше недоступен." => {
            "The selected project is no longer available."
        }
        "Не удалось защитить комнату" => "Couldn't secure the room",
        "Не удалось создать комнату" => "Couldn't create the room",
        "Создать комнату" => "Create room",
        "Поделитесь доской" => "Share a board",
        "Создайте защищённую комнату для совместной работы." => {
            "Create a password-protected room to work together."
        }
        "Сначала создайте проект, чтобы открыть его в комнате." => {
            "Create a project before sharing it in a room."
        }
        "Выберите проект" => "Choose a project",
        "Название комнаты" => "Room name",
        "Например, Редизайн приложения" => "For example, App redesign",
        "Участники увидят только выбранную доску." => {
            "Participants will only see the selected board."
        }
        "Открываем доступ к доске…" => "Opening board access…",
        "Для подключения нужен пароль комнаты." => {
            "The room password is required to connect."
        }
        "Все доски" => "All boards",
        "Пока что здесь пусто" => "Nothing here yet",
        "Создайте свою первую доску, чтобы начать собирать и организовывать идеи." => {
            "Create your first board to start collecting and organizing ideas."
        }
        "Быстрый доступ" => "Quick access",
        "Создать доску" => "Create board",
        "Открыть проект" => "Open project",
        "Найденные комнаты" => "Rooms found",
        "Ищем устройства в локальной сети…" => {
            "Searching for devices on the local network…"
        }
        "Или укажи адрес комнаты" => "Or enter a room address",
        "О Sticky" => "About Sticky",
        "Пространство для идей, заметок и планов." => {
            "A space for ideas, notes, and plans."
        }
        "Локальное хранение" => "Local storage",
        "Ваши данные хранятся на этом устройстве." => {
            "Your data is stored on this device."
        }
        "Содержимое доски синхронизируется с компьютером хоста." => {
            "The board contents are synced with the host computer."
        }
        "Подключиться" => "Connect",
        "Редактор заметки" => "Note editor",
        "Главная" => "Home",
        "Избранное" => "Favorites",
        "Недавние" => "Recent",
        "История" => "History",
        "МОИ ПРОЕКТЫ" => "MY PROJECTS",
        "Создать проект" => "Create project",
        "Твои проекты" => "Your projects",
        "Локальные доски для заметок, рисунков и совместной работы." => {
            "Local boards for notes, drawings, and collaboration."
        }
        "Открыть проекты" => "Open projects",
        "ДЕЙСТВИЯ" => "ACTIONS",
        "В Terminal стикеры квадратные; сохранённая форма появится в Minimalist." => {
            "Stickers are square in Terminal; their saved shape appears in Minimalist."
        }
        "ПРОЕКТ" => "PROJECT",
        "ОБНОВЛЁН" => "UPDATED",
        "ЗАМЕТКИ" => "NOTES",
        "Совпадений не найдено" => "No matches found",
        "Избранных проектов пока нет" => "No favorite projects yet",
        "Недавних проектов пока нет" => "No recent projects yet",
        "Создайте проект или откройте доску, чтобы начать." => {
            "Create a project or open a board to get started."
        }
        "Добро пожаловать в Sticky" => "Welcome to Sticky",
        "С возвращением" => "Welcome back",
        "Новая доска" => "New board",
        "Открыть" => "Open",
        "Открыта" => "Opened",
        "Создана" => "Created",
        "доска" => "board",
        "доски" => "boards",
        "досок" => "boards",
        "Продолжайте с того места, где остановились." => {
            "Pick up where you left off."
        }
        "Начните с первой доски" => "Start with your first board",
        "Создайте доску и соберите на ней заметки, планы и наброски." => {
            "Create a board to bring together notes, plans, and sketches."
        }
        "Нажми на заметку или слой, чтобы изменить его свойства." => {
            "Select a note or layer to edit its properties."
        }
        "Создать первую доску" => "Create your first board",
        "Ваши доски" => "Your boards",
        "Измените поисковый запрос и попробуйте ещё раз." => {
            "Change your search and try again."
        }
        "Отключиться от проекта" => "Disconnect from project",
        "Сменить тему" => "Switch theme",
        "Настройки" => "Settings",
        "Сведения о проекте" => "Project details",
        "Основная идея или задача" => "Main idea or task",
        "Опишите основную идею или задачу проекта" => {
            "Describe the project's main idea or task"
        }
        "Описание проекта не должно превышать 2000 символов." => {
            "Project description must be 2000 characters or fewer."
        }
        "Не удалось сохранить описание проекта" => {
            "Could not save project description"
        }
        "Визуальный стиль" => "Visual style",
        "Минималистичный" => "Minimalist",
        "Не удалось сохранить стиль интерфейса" => {
            "Couldn't save the interface style"
        }
        "Не удалось сохранить настройки темы" => {
            "Couldn't save appearance settings"
        }
        "Показывать сетку" => "Show grid",
        "Открыть список слоёв" => "Show layer list",
        "Центрировать доску" => "Center board",
        "Язык интерфейса" => "Interface language",
        "Свойства" => "Properties",
        "Слои" => "Layers",
        "СЛОИ" => "LAYERS",
        "Снять" => "Remove",
        "Форма стрелки" => "Arrow style",
        "Прямая" => "Straight",
        "Выбери объект на доске" => "Select an object on the board",
        "Цвет" => "Color",
        "Форма" => "Shape",
        "Круглая" => "Circle",
        "Скруглённая" => "Rounded",
        "Квадратная" => "Square",
        "Мягкая" => "Soft",
        "Метка заметки" => "Note marker",
        "Стандартный" => "None",
        "Важно !" => "Important !",
        "Идея 💡" => "Idea 💡",
        "Вопрос ?" => "Question ?",
        "Задача ✓" => "Task ✓",
        "Своя метка" => "Custom marker",
        "Например: обсудить с командой" => {
            "For example: discuss with the team"
        }
        "Текст" => "Text",
        "Значок" => "Icon",
        "Сначала выделите фрагмент текста заметки." => {
            "Select a text fragment first."
        }
        "Жирный" => "Bold",
        "Подчёркнутый" => "Underline",
        "Выделить цветом" => "Highlight",
        "Снять: Жирный" => "Remove: Bold",
        "Снять: Подчёркнутый" => "Remove: Underline",
        "Снять: Выделить цветом" => "Remove: Highlight",
        "Стиль текста" => "Text style",
        "Двигать текст" => "Move text",
        "Перетащи выделение в карточку, чтобы вынести его отдельным блоком." => {
            "Drag the selection onto a note to place it as a separate text block."
        }
        "Рисовать стрелку в заметке" => "Draw arrow in note",
        "Завершить стрелку" => "Finish arrow",
        "Удалить стрелки заметки" => "Remove note arrows",
        "Размер" => "Size",
        "Ширина" => "Width",
        "Высота" => "Height",
        "Закрепить заметку" => "Lock note",
        "Расширение фото" => "Expand photo",
        "Растянуть фото внутри стикера" => "Fit photo inside note",
        "Оставить текст" => "Keep text",
        "Завершить рисование" => "Finish drawing",
        "Рисовать на листке" => "Draw on note",
        "Открыть редактор" => "Open editor",
        "Удалить фото" => "Remove photo",
        "Редактировать текст" => "Edit text",
        "Вернуть текст в редактор" => "Restore text to editor",
        "Удалить текст" => "Delete text",
        "Удалить заметку" => "Delete note",
        "Сохранено" => "Saved",
        "Закрыть" => "Close",
        "Сохранено · только что" => "Saved · just now",
        "Сохранено · {} мин. назад" => "Saved · {} min ago",
        "Сохранено · {} ч. назад" => "Saved · {} hr ago",
        "Сохранено · {} дн. назад" => "Saved · {} days ago",
        "Заметка" => "Note",
        "Заголовок" => "Title",
        "Идея" => "Idea",
        "Свежая идея" => "Fresh idea",
        "Изменения сохраняются автоматически." => {
            "Changes are saved automatically."
        }
        "Сетка" => "Grid",
        "Показать мини-карту" => "Show minimap",
        "Скрыть мини-карту" => "Hide minimap",
        "Выбрать заметку" => "Select note",
        "Копировать" => "Copy",
        "Удалить" => "Delete",
        "Разблокировать" => "Unlock",
        "Заблокировать" => "Lock",
        "Закреплено" => "Locked",
        "Ластик" => "Eraser",
        "Блок" => "Lock",
        "Добавить фото в выбранный стикер" => {
            "Add a photo to the selected note"
        }
        "Сначала выбери один стикер" => "Select a single note first",
        "Рисовать на стене" => "Draw on board",
        "Режим панорамирования" => "Pan mode",
        "Завершить панорамирование" => "Finish panning",
        "Поделиться в локальной сети" => "Share on local network",
        "Совместный доступ уже включён." => "Sharing is already enabled.",
        "Сбросить масштаб и центр" => "Reset zoom and center",
        "Мини-карта" => "Minimap",
        "Уменьшить масштаб" => "Zoom out",
        "Увеличить масштаб" => "Zoom in",
        "Вписать и отцентрировать доску" => "Fit and center board",
        "Нарисовать стрелку поверх выбранной заметки" => {
            "Draw an arrow over the selected note"
        }
        "Пустое место: перетаскивай, чтобы двигать холст" => {
            "Drag empty space to pan the canvas"
        }
        "Начни с одной идеи" => "Start with one idea",
        "Создай свой первый проект" => "Create your first project",
        "Добавь стикер — и собирай мысли на стене." => {
            "Add a note and start collecting your thoughts."
        }
        "Проекты помогают держать идеи раздельно." => {
            "Projects help keep your ideas organized."
        }
        "Добавить первый стикер" => "Add your first note",
        "Выбор" => "Select",
        "Снять выделение" => "Deselect",
        "Кисть" => "Brush",
        "Стрелка" => "Arrow",
        "Нарисована стрелка" => "Arrow drawn",
        "Протяни по холсту, чтобы нарисовать стрелку, или выбери две заметки" => {
            "Drag on the board to draw an arrow, or select two notes to connect"
        }
        "Фото" => "Photo",
        "Фигура" => "Shape",
        "Перетаскивай стикер за фон; текстовые поля остаются для редактирования" => {
            "Drag the note by its background; text fields remain editable"
        }
        "Перетащить фотографию" => "Drag photo",
        "Объект закреплён от перемещения" => "This object is locked",
        "Выбери объект, от которого начнётся стрелка" => {
            "Choose the starting note for the arrow"
        }
        "Изменены свойства заметки" => "Updated note properties",
        "Загрузка…" => "Loading…",
        "Ищем устройства…" => "Searching for devices…",
        "Устройств пока не найдено" => "No devices found yet",
        "Искать ещё" => "Search again",
        "Устройства рядом" => "Nearby devices",
        "Обновить список" => "Refresh list",
        "Режим презентации — скоро" => "Presentation mode — coming soon",
        "Режим презентации появится позже." => {
            "Presentation mode is coming soon."
        }
        "Экспортировать проект в текстовый файл" => {
            "Export project as a text file"
        }
        "Текстовый файл сохранён" => "Text file saved",
        "Не удалось экспортировать текст" => "Could not export text",
        "Без группы" => "Ungrouped",
        "Проект" => "Project",
        "Заметка без названия" => "Untitled note",
        "Маркер" => "Marker",
        "Важно" => "Important",
        "Вопрос" => "Question",
        "Задача" => "Task",
        "Группа" => "Group",
        "Дополнительный текст" => "Additional text",
        "Есть прикреплённое изображение" => "Image attached",
        "Обсуждение" => "Discussion",
        "Комментировать" => "Comment",
        "Показаны первые 5 комментариев" => {
            "Showing the first 5 comments"
        }
        "Нажми на метку, чтобы комментировать" => {
            "Click the marker to add a comment"
        }
        "Не удалось загрузить состояние комментариев" => {
            "Could not load comment read status"
        }
        "Не удалось сохранить состояние комментариев" => {
            "Could not save comment read status"
        }
        "Автор" => "Author",
        "Имя автора" => "Author name",
        "Имя для обсуждений" => "Name for discussions",
        "Сохранить имя" => "Save name",
        "Написать комментарий…" => "Write a comment…",
        "Отправить" => "Send",
        "Укажи имя автора в настройках." => {
            "Set your author name in Settings."
        }
        "Комментарий не должен быть пустым или длиннее 4000 символов." => {
            "Comment must not be empty or longer than 4000 characters."
        }
        "Загружаем обсуждение…" => "Loading discussion…",
        "Пока нет комментариев." => "No comments yet.",
        "Не удалось загрузить обсуждение" => {
            "Could not load discussion"
        }
        "Не удалось отправить комментарий" => "Could not send comment",
        "Не удалось открыть обсуждение" => "Could not open discussion",
        "Не удалось закрыть обсуждение" => "Could not close discussion",
        "Не удалось сохранить имя автора" => {
            "Could not save author name"
        }
        "Не удалось проверить имя автора" => {
            "Could not check author name"
        }
        "Это имя автора уже используется в проекте." => {
            "This author name is already in use in this project."
        }
        "Не удалось обновить обсуждение" => {
            "Could not refresh discussion"
        }
        "Экспортировать весь проект в PNG" => {
            "Export the entire project as PNG"
        }
        "Переименовать проект" => "Rename project",
        "Сохранить" => "Save",
        "Отмена" => "Cancel",
        "Название проекта должно быть от 1 до 80 символов." => {
            "Project name must be between 1 and 80 characters."
        }
        "Не удалось загрузить избранное и недавние доски" => {
            "Could not load favorites and recent boards"
        }
        "Не удалось обновить обзор проектов" => {
            "Could not refresh the project overview"
        }
        "Не удалось изменить избранное" => "Could not update favorites",
        "Переименован проект" => "Renamed project",
        "Не удалось переименовать проект" => "Could not rename project",
        "Не удалось сохранить недавний проект" => {
            "Could not save recent project"
        }
        "Не удалось открыть другой проект" => {
            "Could not open another project"
        }
        "Удалён проект" => "Deleted project",
        "Не удалось удалить проект" => "Could not delete project",
        "Создан проект" => "Created project",
        "Не удалось создать проект" => "Could not create project",
        "Не удалось загрузить проекты" => "Could not load projects",
        "Не удалось сохранить время открытия доски" => {
            "Could not save board open time"
        }
        "Не удалось открыть проект" => "Could not open project",
        "Не удалось сохранить стикер" => "Could not save note",
        "Не удалось отменить действие" => "Could not undo action",
        "Не удалось повторить действие" => "Could not redo action",
        "Скопировано заметок" => "Notes copied",
        "Размер исходного файла не должен превышать 25 МБ." => {
            "The original file must not exceed 25 MB."
        }
        "Не удалось создать стикер" => "Could not create note",
        "Не удалось добавить фото" => "Could not add photo",
        "Выбранный стикер больше не существует." => {
            "The selected note no longer exists."
        }
        "Не удалось удалить стикер" => "Could not delete note",
        "Не удалось подготовить рисунок" => "Could not prepare drawing",
        "Не удалось сохранить рисунок" => "Could not save drawing",
        "откат частичного действия также завершился ошибкой" => {
            "Rolling back the partial operation also failed"
        }
        "Не удалось вставить заметки" => "Could not paste notes",
        "Подключаемся к" => "Connecting to",
        "Не удалось вернуться к своим проектам" => {
            "Could not return to your projects"
        }
        "В локальной сети Sticky не найден." => {
            "Sticky was not found on the local network."
        }
        "Поиск завершён." => "Search complete.",
        "Не удалось найти Sticky" => "Could not find Sticky",
        "Сеть включена. Адрес" => "Network enabled. Address",
        "Для подключения нужен пароль сессии." => {
            "A session password is required to connect."
        }
        "Подключились к общему пространству." => {
            "Connected to the shared space."
        }
        "Не удалось подключиться" => "Could not connect",
        "Доска экспортирована" => "Board exported",
        "Не удалось экспортировать PNG" => "Could not export PNG",
        "ч. назад" => "hr ago",
        "дн. назад" => "days ago",
        "Выбери проект" => "Select a project",
        "История запуска" => "Session history",
        "Отменить (Ctrl+Z)" => "Undo (Ctrl+Z)",
        "Повторить (Ctrl+Y)" => "Redo (Ctrl+Y)",
        "Сохранение…" => "Saving…",
        "Поиск по проекту…" => "Search this project…",
        "Вместе" => "Together",
        "Доступ открыт" => "Sharing enabled",
        "Поделиться" => "Share",
        "Устройства и участники" => "Devices and participants",
        "Ищем Sticky в локальной сети…" => {
            "Searching for Sticky on the local network…"
        }
        "Включаем общий доступ…" => "Enabling sharing…",
        "Пароль должен содержать не менее 8 символов." => {
            "The password must contain at least 8 characters."
        }
        "Не удалось проверить пароль сессии." => {
            "Could not verify the session password."
        }
        "Неверный пароль." => "Incorrect password.",
        "Не удалось создать защищённую сессию." => {
            "Could not create a protected session."
        }
        "Не удалось открыть сессию." => "Could not open the session.",
        "Нет действий для отмены." => "Nothing to undo.",
        "Нет действий для повтора." => "Nothing to redo.",
        "Сначала выбери заметки для копирования." => {
            "Select notes to copy first."
        }
        "Сначала выбери заметки для закрепления." => {
            "Select notes to lock first."
        }
        "Закреплены заметки" => "Notes locked",
        "Откреплены заметки" => "Notes unlocked",
        "Буфер обмена заметок пуст." => "The notes clipboard is empty.",
        "Вставлены заметки" => "Pasted notes",
        "Сначала выбери заметки для экспорта." => {
            "Select notes to export first."
        }
        "Создан новый стикер" => "Created a new note",
        "Выбери один стикер, чтобы добавить в него фото." => {
            "Select a single note to add a photo to it."
        }
        "Изображения" => "Images",
        "Добавлено фото в стикер" => "Added a photo to the note",
        "Удалено фото со стикера" => "Removed photo from note",
        "Удалён стикер" => "Deleted note",
        "Добавлена стрелка в заметку" => "Added an arrow to the note",
        "Перемещён стикер" => "Moved note",
        "Нарисован рисунок на стикере" => "Drew on note",
        "Изменён стикер" => "Updated note",
        "Изменён текст стикера" => "Edited note text",
        "Перемещён фрагмент текста" => "Moved text fragment",
        "Перемещён текст между заметками" => "Moved text between notes",
        "Соединены две заметки" => "Connected two notes",
        "Выбери две разные заметки для соединения." => {
            "Choose two different notes to connect."
        }
        "Теперь выбери заметку, куда должна вести стрелка." => {
            "Now choose the note the arrow should point to."
        }
        "Перетащить стикер за скотч" => "Drag note by the tape",
        "Рисуй прямо на листке" => "Draw directly on the note",
        "Фото не удалось загрузить" => "Could not load photo",
        "Изменён рисунок на стене" => "Updated board drawing",
        "Загружаем проект…" => "Loading project…",
        "Размер изображения скриншота некорректен." => {
            "Screenshot dimensions are invalid."
        }
        "Доска слишком велика для безопасной истории отмены." => {
            "The board is too large for safe undo history."
        }
        "История относится к другому проекту." => {
            "The history belongs to another project."
        }
        "Отменено действие" => "Undid an action",
        "Повторено действие" => "Redid an action",
        "Не удалось сохранить язык интерфейса" => {
            "Could not save interface language"
        }
        "Готовим пространство для твоих идей" => {
            "Preparing your space for ideas"
        }
        "ДОБРО ПОЖАЛОВАТЬ" => "WELCOME",
        "Идеям нужно пространство" => "Ideas need room",
        "Создавай доски, собирай заметки и возвращайся к проектам в любой момент." => {
            "Create boards, collect notes, and return to your projects anytime."
        }
        "Перейти к проектам" => "Go to projects",
        "Создай пароль сессии или открой свои проекты." => {
            "Create a session password or open your projects."
        }
        "Присоединиться" => "Join",
        "Выбери комнату в локальной сети и введи её пароль." => {
            "Choose a room on your local network and enter its password."
        }
        "Личные проекты хранятся на этом устройстве." => {
            "Personal projects are stored on this device."
        }
        "← На главную" => "← Home",
        "Подключись к общей комнате в локальной сети Sticky." => {
            "Join a shared room on Sticky's local network."
        }
        "КОМНАТЫ РЯДОМ" => "NEARBY ROOMS",
        "Обновить" => "Refresh",
        "Повторить поиск устройств" => "Search for devices again",
        "Пока комнат не видно" => "No rooms found yet",
        "На другом устройстве открой Sticky и включи общий доступ." => {
            "Open Sticky on another device and enable sharing."
        }
        "Или подключиться по IP-адресу" => "Or connect by IP address",
        "IP или http://IP:43651" => "IP or http://IP:43651",
        "Подключить" => "Connect",
        "Подключиться по IP" => "Connect by IP",
        "Для Radmin VPN введи IPv4-адрес хоста из виртуальной сети." => {
            "For Radmin VPN, enter the host's IPv4 address on the virtual network."
        }
        "Введи корректный IPv4-адрес." => "Enter a valid IPv4 address.",
        "Пароль комнаты" => "Room password",
        "Введи пароль с другого устройства" => {
            "Enter the password from the other device"
        }
        "Подключиться к комнате" => "Join room",
        "Вход в проект" => "Sign in to project",
        "Защити свои проекты" => "Protect your projects",
        "Введи пароль, чтобы открыть эту доску." => {
            "Enter your password to open this board."
        }
        "Создай пароль для всех локальных досок." => {
            "Create a password for all local boards."
        }
        "Введи пароль, чтобы продолжить." => {
            "Enter your password to continue."
        }
        "Не менее 8 символов" => "At least 8 characters",
        "Скрыть пароль" => "Hide password",
        "Показать пароль" => "Show password",
        "Пароль проектов" => "Projects password",
        "Зашифрованное хранилище Sticky" => "Encrypted Sticky storage",
        "Введите пароль, чтобы разблокировать проекты." => {
            "Enter your password to unlock your projects."
        }
        "Введите текущий пароль и новый. Проекты сохранятся." => {
            "Enter your current password and a new one. Your projects will be preserved."
        }
        "Создайте пароль для шифрования локальных данных." => {
            "Create a password to encrypt local data."
        }
        "Создать защищённое хранилище" => "Create encrypted storage",
        "Текущий пароль" => "Current password",
        "Новый пароль" => "New password",
        "Повтори новый пароль" => "Repeat new password",
        "Создать новый пароль >" => "Create new password >",
        "Сменить пароль" => "Change password",
        "Назад" => "Back",
        "Новый пароль должен содержать не менее 8 символов." => {
            "The new password must be at least 8 characters."
        }
        "Новые пароли не совпадают." => "The new passwords don't match.",
        "Не удалось открыть хранилище" => "Could not unlock storage",
        "Неверный пароль или повреждённый файл базы данных." => {
            "Incorrect password or damaged database file."
        }
        "Создать резервную копию" => "Create a backup",
        "Резервная копия сохранена" => "Backup saved",
        "Не удалось создать резервную копию" => {
            "Could not create backup"
        }
        "Не удалось проверить пароль проектов." => {
            "Couldn't verify the projects password."
        }
        "Сначала задайте пароль при входе в локальный проект." => {
            "Set a password when entering a local project first."
        }
        "Этот пароль защищает все локальные доски." => {
            "This password protects all local boards."
        }
        "Пароль понадобится при каждом входе в доску." => {
            "You'll need the password each time you enter a board."
        }
        "Пароль хранится в виде защищённого хэша на этом компьютере." => {
            "The password is stored as a secure hash on this computer."
        }
        "Сначала выбери проект." => "Select a project first.",
        "Не удалось загрузить пароль локальных проектов" => {
            "Couldn't load the local projects password"
        }
        "Не удалось загрузить пароль локальных проектов." => {
            "Couldn't load the local projects password."
        }
        "Не удалось сохранить пароль локальных проектов" => {
            "Couldn't save the local projects password"
        }
        "Не удалось создать защищённый пароль." => {
            "Couldn't create a secure password."
        }
        "Пароль комнаты создан. Задайте или введите пароль проектов для входа." => {
            "Room password created. Set or enter your projects password to continue."
        }
        "Создать пароль" => "Create password",
        "Настроить общий доступ" => "Set up sharing",
        "Пароль для этой доски" => "Password for this board",
        "После создания пароля откроется доступ по сети или Radmin VPN." => {
            "After creating the password, this board will be available over the network or Radmin VPN."
        }
        "Доска откроется локально. Общий доступ включается отдельно кнопкой Share." => {
            "The board opens locally. Sharing is enabled separately with the Share button."
        }
        "Пароль понадобится, когда ты включишь общий доступ." => {
            "You'll need this password when you enable sharing."
        }
        "Создать пароль и поделиться" => "Create password and share",
        "Создать пароль и открыть доску" => {
            "Create password and open board"
        }
        "Пароль создан. Доска открыта локально; общий доступ не включён." => {
            "Password created. The board is open locally; sharing is off."
        }
        "Остановить доступ" => "Stop sharing",
        "Общий доступ остановлен." => "Sharing stopped.",
        "Не удалось остановить доступ" => "Couldn't stop sharing",
        "Не удалось прочитать комнату" => "Couldn't read room settings",
        "Не удалось проверить пароль комнаты" => {
            "Couldn't verify room password"
        }
        "Остановите общий доступ, прежде чем открывать другую доску." => {
            "Stop sharing before opening a different board."
        }
        "Остановите общий доступ перед удалением доски." => {
            "Stop sharing before deleting this board."
        }
        "Выйти из проекта" => "Exit project",
        "Проекты и заметки хранятся локально на этом компьютере." => {
            "Projects and notes are stored locally on this computer."
        }
        "Недавние доски" => "Recent boards",
        "Мои проекты" => "My projects",
        "Доски, к которым ты хочешь быстро возвращаться." => {
            "Boards you want to get back to quickly."
        }
        "Недавно открытые пространства и текущие идеи." => {
            "Recently opened spaces and current ideas."
        }
        "Собирай мысли на отдельных досках и возвращайся к ним в любой момент." => {
            "Collect your thoughts on separate boards and return to them anytime."
        }
        "Новый проект" => "New project",
        "Добавь проект в избранное" => "Add a project to favorites",
        "Пока нет недавних досок" => "No recent boards yet",
        "Здесь начнутся твои идеи" => "Your ideas will start here",
        "Отметь звёздочкой доску, чтобы она появилась здесь." => {
            "Star a board to make it appear here."
        }
        "Открытые проекты появятся здесь автоматически." => {
            "Opened projects will appear here automatically."
        }
        "Создай проект, чтобы открыть первую доску." => {
            "Create a project to open your first board."
        }
        "Убрать из избранного" => "Remove from favorites",
        "Добавить в избранное" => "Add to favorites",
        "В избранное" => "Add to favorites",
        "Переименовать" => "Rename",
        "Удалить проект" => "Delete project",
        "заметка" => "note",
        "заметок" => "notes",
        "Открой доску, чтобы увидеть содержимое" => {
            "Open the board to see its contents"
        }
        "Открыть доску" => "Open board",
        "История этого запуска" => "This session's history",
        "Действия появятся здесь, пока Sticky открыт." => {
            "Actions will appear here while Sticky is open."
        }
        "Пока ничего не происходило" => "Nothing has happened yet",
        "Создание и перемещение заметок будут отражаться в истории." => {
            "Creating and moving notes will appear in the history."
        }
        "Дай пространству новое имя" => "Give this space a new name",
        "Как назовём новую доску?" => "What should we call the new board?",
        "Например, «Идеи для дома»" => "For example, “Home ideas”",
        "Удалить проект?" => "Delete project?",
        "Вместе с проектом будут удалены его стикеры и рисунки. Это действие нельзя отменить." => {
            "The project's notes and drawings will also be deleted. This cannot be undone."
        }
        "English" => "English",
        "Русский" => "Русский",
        _ => russian,
    }
}
