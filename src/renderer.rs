use windows::core::{Interface, PCWSTR};
use windows_numerics::Vector2;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET,
    D2D1_BITMAP_PROPERTIES1, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
    D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE, D2D1CreateFactory,
    D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_UNIT_MODE_PIXELS, D2D1_ROUNDED_RECT,
    ID2D1Brush, ID2D1DeviceContext, ID2D1Factory1, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_END_CLOSED, D2D1_FILL_MODE_ALTERNATE, D2D1_PIXEL_FORMAT,
    D2D_RECT_F,
};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP,
    D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_SDK_VERSION,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_TEXT_METRICS,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_SCALING_STRETCH,
    DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIDevice, IDXGIFactory2,
    IDXGIOutput, IDXGISurface, IDXGISwapChain1,
};

use crate::catalog::{CATEGORIES, DisplaySymbol};
use crate::cyrillic_ext_c::outline_for as cyrillic_ext_c_outline;
use crate::glyph_outlines::outline_for as additional_outline;

pub const WINDOW_WIDTH: i32 = 720;
pub const WINDOW_HEIGHT: i32 = 600;
const GRID_COLUMNS: usize = 8;
const GRID_ROWS: usize = 5;
const VISIBLE_ITEMS: usize = GRID_COLUMNS * GRID_ROWS;
const GRID_X: f32 = 20.0;
const GRID_Y: f32 = 222.0;
const CELL_W: f32 = 85.0;
const CELL_H: f32 = 65.0;

pub struct UiModel<'a> {
    pub query: &'a str,
    pub category: &'a str,
    pub results: &'a [DisplaySymbol],
    pub scroll: usize,
    pub selected: usize,
    pub hovered: Option<usize>,
    pub caret_index: usize,
    pub search_focused: bool,
    pub caret_visible: bool,
    pub case_pair_sort: bool,
    pub composer_open: bool,
    pub hide_tray_icon: bool,
}

struct Brushes {
    panel: ID2D1SolidColorBrush,
    tile: ID2D1SolidColorBrush,
    tile_hover: ID2D1SolidColorBrush,
    accent: ID2D1SolidColorBrush,
    text: ID2D1SolidColorBrush,
    muted: ID2D1SolidColorBrush,
    input: ID2D1SolidColorBrush,
}

pub struct Renderer {
    _device: ID3D11Device,
    swap_chain: IDXGISwapChain1,
    target: ID2D1DeviceContext,
    d2d_factory: ID2D1Factory1,
    brushes: Brushes,
    title_format: IDWriteTextFormat,
    body_format: IDWriteTextFormat,
    small_format: IDWriteTextFormat,
    centered_small_format: IDWriteTextFormat,
    symbol_format: IDWriteTextFormat,
    dwrite: IDWriteFactory,
}

impl Renderer {
    pub fn new(hwnd: HWND) -> windows::core::Result<Self> {
        unsafe {
            let device = create_d3d_device()?;
            let dxgi_device: IDXGIDevice = device.cast()?;
            let factory: IDXGIFactory2 = {
                let adapter = dxgi_device.GetAdapter()?;
                adapter.GetParent()?
            };

            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: WINDOW_WIDTH as u32,
                Height: WINDOW_HEIGHT as u32,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let swap_chain = factory.CreateSwapChainForHwnd(
                &device,
                hwnd,
                &desc,
                None,
                None::<&IDXGIOutput>,
            )?;

            let d2d_factory: ID2D1Factory1 = D2D1CreateFactory(
                D2D1_FACTORY_TYPE_SINGLE_THREADED,
                None,
            )?;
            let d2d_device = d2d_factory.CreateDevice(&dxgi_device)?;
            let target = d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            target.SetUnitMode(D2D1_UNIT_MODE_PIXELS);
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);

            let surface: IDXGISurface = swap_chain.GetBuffer(0)?;
            let bitmap_props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let bitmap = target.CreateBitmapFromDxgiSurface(
                &surface,
                Some(&bitmap_props as *const _),
            )?;
            target.SetTarget(&bitmap);

            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let title_format = make_text_format(&dwrite, "Segoe UI", 22.0, DWRITE_FONT_WEIGHT_BOLD, false)?;
            let body_format = make_text_format(&dwrite, "Segoe UI", 14.0, DWRITE_FONT_WEIGHT_NORMAL, false)?;
            let small_format = make_text_format(&dwrite, "Segoe UI", 10.5, DWRITE_FONT_WEIGHT_NORMAL, false)?;
            let centered_small_format = make_text_format(&dwrite, "Segoe UI", 10.5, DWRITE_FONT_WEIGHT_NORMAL, true)?;
            let symbol_format = make_text_format(&dwrite, "Segoe UI Symbol", 29.0, DWRITE_FONT_WEIGHT_NORMAL, true)?;

            let brushes = Brushes {
                panel: make_brush(&target, 0.075, 0.090, 0.118, 1.0)?,
                tile: make_brush(&target, 0.095, 0.112, 0.145, 1.0)?,
                tile_hover: make_brush(&target, 0.135, 0.180, 0.245, 1.0)?,
                accent: make_brush(&target, 0.27, 0.54, 0.88, 1.0)?,
                text: make_brush(&target, 0.91, 0.94, 0.98, 1.0)?,
                muted: make_brush(&target, 0.49, 0.55, 0.64, 1.0)?,
                input: make_brush(&target, 0.085, 0.102, 0.132, 1.0)?,
            };

            Ok(Self {
                _device: device,
                swap_chain,
                target,
                d2d_factory,
                brushes,
                title_format,
                body_format,
                small_format,
                centered_small_format,
                symbol_format,
                dwrite,
            })
        }
    }

    pub fn render(&mut self, model: &UiModel<'_>) -> windows::core::Result<()> {
        unsafe {
            let target = &self.target;
            target.BeginDraw();
            let clear_color = D2D1_COLOR_F {
                r: 0.045,
                g: 0.055,
                b: 0.075,
                a: 1.0,
            };
            target.Clear(Some(&clear_color as *const _));

            // Заголовок, отдельное окно сборки и подсказка глобального хоткея.
            draw_text(target, "Unicode Tray", &self.title_format, rect(22.0, 15.0, 360.0, 50.0), &self.brushes.text);
            let compose_brush = if model.composer_open { &self.brushes.accent } else { &self.brushes.panel };
            fill_round(target, rect(386.0, 16.0, 523.0, 52.0), 8.0, compose_brush);
            draw_text(target, "Сборка текста", &self.centered_small_format, rect(392.0, 20.0, 517.0, 48.0), &self.brushes.text);
            draw_text(target, "CTRL + ALT + U", &self.small_format, rect(535.0, 24.0, 698.0, 46.0), &self.brushes.muted);

            // Строка поиска с явным состоянием фокуса.
            if model.search_focused {
                fill_round(target, rect(20.0, 62.0, 700.0, 109.0), 10.0, &self.brushes.accent);
                fill_round(target, rect(22.0, 64.0, 698.0, 107.0), 8.0, &self.brushes.input);
            } else {
                fill_round(target, rect(20.0, 62.0, 700.0, 109.0), 10.0, &self.brushes.input);
            }

            let search_text = if model.query.is_empty() {
                if model.search_focused {
                    ""
                } else {
                    "Поиск по названию, символу или коду U+...."
                }
            } else {
                model.query
            };
            let search_color = if model.query.is_empty() { &self.brushes.muted } else { &self.brushes.text };
            draw_text(target, search_text, &self.body_format, rect(36.0, 70.0, 594.0, 102.0), search_color);

            // Explicit toggle label: uppercase/lowercase pairs (A–a, А–а, Ω–ω).
            let case_sort_brush = if model.case_pair_sort { &self.brushes.accent } else { &self.brushes.panel };
            fill_round(target, rect(602.0, 69.0, 697.0, 102.0), 7.0, case_sort_brush);
            draw_text(
                target,
                "Аа · пары",
                &self.centered_small_format,
                rect(606.0, 73.0, 693.0, 99.0),
                &self.brushes.text,
            );

            // Каретка рисуется внутри D2D-кадра, поэтому не теряется после Present.
            if model.search_focused && model.caret_visible {
                let prefix = model.query.encode_utf16().take(model.caret_index).collect::<Vec<_>>();
                let caret_x = if prefix.is_empty() {
                    36.0
                } else {
                    measure_text_width(&self.dwrite, &prefix, &self.body_format)
                        .map(|width| 36.0 + width)
                        .unwrap_or(36.0)
                }.clamp(36.0, 590.0);
                target.FillRectangle(
                    &rect(caret_x, 77.0, caret_x + 1.8, 95.0),
                    &self.brushes.accent,
                );
            }

            // Компактные фильтры категорий; количество строк определяется числом вкладок.
            for (index, category) in CATEGORIES.iter().enumerate() {
                let row = index / 6;
                let col = index % 6;
                let x = 20.0 + col as f32 * 114.0;
                let y = 122.0 + row as f32 * 33.0;
                let selected = *category == model.category;
                let brush = if selected { &self.brushes.accent } else { &self.brushes.panel };
                fill_round(target, rect(x, y, x + 108.0, y + 26.0), 7.0, brush);
                draw_text(
                    target,
                    category,
                    &self.centered_small_format,
                    rect(x + 3.0, y + 2.0, x + 105.0, y + 24.0),
                    if selected { &self.brushes.text } else { &self.brushes.muted },
                );
            }

            // Результаты. Прокрутка выполняется по 8 символов за шаг.
            let end = (model.scroll + VISIBLE_ITEMS).min(model.results.len());
            for (visible_index, item) in model.results[model.scroll.min(model.results.len())..end].iter().enumerate() {
                let absolute_index = model.scroll + visible_index;
                let row = visible_index / GRID_COLUMNS;
                let col = visible_index % GRID_COLUMNS;
                let x = GRID_X + col as f32 * CELL_W;
                let y = GRID_Y + row as f32 * CELL_H;
                let is_active = model.selected == absolute_index || model.hovered == Some(absolute_index);
                let tile_brush = if is_active { &self.brushes.tile_hover } else { &self.brushes.tile };
                fill_round(target, rect(x, y, x + 80.0, y + 59.0), 8.0, tile_brush);

                // Для известных редких букв и комбинируемых знаков используем
                // встроенные контуры Direct2D, не системный шрифт и его fallback.
                let glyph_area = rect(x + 3.0, y + 1.0, x + 77.0, y + 40.0);
                let selected_codepoint = item.copy_text.chars().next();
                let vector_outline = selected_codepoint.and_then(|ch| {
                    cyrillic_ext_c_outline(ch).or_else(|| additional_outline(ch)).or_else(|| crate::modifier_block_outlines::outline_for(ch)).or_else(|| crate::modifier_outlines::outline_for(ch))
                });
                if let Some(outline) = vector_outline {
                    draw_vector_glyph(
                        &self.d2d_factory,
                        target,
                        outline,
                        glyph_area,
                        &self.brushes.text,
                    )?;
                } else {
                    draw_text_with_fallback(
                        target,
                        &self.dwrite,
                        &item.glyph,
                        &self.symbol_format,
                        glyph_area,
                        &self.brushes.text,
                    )?;
                }
                draw_text(
                    target,
                    &item.code,
                    &self.centered_small_format,
                    rect(x + 2.0, y + 42.0, x + 78.0, y + 57.0),
                    if is_active { &self.brushes.text } else { &self.brushes.muted },
                );
            }

            if model.results.is_empty() {
                draw_text(
                    target,
                    "Ничего не найдено. Для произвольного символа введи U+XXXX.",
                    &self.body_format,
                    rect(28.0, GRID_Y + 45.0, 692.0, GRID_Y + 85.0),
                    &self.brushes.muted,
                );
            }

            // Slim scrollbar: the list contains more than the 40 visible tiles.
            let total = model.results.len();
            if total > VISIBLE_ITEMS {
                let track_top = GRID_Y;
                let track_bottom = GRID_Y + CELL_H * GRID_ROWS as f32 - 7.0;
                let track_height = track_bottom - track_top;
                let max_scroll = total.saturating_sub(VISIBLE_ITEMS);
                let thumb_height = (track_height * VISIBLE_ITEMS as f32 / total as f32).max(22.0);
                let progress = if max_scroll == 0 { 0.0 } else {
                    model.scroll.min(max_scroll) as f32 / max_scroll as f32
                };
                let thumb_top = track_top + (track_height - thumb_height) * progress;
                fill_round(target, rect(704.0, track_top, 710.0, track_bottom), 3.0, &self.brushes.panel);
                fill_round(target, rect(704.0, thumb_top, 710.0, thumb_top + thumb_height), 3.0, &self.brushes.muted);
            }

            // Нижняя строка состояния: отдельный счётчик показывает, что список прокручивается.
            let action_hint = if model.composer_open {
                "клик / Enter — добавить в текст"
            } else {
                "клик / Enter — копировать"
            };
            let footer = if let Some(item) = model.results.get(model.selected) {
                format!("{}   ·   {}   ·   {}   ·   {}", item.name, item.category, item.code, action_hint)
            } else {
                format!("Колесо мыши — прокрутка   ·   {action_hint}")
            };
            draw_text(target, &footer, &self.small_format, rect(22.0, 548.0, 520.0, 578.0), &self.brushes.muted);
            let tray_toggle_brush = if model.hide_tray_icon { &self.brushes.accent } else { &self.brushes.panel };
            fill_round(target, rect(535.0, 548.0, 698.0, 580.0), 7.0, tray_toggle_brush);
            let checkbox_brush = if model.hide_tray_icon { &self.brushes.text } else { &self.brushes.input };
            fill_round(target, rect(544.0, 556.0, 560.0, 572.0), 4.0, checkbox_brush);
            if model.hide_tray_icon {
                draw_text(target, "✓", &self.centered_small_format, rect(544.0, 555.0, 560.0, 573.0), &self.brushes.accent);
            }
            draw_text(target, "Скрывать в трее", &self.small_format, rect(566.0, 553.0, 692.0, 576.0), &self.brushes.text);

            target.EndDraw(None, None)?;
            // IDXGISwapChain::Present exposes HRESULT directly in windows 0.62.2.
            self.swap_chain.Present(1, DXGI_PRESENT(0)).ok()?;
        }
        Ok(())
    }
}

fn create_d3d_device() -> windows::core::Result<ID3D11Device> {
    unsafe fn create(driver: windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE) -> windows::core::Result<ID3D11Device> {
        let levels = [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0];
        let mut device: Option<ID3D11Device> = None;
        D3D11CreateDevice(
            None::<&windows::Win32::Graphics::Dxgi::IDXGIAdapter>,
            driver,
            windows::Win32::Foundation::HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut device as *mut _),
            None,
            None,
        )?;
        device.ok_or_else(windows::core::Error::from_thread)
    }

    unsafe {
        match create(D3D_DRIVER_TYPE_HARDWARE) {
            Ok(device) => Ok(device),
            Err(_) => create(D3D_DRIVER_TYPE_WARP),
        }
    }
}

fn make_text_format(
    factory: &IDWriteFactory,
    family: &str,
    size: f32,
    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    centered: bool,
) -> windows::core::Result<IDWriteTextFormat> {
    let family_wide: Vec<u16> = family.encode_utf16().chain(std::iter::once(0)).collect();
    let locale: Vec<u16> = "ru-RU".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let format = factory.CreateTextFormat(
            PCWSTR(family_wide.as_ptr()),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            PCWSTR(locale.as_ptr()),
        )?;
        if centered {
            format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        }
        Ok(format)
    }
}

fn draw_vector_glyph(
    factory: &ID2D1Factory1,
    target: &ID2D1DeviceContext,
    outline: &crate::cyrillic_ext_c::GlyphOutline,
    area: D2D_RECT_F,
    brush: &ID2D1SolidColorBrush,
) -> windows::core::Result<()> {
    let (min_x, min_y, max_x, max_y) = outline.bounds;
    let glyph_width = (max_x - min_x).max(1) as f32;
    let glyph_height = (max_y - min_y).max(1) as f32;
    let available_width = (area.right - area.left - 10.0).max(1.0);
    let available_height = (area.bottom - area.top - 6.0).max(1.0);
    let scale = (available_width / glyph_width).min(available_height / glyph_height);
    let rendered_width = glyph_width * scale;
    let rendered_height = glyph_height * scale;
    let origin_x = area.left + (area.right - area.left - rendered_width) * 0.5;
    let origin_y = area.top + (area.bottom - area.top - rendered_height) * 0.5;

    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);

        for contour in outline.contours {
            if contour.len() < 3 {
                continue;
            }
            let points: Vec<Vector2> = contour
                .iter()
                .map(|&(x, y)| Vector2::new(
                    origin_x + (x as f32 - min_x as f32) * scale,
                    origin_y + (max_y as f32 - y as f32) * scale,
                ))
                .collect();
            sink.BeginFigure(points[0], D2D1_FIGURE_BEGIN_FILLED);
            sink.AddLines(&points[1..]);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
        sink.Close()?;
        target.FillGeometry(&geometry, brush, None::<&ID2D1Brush>);
    }
    Ok(())
}

fn measure_text_width(
    factory: &IDWriteFactory,
    utf16: &[u16],
    format: &IDWriteTextFormat,
) -> windows::core::Result<f32> {
    if utf16.is_empty() {
        return Ok(0.0);
    }

    unsafe {
        let layout = factory.CreateTextLayout(utf16, format, 2048.0, 40.0)?;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        layout.GetMetrics(&mut metrics)?;
        Ok(metrics.widthIncludingTrailingWhitespace)
    }
}

unsafe fn draw_text_with_fallback(
    target: &ID2D1DeviceContext,
    factory: &IDWriteFactory,
    value: &str,
    format: &IDWriteTextFormat,
    area: D2D_RECT_F,
    brush: &ID2D1SolidColorBrush,
) -> windows::core::Result<()> {
    let wide: Vec<u16> = value.encode_utf16().collect();
    if wide.is_empty() {
        return Ok(());
    }

    let layout = factory.CreateTextLayout(
        &wide,
        format,
        (area.right - area.left).max(1.0),
        (area.bottom - area.top).max(1.0),
    )?;
    target.DrawTextLayout(
        Vector2::new(area.left, area.top),
        &layout,
        brush,
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
    );
    Ok(())
}

fn make_brush(
    target: &ID2D1DeviceContext,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
) -> windows::core::Result<ID2D1SolidColorBrush> {
    let color = D2D1_COLOR_F { r, g, b, a };
    unsafe { target.CreateSolidColorBrush(&color, None) }
}

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F { left, top, right, bottom }
}

unsafe fn fill_round(
    target: &ID2D1DeviceContext,
    area: D2D_RECT_F,
    radius: f32,
    brush: &ID2D1SolidColorBrush,
) {
    let rounded = D2D1_ROUNDED_RECT { rect: area, radiusX: radius, radiusY: radius };
    target.FillRoundedRectangle(&rounded, brush);
}

unsafe fn draw_text(
    target: &ID2D1DeviceContext,
    value: &str,
    format: &IDWriteTextFormat,
    area: D2D_RECT_F,
    brush: &ID2D1SolidColorBrush,
) {
    let wide: Vec<u16> = value.encode_utf16().collect();
    if !wide.is_empty() {
        target.DrawText(
            &wide,
            format,
            &area,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}