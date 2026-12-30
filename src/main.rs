#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]

mod app;
mod catalog;
mod cyrillic_ext_c;
mod glyph_outlines { include!(concat!(env!("OUT_DIR"), "/glyph_outlines.rs")); }
mod modifier_outlines { include!(concat!(env!("OUT_DIR"), "/modifier_outlines.rs")); }
mod modifier_block_outlines { include!(concat!(env!("OUT_DIR"), "/modifier_block_outlines.rs")); }
mod renderer;
mod unicode_names;

fn main() {
    if let Err(error) = app::run() {
        app::show_startup_error(&format!("Не удалось запустить Unicode Tray.\n\n{error}"));
    }
}