use std::collections::HashSet;
use std::sync::OnceLock;

use crate::unicode_names::{
    CYRILLIC_NAMES, DIACRITIC_NAMES, GREEK_NAMES, IPA_NAMES, LATIN_NAMES,
    MODIFIER_EXT_F_NAMES, MODIFIER_NAMES,
};

#[derive(Clone, Copy, Debug)]
pub struct Symbol {
    pub glyph: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub aliases: &'static str,
}

#[derive(Clone, Debug)]
pub struct DisplaySymbol {
    /// What is rendered in the tile. Combining marks use a dotted-circle carrier.
    pub glyph: String,
    /// Exact sequence copied to the clipboard. For a combining mark this is only the mark.
    pub copy_text: String,
    pub name: String,
    pub category: String,
    pub code: String,
    pub aliases: String,
}

pub const CATEGORIES: &[&str] = &[
    "Все",
    "Расш. латиница",
    "Кириллица",
    "Греческий",
    "МФА",
    "Диакритика",
    "Модификаторы",
    "Стрелки",
    "Математика",
    "Валюта",
    "Знаки",
    "Фигуры",
    "Звёзды",
    "Сердца",
    "Кавычки",
    "Эмодзи",
    "Быстрые знаки",
];

pub const SYMBOLS: &[Symbol] = &[
    // Быстрые знаки: типографика и символы, часто доступные на мобильной клавиатуре.
    Symbol { glyph: "—", name: "Длинное тире", category: "Быстрые знаки", aliases: "em dash длинное тире пунктуация" },
    Symbol { glyph: "–", name: "Короткое тире", category: "Быстрые знаки", aliases: "en dash короткое тире диапазон" },
    Symbol { glyph: "‑", name: "Неразрывный дефис", category: "Быстрые знаки", aliases: "nonbreaking hyphen дефис" },
    Symbol { glyph: "−", name: "Математический минус", category: "Быстрые знаки", aliases: "minus минус" },
    Symbol { glyph: "‐", name: "Дефис", category: "Быстрые знаки", aliases: "hyphen дефис" },
    Symbol { glyph: "…", name: "Многоточие", category: "Быстрые знаки", aliases: "ellipsis три точки" },
    Symbol { glyph: "·", name: "Средняя точка", category: "Быстрые знаки", aliases: "middle dot точка-разделитель" },
    Symbol { glyph: "•", name: "Маркер", category: "Быстрые знаки", aliases: "bullet список" },
    Symbol { glyph: "§", name: "Параграф", category: "Быстрые знаки", aliases: "section параграф" },
    Symbol { glyph: "¶", name: "Знак абзаца", category: "Быстрые знаки", aliases: "pilcrow paragraph абзац" },
    Symbol { glyph: "№", name: "Знак номера", category: "Быстрые знаки", aliases: "numero number номер" },
    Symbol { glyph: "‰", name: "Промилле", category: "Быстрые знаки", aliases: "per mille промилле" },
    Symbol { glyph: "‱", name: "Десятитысячная", category: "Быстрые знаки", aliases: "per ten thousand basis point" },
    Symbol { glyph: "※", name: "Знак примечания", category: "Быстрые знаки", aliases: "reference mark note примечание" },
    Symbol { glyph: "†", name: "Крестик-сноска", category: "Быстрые знаки", aliases: "dagger сноска" },
    Symbol { glyph: "‡", name: "Двойной крестик-сноска", category: "Быстрые знаки", aliases: "double dagger сноска" },
    Symbol { glyph: "⁂", name: "Астеризм", category: "Быстрые знаки", aliases: "asterism разделитель" },
    Symbol { glyph: "№", name: "Номер", category: "Знаки", aliases: "number num" },
    // Стрелки
    Symbol { glyph: "←", name: "Стрелка влево", category: "Стрелки", aliases: "left arrow назад" },
    Symbol { glyph: "↑", name: "Стрелка вверх", category: "Стрелки", aliases: "up arrow" },
    Symbol { glyph: "→", name: "Стрелка вправо", category: "Стрелки", aliases: "right arrow далее" },
    Symbol { glyph: "↓", name: "Стрелка вниз", category: "Стрелки", aliases: "down arrow" },
    Symbol { glyph: "↔", name: "Стрелка влево-вправо", category: "Стрелки", aliases: "left right arrow" },
    Symbol { glyph: "↕", name: "Стрелка вверх-вниз", category: "Стрелки", aliases: "up down arrow" },
    Symbol { glyph: "↖", name: "Стрелка вверх-влево", category: "Стрелки", aliases: "north west" },
    Symbol { glyph: "↗", name: "Стрелка вверх-вправо", category: "Стрелки", aliases: "north east" },
    Symbol { glyph: "↘", name: "Стрелка вниз-вправо", category: "Стрелки", aliases: "south east" },
    Symbol { glyph: "↙", name: "Стрелка вниз-влево", category: "Стрелки", aliases: "south west" },
    Symbol { glyph: "⇐", name: "Двойная стрелка влево", category: "Стрелки", aliases: "left double arrow" },
    Symbol { glyph: "⇒", name: "Двойная стрелка вправо", category: "Стрелки", aliases: "right double arrow implies" },
    Symbol { glyph: "⇔", name: "Двойная стрелка", category: "Стрелки", aliases: "double arrow iff" },
    Symbol { glyph: "➜", name: "Жирная стрелка вправо", category: "Стрелки", aliases: "bold arrow" },
    Symbol { glyph: "➤", name: "Стрелка-указатель", category: "Стрелки", aliases: "pointer arrow" },
    Symbol { glyph: "↻", name: "Поворот по часовой", category: "Стрелки", aliases: "rotate clockwise refresh" },
    Symbol { glyph: "↺", name: "Поворот против часовой", category: "Стрелки", aliases: "rotate counterclockwise" },
    Symbol { glyph: "⇧", name: "Shift", category: "Стрелки", aliases: "shift вверх" },
    Symbol { glyph: "⌘", name: "Command", category: "Стрелки", aliases: "cmd mac command" },
    Symbol { glyph: "⌥", name: "Option", category: "Стрелки", aliases: "option alt" },

    // Математика
    Symbol { glyph: "±", name: "Плюс-минус", category: "Математика", aliases: "plus minus" },
    Symbol { glyph: "×", name: "Умножение", category: "Математика", aliases: "multiply times" },
    Symbol { glyph: "÷", name: "Деление", category: "Математика", aliases: "divide" },
    Symbol { glyph: "≠", name: "Не равно", category: "Математика", aliases: "not equal" },
    Symbol { glyph: "≈", name: "Приблизительно равно", category: "Математика", aliases: "approximately equal" },
    Symbol { glyph: "≡", name: "Тождественно равно", category: "Математика", aliases: "identical equivalent" },
    Symbol { glyph: "≤", name: "Меньше или равно", category: "Математика", aliases: "less equal" },
    Symbol { glyph: "≥", name: "Больше или равно", category: "Математика", aliases: "greater equal" },
    Symbol { glyph: "∞", name: "Бесконечность", category: "Математика", aliases: "infinity" },
    Symbol { glyph: "√", name: "Корень", category: "Математика", aliases: "square root radical" },
    Symbol { glyph: "∛", name: "Кубический корень", category: "Математика", aliases: "cube root" },
    Symbol { glyph: "∑", name: "Сумма", category: "Математика", aliases: "sum sigma" },
    Symbol { glyph: "∏", name: "Произведение", category: "Математика", aliases: "product pi" },
    Symbol { glyph: "∫", name: "Интеграл", category: "Математика", aliases: "integral" },
    Symbol { glyph: "∂", name: "Частная производная", category: "Математика", aliases: "partial derivative" },
    Symbol { glyph: "∆", name: "Приращение", category: "Математика", aliases: "delta increment" },
    Symbol { glyph: "∇", name: "Набла", category: "Математика", aliases: "nabla gradient" },
    Symbol { glyph: "∈", name: "Принадлежит", category: "Математика", aliases: "element of" },
    Symbol { glyph: "∉", name: "Не принадлежит", category: "Математика", aliases: "not element" },
    Symbol { glyph: "⊂", name: "Подмножество", category: "Математика", aliases: "subset" },
    Symbol { glyph: "⊆", name: "Подмножество или равно", category: "Математика", aliases: "subset equal" },
    Symbol { glyph: "∩", name: "Пересечение", category: "Математика", aliases: "intersection" },
    Symbol { glyph: "∪", name: "Объединение", category: "Математика", aliases: "union" },
    Symbol { glyph: "∧", name: "Логическое И", category: "Математика", aliases: "and wedge" },
    Symbol { glyph: "∨", name: "Логическое ИЛИ", category: "Математика", aliases: "or vee" },
    Symbol { glyph: "¬", name: "Отрицание", category: "Математика", aliases: "not logic" },
    Symbol { glyph: "∀", name: "Для всех", category: "Математика", aliases: "forall" },
    Symbol { glyph: "∃", name: "Существует", category: "Математика", aliases: "exists" },
    Symbol { glyph: "°", name: "Градус", category: "Математика", aliases: "degree" },
    Symbol { glyph: "‰", name: "Промилле", category: "Математика", aliases: "per mille" },

    // Валюта
    Symbol { glyph: "₽", name: "Рубль", category: "Валюта", aliases: "ruble rub" },
    Symbol { glyph: "€", name: "Евро", category: "Валюта", aliases: "euro" },
    Symbol { glyph: "$", name: "Доллар", category: "Валюта", aliases: "dollar usd" },
    Symbol { glyph: "£", name: "Фунт стерлингов", category: "Валюта", aliases: "pound gbp" },
    Symbol { glyph: "¥", name: "Йена / юань", category: "Валюта", aliases: "yen yuan jpy cny" },
    Symbol { glyph: "₴", name: "Гривна", category: "Валюта", aliases: "hryvnia uah" },
    Symbol { glyph: "₸", name: "Тенге", category: "Валюта", aliases: "tenge kzt" },
    Symbol { glyph: "₩", name: "Вона", category: "Валюта", aliases: "won krw" },
    Symbol { glyph: "₹", name: "Индийская рупия", category: "Валюта", aliases: "rupee inr" },
    Symbol { glyph: "¢", name: "Цент", category: "Валюта", aliases: "cent" },
    Symbol { glyph: "₿", name: "Биткоин", category: "Валюта", aliases: "bitcoin btc" },

    // Знаки и пунктуация
    Symbol { glyph: "©", name: "Авторское право", category: "Знаки", aliases: "copyright" },
    Symbol { glyph: "®", name: "Зарегистрированный знак", category: "Знаки", aliases: "registered trademark" },
    Symbol { glyph: "™", name: "Товарный знак", category: "Знаки", aliases: "trademark tm" },
    Symbol { glyph: "№", name: "Номер", category: "Знаки", aliases: "number num" },
    Symbol { glyph: "§", name: "Параграф", category: "Знаки", aliases: "section" },
    Symbol { glyph: "¶", name: "Абзац", category: "Знаки", aliases: "paragraph pilcrow" },
    Symbol { glyph: "†", name: "Крестик", category: "Знаки", aliases: "dagger" },
    Symbol { glyph: "‡", name: "Двойной крестик", category: "Знаки", aliases: "double dagger" },
    Symbol { glyph: "•", name: "Маркер списка", category: "Знаки", aliases: "bullet dot" },
    Symbol { glyph: "‣", name: "Треугольный маркер", category: "Знаки", aliases: "triangular bullet" },
    Symbol { glyph: "…", name: "Многоточие", category: "Знаки", aliases: "ellipsis" },
    Symbol { glyph: "※", name: "Ссылка / примечание", category: "Знаки", aliases: "reference mark note" },
    Symbol { glyph: "⁂", name: "Астеризм", category: "Знаки", aliases: "asterism" },
    Symbol { glyph: "✓", name: "Галочка", category: "Знаки", aliases: "check tick done" },
    Symbol { glyph: "✔", name: "Жирная галочка", category: "Знаки", aliases: "heavy check" },
    Symbol { glyph: "✗", name: "Крестик", category: "Знаки", aliases: "cross wrong" },
    Symbol { glyph: "✘", name: "Жирный крестик", category: "Знаки", aliases: "heavy cross" },
    Symbol { glyph: "⚠", name: "Предупреждение", category: "Знаки", aliases: "warning caution" },
    Symbol { glyph: "⛔", name: "Запрещено", category: "Знаки", aliases: "prohibited stop" },

    // Фигуры
    Symbol { glyph: "■", name: "Чёрный квадрат", category: "Фигуры", aliases: "black square" },
    Symbol { glyph: "□", name: "Белый квадрат", category: "Фигуры", aliases: "white square" },
    Symbol { glyph: "▪", name: "Маленький квадрат", category: "Фигуры", aliases: "small square" },
    Symbol { glyph: "▫", name: "Маленький белый квадрат", category: "Фигуры", aliases: "small white square" },
    Symbol { glyph: "●", name: "Чёрный круг", category: "Фигуры", aliases: "black circle" },
    Symbol { glyph: "○", name: "Белый круг", category: "Фигуры", aliases: "white circle" },
    Symbol { glyph: "◉", name: "Круг с точкой", category: "Фигуры", aliases: "fisheye" },
    Symbol { glyph: "◎", name: "Двойной круг", category: "Фигуры", aliases: "bullseye" },
    Symbol { glyph: "◆", name: "Чёрный ромб", category: "Фигуры", aliases: "black diamond" },
    Symbol { glyph: "◇", name: "Белый ромб", category: "Фигуры", aliases: "white diamond" },
    Symbol { glyph: "▲", name: "Треугольник вверх", category: "Фигуры", aliases: "black up triangle" },
    Symbol { glyph: "△", name: "Белый треугольник вверх", category: "Фигуры", aliases: "white up triangle" },
    Symbol { glyph: "▼", name: "Треугольник вниз", category: "Фигуры", aliases: "black down triangle" },
    Symbol { glyph: "▽", name: "Белый треугольник вниз", category: "Фигуры", aliases: "white down triangle" },
    Symbol { glyph: "◀", name: "Треугольник влево", category: "Фигуры", aliases: "black left triangle" },
    Symbol { glyph: "▶", name: "Треугольник вправо", category: "Фигуры", aliases: "black right triangle" },
    Symbol { glyph: "⬟", name: "Пятиугольник", category: "Фигуры", aliases: "pentagon" },
    Symbol { glyph: "⬡", name: "Шестиугольник", category: "Фигуры", aliases: "hexagon" },

    // Звёзды
    Symbol { glyph: "★", name: "Чёрная звезда", category: "Звёзды", aliases: "black star" },
    Symbol { glyph: "☆", name: "Белая звезда", category: "Звёзды", aliases: "white star" },
    Symbol { glyph: "✦", name: "Четырёхконечная звезда", category: "Звёзды", aliases: "four pointed star" },
    Symbol { glyph: "✧", name: "Контурная четырёхконечная звезда", category: "Звёзды", aliases: "white four pointed star" },
    Symbol { glyph: "✩", name: "Контурная звезда", category: "Звёзды", aliases: "outlined star" },
    Symbol { glyph: "✪", name: "Звезда в круге", category: "Звёзды", aliases: "circled star" },
    Symbol { glyph: "✫", name: "Звезда с открытым центром", category: "Звёзды", aliases: "open center star" },
    Symbol { glyph: "✶", name: "Шестиконечная звезда", category: "Звёзды", aliases: "six pointed star" },
    Symbol { glyph: "✷", name: "Звезда с восемью лучами", category: "Звёзды", aliases: "eight pointed star" },
    Symbol { glyph: "✹", name: "Двенадцатиконечная звезда", category: "Звёзды", aliases: "twelve pointed star" },
    Symbol { glyph: "❋", name: "Звёздочка", category: "Звёзды", aliases: "eight teardrop spoked propeller" },

    // Сердца
    Symbol { glyph: "♥", name: "Чёрное сердце", category: "Сердца", aliases: "black heart love" },
    Symbol { glyph: "♡", name: "Белое сердце", category: "Сердца", aliases: "white heart love" },
    Symbol { glyph: "❤", name: "Красное сердце", category: "Сердца", aliases: "heavy heart love" },
    Symbol { glyph: "❤️", name: "Красное сердце emoji", category: "Сердца", aliases: "red heart emoji love" },
    Symbol { glyph: "🖤", name: "Чёрное сердце emoji", category: "Сердца", aliases: "black heart emoji" },
    Symbol { glyph: "🤍", name: "Белое сердце emoji", category: "Сердца", aliases: "white heart emoji" },
    Symbol { glyph: "💛", name: "Жёлтое сердце", category: "Сердца", aliases: "yellow heart" },
    Symbol { glyph: "💚", name: "Зелёное сердце", category: "Сердца", aliases: "green heart" },
    Symbol { glyph: "💙", name: "Синее сердце", category: "Сердца", aliases: "blue heart" },
    Symbol { glyph: "💜", name: "Фиолетовое сердце", category: "Сердца", aliases: "purple heart" },
    Symbol { glyph: "💔", name: "Разбитое сердце", category: "Сердца", aliases: "broken heart" },

    // Греческий алфавит
    Symbol { glyph: "α", name: "Альфа строчная", category: "Греческий", aliases: "alpha lowercase" },
    Symbol { glyph: "β", name: "Бета строчная", category: "Греческий", aliases: "beta lowercase" },
    Symbol { glyph: "γ", name: "Гамма строчная", category: "Греческий", aliases: "gamma lowercase" },
    Symbol { glyph: "δ", name: "Дельта строчная", category: "Греческий", aliases: "delta lowercase" },
    Symbol { glyph: "ε", name: "Эпсилон строчная", category: "Греческий", aliases: "epsilon lowercase" },
    Symbol { glyph: "θ", name: "Тета строчная", category: "Греческий", aliases: "theta lowercase" },
    Symbol { glyph: "λ", name: "Лямбда строчная", category: "Греческий", aliases: "lambda lowercase" },
    Symbol { glyph: "μ", name: "Мю строчная", category: "Греческий", aliases: "mu micro" },
    Symbol { glyph: "π", name: "Пи строчная", category: "Греческий", aliases: "pi lowercase" },
    Symbol { glyph: "σ", name: "Сигма строчная", category: "Греческий", aliases: "sigma lowercase" },
    Symbol { glyph: "ω", name: "Омега строчная", category: "Греческий", aliases: "omega lowercase" },
    Symbol { glyph: "Ω", name: "Омега заглавная", category: "Греческий", aliases: "omega uppercase" },
    Symbol { glyph: "Δ", name: "Дельта заглавная", category: "Греческий", aliases: "delta uppercase" },
    Symbol { glyph: "Θ", name: "Тета заглавная", category: "Греческий", aliases: "theta uppercase" },
    Symbol { glyph: "Λ", name: "Лямбда заглавная", category: "Греческий", aliases: "lambda uppercase" },
    Symbol { glyph: "Σ", name: "Сигма заглавная", category: "Греческий", aliases: "sigma uppercase" },

    // Кавычки и скобки
    Symbol { glyph: "«", name: "Кавычка-ёлочка открывающая", category: "Кавычки", aliases: "guillemet left quote" },
    Symbol { glyph: "»", name: "Кавычка-ёлочка закрывающая", category: "Кавычки", aliases: "guillemet right quote" },
    Symbol { glyph: "„", name: "Нижняя двойная кавычка", category: "Кавычки", aliases: "low double quote" },
    Symbol { glyph: "“", name: "Двойная кавычка открывающая", category: "Кавычки", aliases: "left double quote" },
    Symbol { glyph: "”", name: "Двойная кавычка закрывающая", category: "Кавычки", aliases: "right double quote" },
    Symbol { glyph: "‘", name: "Одиночная кавычка открывающая", category: "Кавычки", aliases: "left single quote" },
    Symbol { glyph: "’", name: "Апостроф / кавычка", category: "Кавычки", aliases: "apostrophe right single quote" },
    Symbol { glyph: "「", name: "Японская угловая скобка", category: "Кавычки", aliases: "corner bracket" },
    Symbol { glyph: "」", name: "Японская закрывающая скобка", category: "Кавычки", aliases: "corner bracket" },
    Symbol { glyph: "【", name: "Чёрная скобка открывающая", category: "Кавычки", aliases: "black lenticular bracket" },
    Symbol { glyph: "】", name: "Чёрная скобка закрывающая", category: "Кавычки", aliases: "black lenticular bracket" },

    // Эмодзи
    Symbol { glyph: "😀", name: "Улыбающееся лицо", category: "Эмодзи", aliases: "grinning face smile" },
    Symbol { glyph: "😂", name: "Слёзы радости", category: "Эмодзи", aliases: "face tears joy laugh" },
    Symbol { glyph: "🥹", name: "Умиление", category: "Эмодзи", aliases: "face holding back tears" },
    Symbol { glyph: "😉", name: "Подмигивание", category: "Эмодзи", aliases: "wink" },
    Symbol { glyph: "😍", name: "Влюблённое лицо", category: "Эмодзи", aliases: "heart eyes love" },
    Symbol { glyph: "🤔", name: "Размышление", category: "Эмодзи", aliases: "thinking face" },
    Symbol { glyph: "😎", name: "В солнечных очках", category: "Эмодзи", aliases: "cool sunglasses" },
    Symbol { glyph: "😭", name: "Громкий плач", category: "Эмодзи", aliases: "loudly crying" },
    Symbol { glyph: "🙏", name: "Сложенные руки", category: "Эмодзи", aliases: "folded hands thanks" },
    Symbol { glyph: "👍", name: "Большой палец вверх", category: "Эмодзи", aliases: "thumbs up like" },
    Symbol { glyph: "👎", name: "Большой палец вниз", category: "Эмодзи", aliases: "thumbs down dislike" },
    Symbol { glyph: "🔥", name: "Огонь", category: "Эмодзи", aliases: "fire hot" },
    Symbol { glyph: "✨", name: "Искры", category: "Эмодзи", aliases: "sparkles" },
    Symbol { glyph: "🎉", name: "Хлопушка", category: "Эмодзи", aliases: "party popper celebration" },
    Symbol { glyph: "💡", name: "Лампочка", category: "Эмодзи", aliases: "light bulb idea" },
    Symbol { glyph: "📌", name: "Кнопка", category: "Эмодзи", aliases: "pushpin pin" },
    Symbol { glyph: "🔒", name: "Замок", category: "Эмодзи", aliases: "lock" },
    Symbol { glyph: "✅", name: "Галочка в квадрате", category: "Эмодзи", aliases: "check mark button" },
    Symbol { glyph: "❌", name: "Красный крест", category: "Эмодзи", aliases: "cross mark x" },
    Symbol { glyph: "⭐", name: "Звезда emoji", category: "Эмодзи", aliases: "star" },
    Symbol { glyph: "🌙", name: "Полумесяц", category: "Эмодзи", aliases: "moon crescent" },
    Symbol { glyph: "☀️", name: "Солнце", category: "Эмодзи", aliases: "sun" },
    Symbol { glyph: "🎵", name: "Нота", category: "Эмодзи", aliases: "music note" },
    Symbol { glyph: "💻", name: "Ноутбук", category: "Эмодзи", aliases: "laptop computer" },
    Symbol { glyph: "🧠", name: "Мозг", category: "Эмодзи", aliases: "brain" },
    Symbol { glyph: "🚀", name: "Ракета", category: "Эмодзи", aliases: "rocket" },
];

const DOTTED_CIRCLE: char = '\u{25CC}';

fn catalog() -> &'static Vec<DisplaySymbol> {
    static CATALOG: OnceLock<Vec<DisplaySymbol>> = OnceLock::new();
    CATALOG.get_or_init(build_catalog)
}

fn build_catalog() -> Vec<DisplaySymbol> {
    let mut result = Vec::with_capacity(3_000);
    let mut seen = HashSet::with_capacity(3_000);

    for item in SYMBOLS {
        let copy_text = item.glyph.to_owned();
        let code = format_code(&copy_text);
        if let Some(first) = copy_text.chars().next() {
            if !seen.insert(first as u32) {
                continue;
            }
        }
        result.push(DisplaySymbol {
            glyph: item.glyph.to_owned(),
            copy_text,
            name: item.name.to_owned(),
            category: item.category.to_owned(),
            code,
            aliases: item.aliases.to_owned(),
        });
    }

    // Put the familiar A–Z/a–z row at the start of the Latin tab.
    append_ascii_latin(&mut result, &mut seen);
    append_named(&mut result, &mut seen, LATIN_NAMES, "Расш. латиница", "latin extended расширенная латиница латиница");
    append_named(&mut result, &mut seen, CYRILLIC_NAMES, "Кириллица", "cyrillic кириллица кириллица расширенная");
    append_named(&mut result, &mut seen, GREEK_NAMES, "Греческий", "greek греческий греческий алфавит");
    append_named(&mut result, &mut seen, IPA_NAMES, "МФА", "ipa мфа international phonetic alphabet phonetic фонетика");
    append_named(&mut result, &mut seen, MODIFIER_NAMES, "Модификаторы", "modifier модификатор фонетический надстрочный подстрочный superscript subscript");
    append_diacritics(&mut result, &mut seen, DIACRITIC_NAMES);

    // Unicode 16–18 additions that are newer than the embedded Unicode 15.1 name table.
    // Rust's Unicode property tables determine which code points in these blocks are letters.
    append_known_range(&mut result, &mut seen, 0x1DF00, 0x1DF81, "Расш. латиница", "Latin Extended-G", "latin extended g ipa phonetic мфа");
    append_known_range(&mut result, &mut seen, 0x1DF90, 0x1DF96, "Расш. латиница", "Latin Extended-G", "latin extended g ipa phonetic мфа");
    append_known_range(&mut result, &mut seen, 0x1DFCD, 0x1DFFF, "Модификаторы", "Phonetic modifier", "phonetic modifier ipa мфа модификатор");
    // Unicode 18.0 Latin Extended-F; the explicit name table omits the two
    // unassigned holes (U+10786 and U+107B1) rather than rendering tofu tiles.
    append_named(
        &mut result,
        &mut seen,
        MODIFIER_EXT_F_NAMES,
        "Модификаторы",
        "modifier latin extended f phonetic ipa мфа",
    );

    result
}

fn append_ascii_latin(output: &mut Vec<DisplaySymbol>, seen: &mut HashSet<u32>) {
    for codepoint in (0x0041..=0x005A).chain(0x0061..=0x007A) {
        let Some(ch) = char::from_u32(codepoint) else { continue };
        let case = if ch.is_uppercase() { "capital" } else { "small" };
        let name = format!("LATIN {} LETTER {}", case, ch.to_ascii_uppercase());
        add_symbol(
            output,
            seen,
            ch,
            name,
            "Расш. латиница",
            "basic latin ascii alphabet латиница latin extended".to_owned(),
            false,
        );
    }
}

fn append_named(
    output: &mut Vec<DisplaySymbol>,
    seen: &mut HashSet<u32>,
    entries: &[(u32, &str)],
    category: &str,
    category_aliases: &str,
) {
    for &(codepoint, unicode_name) in entries {
        let Some(ch) = char::from_u32(codepoint) else { continue };
        // Cyrillic Extended-D contains phonetic superscript/subscript letters,
        // not ordinary full-size Cyrillic alphabet glyphs.
        let effective_category = if category == "Кириллица"
            && (0x1E030..=0x1E06D).contains(&codepoint)
        {
            "Модификаторы"
        } else {
            category
        };
        let script_aliases = if effective_category == "Модификаторы"
            && (0x1E030..=0x1E06D).contains(&codepoint)
        {
            "cyrillic кириллица cyrillic extended d надстрочная подстрочная"
        } else {
            ""
        };
        let extra_aliases = match effective_category {
            "МФА" => ipa_aliases(ch),
            "Модификаторы" => modifier_aliases(ch),
            "Греческий" => greek_ipa_aliases(ch),
            _ => "",
        };
        let aliases = format!(
            "{} {} {} {}",
            unicode_name.to_lowercase(),
            category_aliases,
            script_aliases,
            extra_aliases
        );
        add_symbol(
            output,
            seen,
            ch,
            unicode_name.to_owned(),
            effective_category,
            aliases,
            is_combining_mark_codepoint(codepoint),
        );
    }
}

fn ipa_aliases(ch: char) -> &'static str {
    match ch {
        'ɐ' => "near-open central vowel гласный почти открытый центральный",
        'ɑ' => "open back unrounded vowel открытый задний неогубленный гласный",
        'ɒ' => "open back rounded vowel открытый задний огубленный гласный",
        'æ' => "near-open front unrounded vowel",
        'ɜ' => "open-mid central unrounded vowel",
        'ɞ' => "open-mid central rounded vowel",
        'ə' => "schwa нейтральный гласный шва",
        'ɘ' => "close-mid central unrounded vowel",
        'ɵ' => "close-mid central rounded vowel",
        'ɤ' => "close-mid back unrounded vowel",
        'ɯ' => "close back unrounded vowel",
        'ɨ' => "close central unrounded vowel",
        'ʉ' => "close central rounded vowel",
        'ɪ' => "near-close front unrounded vowel",
        'ʏ' => "near-close front rounded vowel",
        'ʊ' => "near-close back rounded vowel",
        'ɸ' => "voiceless bilabial fricative глухой губно-губной фрикативный",
        'β' => "voiced bilabial fricative звонкий губно-губной фрикативный",
        'θ' => "voiceless dental fricative глухой зубной фрикативный",
        'ð' => "voiced dental fricative звонкий зубной фрикативный",
        'ʃ' => "voiceless postalveolar fricative глухой постальвеолярный ш",
        'ʒ' => "voiced postalveolar fricative звонкий постальвеолярный ж",
        'ɕ' => "voiceless alveolo-palatal fricative глухой альвеоло-палатальный",
        'ʑ' => "voiced alveolo-palatal fricative звонкий альвеоло-палатальный",
        'ʂ' => "voiceless retroflex fricative глухой ретрофлексный",
        'ʐ' => "voiced retroflex fricative звонкий ретрофлексный",
        'ɣ' => "voiced velar fricative звонкий велярный фрикативный",
        'χ' => "voiceless uvular fricative глухой увулярный фрикативный",
        'ʁ' => "voiced uvular fricative звонкий увулярный фрикативный",
        'ʀ' => "uvular trill увулярная дрожащая согласная",
        'ɹ' => "alveolar approximant альвеолярный аппроксимант",
        'ɾ' => "alveolar tap flap альвеолярный одноударный",
        'ɻ' => "retroflex approximant ретрофлексный аппроксимант",
        'ɽ' => "retroflex flap ретрофлексный одноударный",
        'ɬ' => "voiceless alveolar lateral fricative глухой боковой фрикативный",
        'ɮ' => "voiced alveolar lateral fricative звонкий боковой фрикативный",
        'ɭ' => "retroflex lateral approximant ретрофлексный боковой",
        'ʎ' => "palatal lateral approximant палатальный боковой",
        'ɲ' => "palatal nasal палатальный носовой",
        'ŋ' => "velar nasal велярный носовой энг",
        'ɱ' => "labiodental nasal губно-зубной носовой",
        'ʈ' => "voiceless retroflex stop глухой ретрофлексный взрывной",
        'ɖ' => "voiced retroflex stop звонкий ретрофлексный взрывной",
        'ʔ' => "glottal stop гортанная смычка гортанный взрывной",
        'ʕ' => "voiced pharyngeal fricative звонкий фарингальный фрикативный",
        'ħ' => "voiceless pharyngeal fricative глухой фарингальный фрикативный",
        'ʡ' => "epiglottal stop надгортанная смычка",
        'ʙ' => "bilabial trill губно-губная дрожащая",
        'ʘ' => "bilabial click губно-губной щёлкающий",
        'ǀ' => "dental click зубной клик",
        'ǁ' => "lateral click боковой клик",
        'ǃ' => "alveolar click альвеолярный клик",
        'ǂ' => "palatoalveolar click палатально-альвеолярный клик",
        _ => "ipa мфа phonetic sound symbol фонетический звук",
    }
}

fn greek_ipa_aliases(ch: char) -> &'static str {
    match ch {
        'β' => "ipa voiced bilabial fricative звонкий губно-губной фрикативный",
        'θ' => "ipa voiceless dental fricative глухой зубной фрикативный",
        'χ' => "ipa voiceless uvular fricative глухой увулярный фрикативный",
        'φ' => "ipa voiceless bilabial fricative глухой губно-губной фрикативный",
        _ => "",
    }
}

fn modifier_aliases(ch: char) -> &'static str {
    match ch {
        'ˈ' => "primary stress основное ударение главный ударный знак",
        'ˌ' => "secondary stress вторичное ударение побочное ударение",
        'ː' => "long length долгота длинный звук",
        'ˑ' => "half long полудолгий звук",
        'ʰ' => "aspiration придыхание аспирация",
        'ʲ' => "palatalization палатализация мягкость",
        'ʷ' => "labialization лабиализация огубление",
        'ˠ' => "velarization веляризация",
        'ˤ' => "pharyngealization фарингализация",
        '˞' => "rhoticity ротичность r coloring",
        'ⁿ' => "nasal release носовой выпуск",
        'ˡ' => "lateral release боковой выпуск",
        'ʼ' => "ejective абруптив гортанный выброс",
        'ˀ' => "glottalization глоттализация",
        '˔' => "raised поднятый",
        '˕' => "lowered опущенный",
        _ => "modifier phonetic modifier надстрочная модификация мфа ipa",
    }
}

fn append_diacritics(
    output: &mut Vec<DisplaySymbol>,
    seen: &mut HashSet<u32>,
    entries: &[(u32, &str)],
) {
    for &(codepoint, unicode_name) in entries {
        let Some(ch) = char::from_u32(codepoint) else { continue };
        let extra = diacritic_aliases(codepoint);
        let aliases = format!(
            "{} combining mark диакритика диакритический знак мфа ipa phonetic {}",
            unicode_name.to_lowercase(),
            extra
        );
        add_symbol(
            output,
            seen,
            ch,
            unicode_name.to_owned(),
            "Диакритика",
            aliases,
            true,
        );
    }
}

fn append_known_range(
    output: &mut Vec<DisplaySymbol>,
    seen: &mut HashSet<u32>,
    first: u32,
    last: u32,
    category: &str,
    name_prefix: &str,
    aliases: &str,
) {
    for codepoint in first..=last {
        let Some(ch) = char::from_u32(codepoint) else { continue };
        if !ch.is_alphabetic() || seen.contains(&codepoint) {
            continue;
        }
        let name = format!("{} U+{:04X}", name_prefix, codepoint);
        add_symbol(output, seen, ch, name, category, aliases.to_owned(), false);
    }
}

fn add_symbol(
    output: &mut Vec<DisplaySymbol>,
    seen: &mut HashSet<u32>,
    ch: char,
    name: String,
    category: &str,
    aliases: String,
    combining: bool,
) {
    let codepoint = ch as u32;
    if !seen.insert(codepoint) {
        return;
    }
    let copy_text = ch.to_string();
    let glyph = if combining {
        format!("{}{}", DOTTED_CIRCLE, ch)
    } else {
        copy_text.clone()
    };
    output.push(DisplaySymbol {
        glyph,
        code: format!("U+{:04X}", codepoint),
        copy_text,
        name,
        category: category.to_owned(),
        aliases,
    });
}

fn format_code(value: &str) -> String {
    value
        .chars()
        .map(|ch| format!("U+{:04X}", ch as u32))
        .collect::<Vec<_>>()
        .join(" ")
}

fn is_combining_mark_codepoint(codepoint: u32) -> bool {
    matches!(codepoint,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF |
        0x20D0..=0x20FF | 0xFE20..=0xFE2F | 0x2DE0..=0x2DFF |
        0xA66F..=0xA67D | 0xA69E..=0xA69F | 0x1E08F |
        0x1E8D0..=0x1E8D6 | 0x1E000..=0x1E006 | 0x1E008..=0x1E018 |
        0x1E01B..=0x1E021 | 0x1E023..=0x1E024 | 0x1E026..=0x1E02A |
        0x1E944..=0x1E94A
    )
}

fn diacritic_aliases(codepoint: u32) -> &'static str {
    match codepoint {
        0x0300 => "grave гравис нисходящее ударение",
        0x0301 => "acute акут острое ударение tonos oxia",
        0x0302 => "circumflex циркумфлекс крышечка",
        0x0303 => "tilde тильда назализация nasalization",
        0x0304 => "macron макрон долгота",
        0x0306 => "breve бревис краткость",
        0x0307 => "dot above точка сверху",
        0x0308 => "diaeresis umlaut умлаут трема",
        0x030A => "ring above кружок сверху",
        0x030B => "double acute двойной акут hungarian umlaut",
        0x030C => "caron háček гачек галочка сверху",
        0x0309 => "hook above крюк сверху",
        0x031B => "horn рог",
        0x0313 => "smooth breathing psili мягкое придыхание",
        0x0314 => "rough breathing dasia густое придыхание",
        0x0323 => "dot below точка снизу",
        0x0324 => "diaeresis below умлаут снизу",
        0x0325 => "ring below кружок снизу voiceless",
        0x0327 => "cedilla седиль подседиль",
        0x0328 => "ogonek носик",
        0x0329 => "vertical line below слоговой syllabic",
        0x032F => "inverted breve below неслоговой nonsyllabic",
        0x0331 => "macron below подчёркивание долгота снизу",
        0x0334 => "tilde overlay перечёркивание",
        0x0338 => "long solidus overlay slash перечёркнутый",
        0x0345 => "ypogegrammeni иота подписная",
        0x035C => "tie below ligature связка снизу",
        0x0361 => "tie above ligature связка сверху",
        0x1AB0 => "doubled circumflex double circumflex двойной циркумфлекс",
        _ => "",
    }
}

pub fn search(query: &str, category: &str) -> Vec<DisplaySymbol> {
    search_with_options(query, category, false)
}

/// Search the catalogue and optionally order cased letters as uppercase/lowercase pairs.
pub fn search_with_options(query: &str, category: &str, case_pair_sort: bool) -> Vec<DisplaySymbol> {
    let needle = query.trim().to_lowercase();
    let requested_codepoint = parse_codepoint(query);
    let mut found = Vec::with_capacity(64);

    for item in catalog() {
        if category != "Все" && category != item.category {
            continue;
        }

        let matches = needle.is_empty()
            || item.name.to_lowercase().contains(&needle)
            || item.aliases.to_lowercase().contains(&needle)
            || item.glyph.to_lowercase().contains(&needle)
            || item.copy_text.to_lowercase().contains(&needle)
            || item.code.to_lowercase().contains(&needle)
            || item.code.trim_start_matches("U+").to_lowercase().contains(&needle)
            || requested_codepoint.is_some_and(|ch| item.copy_text.contains(ch));

        if matches {
            found.push(item.clone());
        }
    }

    // Arbitrary code points remain available even when they are not in a curated block.
    if category == "Все" && found.is_empty() {
        if let Some(ch) = requested_codepoint {
            let codepoint = ch as u32;
            let combining = is_combining_mark_codepoint(codepoint);
            let copy_text = ch.to_string();
            found.push(DisplaySymbol {
                glyph: if combining { format!("{}{}", DOTTED_CIRCLE, ch) } else { copy_text.clone() },
                name: "Символ по коду Unicode".to_owned(),
                category: "Unicode".to_owned(),
                code: format!("U+{:04X}", codepoint),
                aliases: "unicode произвольный кодпоинт".to_owned(),
                copy_text,
            });
        }
    }

    if case_pair_sort {
        let mut cased = Vec::new();
        let mut uncased = Vec::new();
        for (original_index, item) in found.into_iter().enumerate() {
            if let Some((folded, case_order)) = case_pair_key(&item) {
                cased.push((folded, case_order, original_index, item));
            } else {
                uncased.push((original_index, item));
            }
        }
        cased.sort_by_key(|(folded, case_order, original_index, _)| {
            (*folded, *case_order, *original_index)
        });
        cased.into_iter().map(|(_, _, _, item)| item)
            .chain(uncased.into_iter().map(|(_, item)| item))
            .collect()
    } else {
        found
    }
}

fn case_pair_key(item: &DisplaySymbol) -> Option<(char, u8)> {
    let ch = item.copy_text.chars().next()?;
    let lower = ch.to_lowercase().next()?;
    if lower.to_lowercase().count() != 1 {
        return None;
    }
    let mut upper = ch.to_uppercase();
    let upper = upper.next()?;
    if ch.to_lowercase().count() != 1 || ch.to_uppercase().count() != 1 || lower == upper {
        return None;
    }
    let case_order = if ch == upper { 0 } else if ch == lower { 1 } else { 2 };
    Some((lower, case_order))
}

fn parse_codepoint(query: &str) -> Option<char> {
    let trimmed = query.trim();
    let explicit_prefix = trimmed.starts_with("U+")
        || trimmed.starts_with("u+")
        || trimmed.starts_with("0x")
        || trimmed.starts_with("0X");
    let digits = trimmed
        .strip_prefix("U+")
        .or_else(|| trimmed.strip_prefix("u+"))
        .or_else(|| trimmed.strip_prefix("0x"))
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);

    let minimum_digits = if explicit_prefix { 1 } else { 4 };
    if digits.len() < minimum_digits
        || digits.len() > 6
        || (!explicit_prefix && !digits.chars().all(|c| c.is_ascii_digit()))
        || !digits.chars().all(|c| c.is_ascii_hexdigit())
    {
        return None;
    }

    let value = u32::from_str_radix(digits, 16).ok()?;
    let symbol = char::from_u32(value)?;
    (!symbol.is_control()).then_some(symbol)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use super::{search, search_with_options, CATEGORIES, MODIFIER_EXT_F_NAMES};

    #[test]
    fn finds_curated_symbol_by_codepoint() {
        let results = search("U+2605", "Все");
        assert!(results.iter().any(|entry| entry.glyph == "★"));
    }

    #[test]
    fn accepts_explicit_hex_notation() {
        let results = search("0x2605", "Все");
        assert!(results.iter().any(|entry| entry.glyph == "★"));
    }

    #[test]
    fn accepts_three_digit_codepoints_with_prefix() {
        let results = search("U+2C8", "Все");
        assert!(results.iter().any(|entry| entry.copy_text == "ˈ"));
    }

    #[test]
    fn returns_unicode_scalar_outside_catalog() {
        let results = search("U+1F9EA", "Все");
        assert_eq!(results.first().map(|entry| entry.glyph.as_str()), Some("🧪"));
    }

    #[test]
    fn ordinary_words_are_not_interpreted_as_hex() {
        let results = search("face", "Все");
        assert!(results.iter().all(|entry| entry.category != "Unicode"));
    }

    #[test]
    fn accepts_plain_numeric_hex_codepoint() {
        let results = search("2605", "Все");
        assert!(results.iter().any(|entry| entry.glyph == "★"));
    }

    #[test]
    fn rejects_surrogate_codepoints() {
        let results = search("U+D800", "Все");
        assert!(results.is_empty());
    }

    #[test]
    fn categories_cover_every_requested_script_group() {
        for expected in ["Расш. латиница", "Кириллица", "Греческий", "МФА", "Диакритика", "Модификаторы"] {
            assert!(CATEGORIES.contains(&expected));
            assert!(!search("", expected).is_empty(), "category {expected} should not be empty");
        }
    }

    #[test]
    fn combining_marks_have_a_carrier_but_copy_only_the_mark() {
        let results = search("U+0301", "Диакритика");
        let acute = results.iter().find(|entry| entry.copy_text == "́").unwrap();
        assert_eq!(acute.glyph, "◌́");
        assert_eq!(acute.copy_text, "́");
        assert_eq!(acute.code, "U+0301");
    }

    #[test]
    fn includes_unicode_18_extended_latin_and_modifier_blocks() {
        assert!(search("U+1DF00", "Расш. латиница").iter().any(|entry| entry.copy_text == char::from_u32(0x1DF00).unwrap().to_string()));
        assert!(search("U+10780", "Модификаторы").iter().any(|entry| entry.copy_text == char::from_u32(0x10780).unwrap().to_string()));
    }

    #[test]
    fn modifier_and_ipa_aliases_are_searchable() {
        assert!(search("aspiration", "Модификаторы").iter().any(|entry| entry.copy_text == "ʰ"));
        assert!(search("voiceless bilabial fricative", "МФА").iter().any(|entry| entry.copy_text == "ɸ"));
        assert!(search("dental click", "МФА").iter().any(|entry| entry.copy_text == "ǀ"));
    }

    #[test]
    fn cyrillic_extended_d_phonetic_letters_are_modifier_symbols() {
        let entries = search("U+1E030", "Модификаторы");
        assert!(entries.iter().any(|entry| entry.copy_text == char::from_u32(0x1E030).unwrap().to_string()));
        assert!(search("U+1E08F", "Диакритика").iter().any(|entry| entry.glyph.starts_with('◌')));
    }


    #[test]
    fn case_pair_sort_groups_uppercase_before_lowercase() {
        let latin = search_with_options("", "Расш. латиница", true);
        let pos = |needle: char| latin.iter().position(|item| item.copy_text == needle.to_string()).unwrap();
        assert_eq!(pos('A') + 1, pos('a'));
        assert_eq!(pos('B') + 1, pos('b'));
        assert_eq!(pos('Æ') + 1, pos('æ'));

        let cyrillic = search_with_options("", "Кириллица", true);
        let upper = cyrillic.iter().position(|item| item.copy_text == "А").unwrap();
        let lower = cyrillic.iter().position(|item| item.copy_text == "а").unwrap();
        assert_eq!(upper + 1, lower);
    }

    #[test]
    fn case_pair_sort_is_optional_and_preserves_original_order_when_disabled() {
        let plain = search("", "Расш. латиница");
        let sorted = search_with_options("", "Расш. латиница", true);
        let p_a = plain.iter().position(|item| item.copy_text == "A").unwrap();
        let p_b = plain.iter().position(|item| item.copy_text == "B").unwrap();
        let p_small_a = plain.iter().position(|item| item.copy_text == "a").unwrap();
        assert!(p_a < p_b && p_b < p_small_a);
        let s_a = sorted.iter().position(|item| item.copy_text == "A").unwrap();
        let s_small_a = sorted.iter().position(|item| item.copy_text == "a").unwrap();
        assert_eq!(s_a + 1, s_small_a);
    }

    #[test]
    fn includes_newer_combining_marks_and_requested_latin_extended_d_letters() {
        for cp in [0x1ACF, 0x1AD0, 0x1AF0] {
            let query = format!("U+{cp:04X}");
            assert!(search(&query, "Диакритика").iter().any(|entry| entry.copy_text == char::from_u32(cp).unwrap().to_string()));
        }
        for cp in [0xA7AF, 0xA7B8, 0xA7C0, 0xA7D0, 0xA7D2, 0xA7D4, 0xA7D9, 0xA7F6] {
            let query = format!("U+{cp:04X}");
            assert!(search(&query, "Расш. латиница").iter().any(|entry| entry.copy_text == char::from_u32(cp).unwrap().to_string()), "missing U+{cp:04X}");
        }
    }

    #[test]
    fn all_category_has_no_duplicate_codepoints() {
        let results = search("", "Все");
        let mut unique = HashSet::new();
        assert!(results.iter().all(|entry| unique.insert(entry.copy_text.clone())));
    }
    #[test]
    fn latin_extended_d_requested_range_is_complete_and_correctly_categorized() {
        for cp in [0xA7AF, 0xA7B8, 0xA7B9, 0xA7BA, 0xA7BB, 0xA7BC, 0xA7BD, 0xA7BE, 0xA7BF,
            0xA7C0, 0xA7C1, 0xA7C2, 0xA7C3, 0xA7C4, 0xA7C5, 0xA7C6, 0xA7C7, 0xA7C8,
            0xA7C9, 0xA7CA, 0xA7CB, 0xA7CC, 0xA7CD, 0xA7CE, 0xA7CF, 0xA7D0, 0xA7D1,
            0xA7D2, 0xA7D3, 0xA7D4, 0xA7D5, 0xA7D6, 0xA7D7, 0xA7D8, 0xA7D9, 0xA7DA,
            0xA7DB, 0xA7DC, 0xA7DD, 0xA7E2, 0xA7F5, 0xA7F6] {
            let query = format!("U+{cp:04X}");
            assert!(search(&query, "Расш. латиница").iter().any(|entry| entry.copy_text == char::from_u32(cp).unwrap().to_string()), "missing U+{cp:04X}");
        }
        for cp in [0xA7F1, 0xA7F2, 0xA7F3, 0xA7F4] {
            let query = format!("U+{cp:04X}");
            assert!(search(&query, "Модификаторы").iter().any(|entry| entry.copy_text == char::from_u32(cp).unwrap().to_string()), "missing modifier U+{cp:04X}");
        }
    }

    #[test]
    fn every_assigned_glagolitic_combining_letter_is_listed_without_reserved_holes() {
        let assigned = [0x1E000,0x1E001,0x1E002,0x1E003,0x1E004,0x1E005,0x1E006,
            0x1E008,0x1E009,0x1E00A,0x1E00B,0x1E00C,0x1E00D,0x1E00E,0x1E00F,0x1E010,
            0x1E011,0x1E012,0x1E013,0x1E014,0x1E015,0x1E016,0x1E017,0x1E018,
            0x1E01B,0x1E01C,0x1E01D,0x1E01E,0x1E01F,0x1E020,0x1E021,0x1E023,0x1E024,
            0x1E026,0x1E027,0x1E028,0x1E029,0x1E02A];
        for cp in assigned {
            let query = format!("U+{cp:05X}");
            assert!(search(&query, "Диакритика").iter().any(|entry| entry.glyph.starts_with('◌')), "missing U+{cp:05X}");
        }
        for cp in [0x1E007,0x1E019,0x1E01A,0x1E022,0x1E025] {
            let query = format!("U+{cp:05X}");
            assert!(search(&query, "Диакритика").is_empty(), "reserved U+{cp:05X} must not appear as a combining letter");
        }
    }

    #[test]
    fn diacritics_catalog_is_large_and_uses_real_unicode_names() {
        let marks = search("", "Диакритика");
        assert!(marks.len() >= 390, "expected the expanded combining-mark catalogue, found {}", marks.len());
        assert!(marks.iter().any(|entry| entry.name == "COMBINING GLAGOLITIC LETTER AZU"));
        assert!(marks.iter().any(|entry| entry.name == "COMBINING CYRILLIC SMALL LETTER BYELORUSSIAN-UKRAINIAN I"));
    }

    #[test]
    fn quick_typography_category_contains_common_pc_missing_symbols() {
        for glyph in ["—", "–", "‑", "−", "…", "§", "¶", "№", "‰", "‱", "※", "†", "‡", "⁂"] {
            assert!(search(glyph, "Быстрые знаки").iter().any(|entry| entry.copy_text == glyph), "missing quick symbol {glyph}");
        }
    }

    #[test]
    fn modifier_catalog_has_embedded_outline_for_named_font_coverage() {
        let modifiers = search("", "Модификаторы");
        assert!(modifiers.iter().any(|entry| entry.copy_text == "ʰ"));
        assert!(modifiers.iter().any(|entry| entry.copy_text == "ᵃ"));
        assert!(modifiers.iter().all(|entry| !entry.copy_text.is_empty()));
    }

    #[test]
    fn cyrillic_extended_d_and_latin_extended_f_modifiers_are_fully_catalogued_and_vectorized() {
        let modifiers = search("", "Модификаторы");
        let cyrillic: Vec<u32> = modifiers.iter()
            .filter_map(|entry| entry.copy_text.chars().next().map(|ch| ch as u32))
            .filter(|cp| (0x1E030..=0x1E06D).contains(cp))
            .collect();
        assert_eq!(cyrillic.len(), 62, "all Unicode-assigned Cyrillic Extended-D modifier letters must be present");

        for cp in 0x1E030..=0x1E06D {
            let ch = char::from_u32(cp).unwrap();
            let outline = crate::modifier_block_outlines::outline_for(ch)
                .unwrap_or_else(|| panic!("missing vector outline U+{cp:05X}"));
            assert!(outline.bounds.3 - outline.bounds.1 >= 1000,
                "U+{cp:05X} must retain its em box and baseline metrics");
            assert!(modifiers.iter().any(|entry| entry.copy_text == ch.to_string()), "missing catalog entry U+{cp:05X}");
        }

        assert_eq!(MODIFIER_EXT_F_NAMES.len(), 62);
        for &(cp, _) in MODIFIER_EXT_F_NAMES {
            let ch = char::from_u32(cp).unwrap();
            let outline = crate::modifier_block_outlines::outline_for(ch)
                .unwrap_or_else(|| panic!("missing vector outline U+{cp:05X}"));
            assert!(outline.bounds.3 - outline.bounds.1 >= 1000,
                "U+{cp:05X} must retain its em box and baseline metrics");
            assert!(modifiers.iter().any(|entry| entry.copy_text == ch.to_string()), "missing catalog entry U+{cp:05X}");
        }

        for cp in [0x10786, 0x107B1] {
            let ch = char::from_u32(cp).unwrap();
            assert!(!modifiers.iter().any(|entry| entry.copy_text == ch.to_string()), "unassigned U+{cp:05X} must not appear");
        }
    }

}