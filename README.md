# Unicode Tray

Лёгкая нативная Unicode-палитра для Windows 10/11 на Rust, Win32, Direct2D/DirectWrite и D3D11.

## Исходники

Полный исходный снимок версии **0.1.5** находится в архиве [unicode-tray-v0.1.5.zip](unicode-tray-v0.1.5.zip). В архив входят Rust-модули, Cargo-манифест, документация, иконка и все применимые лицензии.

После скачивания и распаковки архива из корня проекта:

```powershell
cargo test
cargo build --release
```

Требуются Windows 10/11, Rust toolchain и Microsoft C++ Build Tools (MSVC).

## Основные модули

- src/app.rs — окна, системный трей, ввод и управление палитрой.
- src/renderer.rs — D3D11/DXGI и Direct2D/DirectWrite.
- src/catalog.rs — каталог символов, категории и поиск.
- src/unicode_names.rs — имена Unicode.
- src/glyph_outlines.rs — встроенные векторные контуры глифов.
- src/modifier_outlines.rs и src/modifier_block_outlines.rs — контуры модификаторов.
- src/cyrillic_ext_c.rs — контуры Cyrillic Extended-C.

В версии 0.1.5 включены назначенные символы U+1E030–U+1E06D и U+10780–U+107BF, за исключением незанятых кодовых точек U+10786 и U+107B1. Подробности и история изменений находятся в CHANGELOG.md внутри архива.

> Примечание: исходный снимок хранится здесь одним архивом, чтобы сохранить точные байты всех исходных таблиц и лицензируемых ресурсов. Архив не распакован в корень репозитория.
