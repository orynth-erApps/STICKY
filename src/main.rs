#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    collections::{HashMap, HashSet},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, Ordering},
    },
};

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use axum::{
    Json, Router,
    extract::{
        Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use base64::Engine;
use eframe::egui;
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use rand::rngs::OsRng;
use rusqlite::{Connection, OptionalExtension, params};
use tokio::{runtime::Handle, sync::broadcast};
use uuid::Uuid;

mod app;
mod commands;
mod network;
mod security;
mod storage;
mod ui;

pub(crate) use app::state::*;
pub(crate) use app::{animations::*, config::*};
pub(crate) use commands::*;
pub(crate) use network::*;
pub(crate) use security::*;
pub(crate) use storage::*;
pub(crate) use ui::{buttons::*, dialogs::*, i18n::*, theme::*};

#[cfg(test)]
mod tests;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default()
}

fn install_ui_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let proportional_fallback = fonts
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let monospace_fallback = fonts
        .families
        .get(&egui::FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    let mut regular = proportional_fallback.clone();
    let mut medium = proportional_fallback;
    let mut mono = monospace_fallback;
    if let Some(windows_dir) = std::env::var_os("WINDIR").map(PathBuf::from) {
        let font_dir = windows_dir.join("Fonts");
        let regular_path = font_dir.join("segoeui.ttf");
        match std::fs::read(&regular_path) {
            Ok(data) => {
                fonts.font_data.insert(
                    "sticky-segoe-regular".to_owned(),
                    Arc::new(egui::FontData::from_owned(data)),
                );
                regular.insert(0, "sticky-segoe-regular".to_owned());
            }
            Err(error) => eprintln!(
                "Sticky: couldn't load {}; using the built-in proportional font: {error}",
                regular_path.display()
            ),
        }
        let medium_path = font_dir.join("segoeuisb.ttf");
        let bold_path = font_dir.join("segoeuib.ttf");
        match std::fs::read(&medium_path).or_else(|medium_error| {
            std::fs::read(&bold_path).map_err(|bold_error| {
                eprintln!(
                    "Sticky: couldn't load {} ({medium_error}) or {} ({bold_error})",
                    medium_path.display(),
                    bold_path.display()
                );
                bold_error
            })
        }) {
            Ok(data) => {
                fonts.font_data.insert(
                    "sticky-segoe-medium".to_owned(),
                    Arc::new(egui::FontData::from_owned(data)),
                );
                medium.insert(0, "sticky-segoe-medium".to_owned());
            }
            Err(_) => {
                for name in regular.iter().rev() {
                    if !medium.contains(name) {
                        medium.insert(1, name.clone());
                    }
                }
            }
        }
        let mono_path = font_dir.join("CascadiaMono.ttf");
        match std::fs::read(&mono_path) {
            Ok(data) => {
                fonts.font_data.insert(
                    "sticky-cascadia-mono".to_owned(),
                    Arc::new(egui::FontData::from_owned(data)),
                );
                mono.insert(0, "sticky-cascadia-mono".to_owned());
            }
            Err(error) => eprintln!(
                "Sticky: couldn't load {}; using the built-in monospace font: {error}",
                mono_path.display()
            ),
        }
    }
    fonts.families.insert(
        egui::FontFamily::Name("Sticky Sans".into()),
        regular.clone(),
    );
    fonts
        .families
        .insert(egui::FontFamily::Name("Sticky Medium".into()), medium);
    fonts
        .families
        .insert(egui::FontFamily::Name("Sticky Mono".into()), mono.clone());
    fonts
        .families
        .insert(egui::FontFamily::Proportional, regular);
    fonts.families.insert(egui::FontFamily::Monospace, mono);
    ctx.set_fonts(fonts);
}

fn parse_color(value: &str) -> egui::Color32 {
    let hex = value.trim_start_matches('#');
    if hex.len() == 6
        && let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&hex[0..2], 16),
            u8::from_str_radix(&hex[2..4], 16),
            u8::from_str_radix(&hex[4..6], 16),
        )
    {
        return egui::Color32::from_rgb(r, g, b);
    }
    egui::Color32::from_rgb(255, 240, 168)
}

fn sticker_display_color(value: &str) -> egui::Color32 {
    let color = parse_color(value);
    if value.eq_ignore_ascii_case("#FFFFFF") || value.eq_ignore_ascii_case("#000000") {
        return color;
    }
    if dark_theme_enabled() {
        let surface = ui_surface_container_high();
        let blend =
            |note: u8, surface: u8| ((u16::from(note) * 28 + u16::from(surface) * 72) / 100) as u8;
        egui::Color32::from_rgb(
            blend(color.r(), surface.r()),
            blend(color.g(), surface.g()),
            blend(color.b(), surface.b()),
        )
    } else {
        color
    }
}

fn sticker_text_color(value: &str) -> egui::Color32 {
    if value.eq_ignore_ascii_case("#FFFFFF") {
        egui::Color32::from_rgb(10, 10, 10)
    } else if value.eq_ignore_ascii_case("#000000") {
        egui::Color32::WHITE
    } else {
        ui_on_surface()
    }
}

fn sticker_colors() -> [(&'static str, &'static str); 8] {
    [
        ("Солнечный", "#FFE58F"),
        ("Розовый", "#F6CED5"),
        ("Мятный", "#C7E7CF"),
        ("Голубой", "#C8E2F3"),
        ("Лавандовый", "#DED5F1"),
        ("Персиковый", "#F7D6BA"),
        ("Белый", "#FFFFFF"),
        ("Чёрный", "#000000"),
    ]
}

fn sticker_color_swatch_row(
    ui: &mut egui::Ui,
    selected_color: &str,
    size: f32,
) -> Option<&'static str> {
    let mut chosen = None;
    let cell_width = ui.available_width() / sticker_colors().len() as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (name, value) in sticker_colors() {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(cell_width, size), egui::Sense::click());
            let center = rect.center();
            let radius = size * 0.5 - 1.0;
            ui.painter()
                .circle_filled(center, radius, sticker_display_color(value));
            ui.painter().circle_stroke(
                center,
                radius,
                egui::Stroke::new(
                    if selected_color == value { 2.0 } else { 1.0 },
                    if selected_color == value {
                        ui_primary()
                    } else {
                        ui_outline_variant()
                    },
                ),
            );
            if response.on_hover_text(name).clicked() {
                chosen = Some(value);
            }
        }
    });
    chosen
}

fn encode_sticker_photo(bytes: &[u8]) -> Result<String, String> {
    let image = decode_sticker_image(bytes)?;
    let thumbnail = if image.width() > 1100 || image.height() > 900 {
        image.thumbnail(1100, 900)
    } else {
        image
    };
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82)
        .encode_image(&thumbnail)
        .map_err(|error| error.to_string())?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(jpeg);
    if encoded.len() > MAX_STICKER_IMAGE_DATA {
        return Err("Фото слишком сложное для хранения. Выберите изображение поменьше.".to_owned());
    }
    Ok(encoded)
}

fn decode_sticker_image(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12_000);
    limits.max_image_height = Some(12_000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    reader.decode().map_err(|error| error.to_string())
}

fn sticker_photo_size(texture: &egui::TextureHandle, available_width: f32) -> egui::Vec2 {
    let [width, height] = texture.resolution();
    let source_size = egui::vec2(width as f32, height as f32);
    let scale = (available_width.max(1.0) / source_size.x).min(108.0 / source_size.y);
    source_size * scale
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app_logo = image::load_from_memory(include_bytes!("../assets/sticky_logo.png"))?.to_rgba8();
    let undo_icon = image::load_from_memory(include_bytes!("../assets/undo_arrow.png"))?.to_rgba8();
    let marker_bulb =
        image::load_from_memory(include_bytes!("../assets/marker_bulb.png"))?.to_rgba8();
    let locked_badge =
        image::load_from_memory(include_bytes!("../assets/locked_badge.png"))?.to_rgba8();
    let minimalist_style_icon =
        image::load_from_memory(include_bytes!("../assets/style_minimalist.png"))?.to_rgba8();
    let terminal_style_icon =
        image::load_from_memory(include_bytes!("../assets/style_terminal.png"))?.to_rgba8();
    let (lock_width, lock_height) = locked_badge.dimensions();
    let mut lock_pixels = locked_badge.as_raw().clone();
    for pixel in lock_pixels.chunks_exact_mut(4) {
        pixel[..3].fill(255);
    }
    let (icon_width, icon_height) = undo_icon.dimensions();
    let mut undo_pixels = undo_icon.as_raw().clone();
    for pixel in undo_pixels.chunks_exact_mut(4) {
        pixel[..3].fill(255);
    }
    let mut redo_pixels = undo_pixels.clone();
    for y in 0..icon_height as usize {
        for x in 0..icon_width as usize {
            let source = (y * icon_width as usize + x) * 4;
            let mirrored = (y * icon_width as usize + (icon_width as usize - 1 - x)) * 4;
            redo_pixels[source..source + 4].copy_from_slice(&undo_pixels[mirrored..mirrored + 4]);
        }
    }
    let data_dir = std::env::var_os("STICKY_DATA_DIR")
        .map(PathBuf::from)
        .or_else(dirs_data_dir)
        .ok_or("Не удалось определить папку для данных Sticky")?;
    let database = data_dir.join("sticky.sqlite3");
    if let Some(preferences) = load_ui_preferences_file(&database)? {
        set_ui_style(preferences.style);
        set_dark_theme_enabled(preferences.dark_theme);
        set_luma_glass_effects_enabled(preferences.luma_glass_effects_enabled);
    }
    let (updates, _) = broadcast::channel(128);
    let state = AppState {
        inner: Arc::new(Inner {
            database,
            database_ready: AtomicBool::new(false),
            password_hash: RwLock::new(None),
            room_password_hash: RwLock::new(None),
            shared_room: RwLock::new(None),
            tokens: Mutex::new(HashSet::new()),
            updates,
            lan_enabled: AtomicBool::new(false),
            mdns: Mutex::new(None),
            server_task: Mutex::new(None),
        }),
    };
    let runtime = start_api_server(state.clone()).map_err(std::io::Error::other)?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("Sticky — ideas board")
            .with_icon(Arc::new(egui::IconData {
                rgba: app_logo.as_raw().clone(),
                width: app_logo.width(),
                height: app_logo.height(),
            })),
        ..Default::default()
    };
    eframe::run_native(
        "Sticky",
        options,
        Box::new(move |creation| {
            install_ui_fonts(&creation.egui_ctx);
            apply_workspace_visuals(&creation.egui_ctx, dark_theme_enabled());
            let app_logo_texture = creation.egui_ctx.load_texture(
                "sticky-app-logo",
                egui::ColorImage::from_rgba_unmultiplied(
                    [app_logo.width() as usize, app_logo.height() as usize],
                    app_logo.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            );
            let undo_icon_texture = creation.egui_ctx.load_texture(
                "sticky-undo-icon",
                egui::ColorImage::from_rgba_unmultiplied(
                    [icon_width as usize, icon_height as usize],
                    &undo_pixels,
                ),
                egui::TextureOptions::LINEAR,
            );
            let redo_icon_texture = creation.egui_ctx.load_texture(
                "sticky-redo-icon",
                egui::ColorImage::from_rgba_unmultiplied(
                    [icon_width as usize, icon_height as usize],
                    &redo_pixels,
                ),
                egui::TextureOptions::LINEAR,
            );
            let marker_bulb_texture = creation.egui_ctx.load_texture(
                "sticky-marker-bulb",
                egui::ColorImage::from_rgba_unmultiplied(
                    [marker_bulb.width() as usize, marker_bulb.height() as usize],
                    marker_bulb.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            );
            let locked_badge_texture = creation.egui_ctx.load_texture(
                "sticky-locked-badge",
                egui::ColorImage::from_rgba_unmultiplied(
                    [lock_width as usize, lock_height as usize],
                    &lock_pixels,
                ),
                egui::TextureOptions::LINEAR,
            );
            let minimalist_style_texture = creation.egui_ctx.load_texture(
                "sticky-style-minimalist",
                egui::ColorImage::from_rgba_unmultiplied(
                    [
                        minimalist_style_icon.width() as usize,
                        minimalist_style_icon.height() as usize,
                    ],
                    minimalist_style_icon.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            );
            let terminal_style_texture = creation.egui_ctx.load_texture(
                "sticky-style-terminal",
                egui::ColorImage::from_rgba_unmultiplied(
                    [
                        terminal_style_icon.width() as usize,
                        terminal_style_icon.height() as usize,
                    ],
                    terminal_style_icon.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            );
            Ok(Box::new(StickyApp::new(
                state,
                runtime,
                app_logo_texture,
                undo_icon_texture,
                redo_icon_texture,
                marker_bulb_texture,
                locked_badge_texture,
                minimalist_style_texture,
                terminal_style_texture,
            )))
        }),
    )?;
    Ok(())
}

fn dirs_data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|path| path.join("Sticky"))
}
