## [Unreleased]

### Added
- Добавлен режим скрытия значка Unicode Tray из области уведомлений без завершения процесса.
- Пункт «Скрыть в трее» в контекстном меню значка и переключатель «Скрывать в трее» в нижней части палитры; по умолчанию режим выключен.
- Глобальный хоткей Ctrl+Alt+U продолжает работать при скрытом значке.

# Changelog

## 0.1.5
- Added exact Unicode 18.0 names for all 62 assigned Latin Extended-F modifier letters (U+10780..U+107BF); the two unassigned positions U+10786 and U+107B1 are excluded.
- Added embedded Direct2D vector outlines for all 62 Cyrillic Extended-D modifier letters (U+1E030..U+1E06D) and all 62 assigned Latin Extended-F modifier letters.
- Preserved normalized em metrics and baseline placement so superscript letters retain their intended size and vertical position instead of being stretched to fill a tile.
- Added seven superscript outline fallbacks from the source glyphs identified by Unicode compatibility decompositions, so these newer characters no longer depend on Windows font fallback.
- Added regression coverage for catalogue membership, unassigned holes, and vector-outline availability across both complete ranges.

## 0.1.4
- Added a dedicated “Быстрые знаки” category with em/en dashes, nonbreaking hyphen, mathematical minus, ellipsis, section/paragraph marks, number sign, per-mille/per-ten-thousand, reference and footnote marks.
- Fixed `windows 0.62.2` style type mismatches in the text composer: edit-control `ES_*` flags are explicitly converted to `WINDOW_STYLE`, and child button/static extended styles use `WINDOW_EX_STYLE(0)`.
- Added embedded vector outlines for 215 modifier glyphs from FreeSerif, so their display no longer depends on the Windows system font.
- Filtered unassigned code points from generated Unicode ranges and prevented duplicate entries in the initial symbol list.

## 0.1.3
- Replaced the generic Windows application tray icon with an embedded `U+` Unicode Tray icon.
- Added native dragging for the borderless palette by hit-testing its header as `HTCAPTION`.
- Added an optional separate text-composition window with a multiline native Unicode edit control.
- While the composition window is open, clicking a symbol or pressing Enter inserts it at the editor caret; otherwise the original copy-and-hide behavior remains unchanged.
- Added Copy and Clear actions, retained composition text while the window is hidden, and added a tray-menu entry for opening the composer.
- When opening the composer for the first time, the palette and composer are positioned side by side where the screen width allows; the palette's manually moved position is remembered across hotkey toggles.
- Made the composer an independent top-level window so it remains usable when the palette is hidden.
- Switched symbol insertion to `EM_REPLACESEL`, replacing a current selection and inserting complete UTF-16 sequences safely.

## 0.1.2
- Добавлены встроенные Direct2D-контуры для назначенных знаков Latin Extended-D из запрошенного диапазона U+A7AF–U+A7F6; незанятые кодпоинты пропускаются, U+A7F1–U+A7F4 помещены в «Модификаторы».
- Все 391 диакритический элемент каталога получили самостоятельные векторные контуры; U+20D3 дополнительно исправлен на случай, когда шрифт отдавал только пустой носитель.
- Контуры из разных шрифтов нормализуются к 1000 единиц em, чтобы избежать разномасштабных предпросмотров.
- Переключатель регистра подписан «Аа · пары»; регистровые варианты группируются заглавная → строчная.
- Добавлена полоса прокрутки и счётчик диапазона результатов.
- Добавлены тесты покрытия контурами, назначенных кодпоинтов и группировки регистра.

## 0.1.1
- U+1C80–U+1C88 are rendered as Direct2D vector geometry instead of depending on a Windows font containing Cyrillic Extended-C.
- Removed the temporary embedded-font file path; no TTF is shipped or written to the temp directory.
- Search field now shows a blinking insertion caret and a focused outline; caret movement and deletion preserve UTF-16 surrogate pairs.
- Added outline-integrity tests for all nine Cyrillic Extended-C glyphs.