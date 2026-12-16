use crate::{UI_DARK_THEME, UI_STYLE};
use eframe::egui;
use std::sync::atomic::Ordering;

const WHITE: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
const BLACK: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
const TERMINAL_TEXT: egui::Color32 = egui::Color32::from_rgb(17, 17, 17);
const TERMINAL_MUTED: egui::Color32 = egui::Color32::from_rgb(115, 115, 115);
const TERMINAL_DARK_TEXT: egui::Color32 = egui::Color32::from_rgb(245, 245, 245);
const TERMINAL_DARK_MUTED: egui::Color32 = egui::Color32::from_rgb(163, 163, 163);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UiStyle {
    Terminal,
    Minimalist,
    LumaGlass,
}

impl UiStyle {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Minimalist => "minimalist",
            Self::LumaGlass => "luma_glass",
        }
    }

    pub(crate) fn from_code(value: &str) -> Self {
        match value {
            "terminal" => Self::Terminal,
            "luma_glass" => Self::LumaGlass,
            _ => Self::Minimalist,
        }
    }
}

pub(crate) fn ui_style() -> UiStyle {
    match UI_STYLE.load(Ordering::Relaxed) {
        1 => UiStyle::Terminal,
        3 => UiStyle::LumaGlass,
        _ => UiStyle::Minimalist,
    }
}

pub(crate) fn ui_corner_radius() -> u8 {
    match ui_style() {
        UiStyle::Terminal => 2,
        UiStyle::Minimalist => 8,
        UiStyle::LumaGlass => 16,
    }
}

pub(crate) fn is_luma_glass() -> bool {
    ui_style() == UiStyle::LumaGlass
}

pub(crate) fn ui_window_title(title: &str) -> String {
    if ui_style() == UiStyle::Terminal {
        format!("STICKY / {}", title.to_uppercase())
    } else {
        title.to_owned()
    }
}

pub(crate) fn ui_dialog_frame(fill: egui::Color32, margin: i8) -> egui::Frame {
    let terminal = ui_style() == UiStyle::Terminal;
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(
            if terminal { 1.0 } else { 0.6 },
            ui_outline_variant(),
        ))
        .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
        .inner_margin(egui::Margin::same(margin))
}

pub(crate) fn set_ui_style(style: UiStyle) {
    let style_id = match style {
        UiStyle::Terminal => 1,
        UiStyle::Minimalist => 2,
        UiStyle::LumaGlass => 3,
    };
    UI_STYLE.store(style_id, Ordering::Relaxed);
}

pub(crate) fn dark_theme_enabled() -> bool {
    UI_DARK_THEME.load(Ordering::Relaxed)
}

pub(crate) fn set_dark_theme_enabled(enabled: bool) {
    UI_DARK_THEME.store(enabled, Ordering::Relaxed);
}

pub(crate) fn luma_glass_effects_enabled() -> bool {
    crate::LUMA_GLASS_EFFECTS_ENABLED.load(Ordering::Relaxed)
}

pub(crate) fn set_luma_glass_effects_enabled(enabled: bool) {
    crate::LUMA_GLASS_EFFECTS_ENABLED.store(enabled, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
pub(crate) struct UiPalette {
    pub(crate) primary: egui::Color32,
    pub(crate) on_primary: egui::Color32,
    pub(crate) primary_container: egui::Color32,
    pub(crate) on_primary_container: egui::Color32,
    pub(crate) secondary: egui::Color32,
    pub(crate) on_secondary: egui::Color32,
    pub(crate) secondary_container: egui::Color32,
    pub(crate) on_secondary_container: egui::Color32,
    pub(crate) tertiary: egui::Color32,
    pub(crate) on_tertiary: egui::Color32,
    pub(crate) tertiary_container: egui::Color32,
    pub(crate) on_tertiary_container: egui::Color32,
    pub(crate) surface: egui::Color32,
    pub(crate) surface_container_low: egui::Color32,
    pub(crate) surface_container: egui::Color32,
    pub(crate) surface_container_high: egui::Color32,
    pub(crate) surface_container_highest: egui::Color32,
    pub(crate) on_surface: egui::Color32,
    pub(crate) on_surface_variant: egui::Color32,
    pub(crate) outline: egui::Color32,
    pub(crate) outline_variant: egui::Color32,
    pub(crate) background: egui::Color32,
    pub(crate) error: egui::Color32,
    pub(crate) error_container: egui::Color32,
    pub(crate) on_error_container: egui::Color32,
}

fn terminal_palette(dark: bool) -> UiPalette {
    if dark {
        UiPalette {
            primary: TERMINAL_DARK_TEXT,
            on_primary: TERMINAL_TEXT,
            primary_container: TERMINAL_DARK_TEXT,
            on_primary_container: TERMINAL_TEXT,
            secondary: TERMINAL_DARK_MUTED,
            on_secondary: TERMINAL_TEXT,
            secondary_container: egui::Color32::from_rgb(38, 38, 38),
            on_secondary_container: TERMINAL_DARK_TEXT,
            tertiary: TERMINAL_DARK_MUTED,
            on_tertiary: TERMINAL_TEXT,
            tertiary_container: egui::Color32::from_rgb(38, 38, 38),
            on_tertiary_container: TERMINAL_DARK_TEXT,
            surface: BLACK,
            surface_container_low: BLACK,
            surface_container: egui::Color32::from_rgb(18, 18, 18),
            surface_container_high: egui::Color32::from_rgb(26, 26, 26),
            surface_container_highest: egui::Color32::from_rgb(34, 34, 34),
            on_surface: TERMINAL_DARK_TEXT,
            on_surface_variant: TERMINAL_DARK_MUTED,
            outline: TERMINAL_DARK_MUTED,
            outline_variant: egui::Color32::from_rgb(45, 45, 45),
            background: BLACK,
            error: TERMINAL_DARK_TEXT,
            error_container: egui::Color32::from_rgb(38, 38, 38),
            on_error_container: TERMINAL_DARK_TEXT,
        }
    } else {
        UiPalette {
            primary: TERMINAL_TEXT,
            on_primary: WHITE,
            primary_container: TERMINAL_TEXT,
            on_primary_container: WHITE,
            secondary: TERMINAL_MUTED,
            on_secondary: WHITE,
            secondary_container: egui::Color32::from_rgb(245, 245, 245),
            on_secondary_container: TERMINAL_TEXT,
            tertiary: TERMINAL_MUTED,
            on_tertiary: WHITE,
            tertiary_container: egui::Color32::from_rgb(245, 245, 245),
            on_tertiary_container: TERMINAL_TEXT,
            surface: WHITE,
            surface_container_low: WHITE,
            surface_container: WHITE,
            surface_container_high: WHITE,
            surface_container_highest: WHITE,
            on_surface: TERMINAL_TEXT,
            on_surface_variant: TERMINAL_MUTED,
            outline: TERMINAL_MUTED,
            outline_variant: egui::Color32::from_rgb(229, 229, 229),
            background: WHITE,
            error: TERMINAL_TEXT,
            error_container: TERMINAL_TEXT,
            on_error_container: WHITE,
        }
    }
}

fn minimalist_palette(dark: bool) -> UiPalette {
    if dark {
        UiPalette {
            primary: egui::Color32::from_rgb(245, 245, 245),
            on_primary: egui::Color32::from_rgb(24, 24, 24),
            primary_container: egui::Color32::from_rgb(38, 38, 38),
            on_primary_container: egui::Color32::from_rgb(245, 245, 245),
            secondary: egui::Color32::from_rgb(170, 170, 170),
            on_secondary: egui::Color32::from_rgb(24, 24, 24),
            secondary_container: egui::Color32::from_rgb(29, 29, 29),
            on_secondary_container: egui::Color32::from_rgb(238, 238, 238),
            tertiary: egui::Color32::from_rgb(170, 170, 170),
            on_tertiary: egui::Color32::from_rgb(24, 24, 24),
            tertiary_container: egui::Color32::from_rgb(29, 29, 29),
            on_tertiary_container: egui::Color32::from_rgb(238, 238, 238),
            surface: egui::Color32::from_rgb(13, 13, 13),
            surface_container_low: egui::Color32::from_rgb(17, 17, 17),
            surface_container: egui::Color32::from_rgb(21, 21, 21),
            surface_container_high: egui::Color32::from_rgb(29, 29, 29),
            surface_container_highest: egui::Color32::from_rgb(37, 37, 37),
            on_surface: egui::Color32::from_rgb(242, 242, 242),
            on_surface_variant: egui::Color32::from_rgb(164, 164, 164),
            outline: egui::Color32::from_rgb(104, 104, 104),
            outline_variant: egui::Color32::from_rgb(42, 42, 42),
            background: egui::Color32::from_rgb(8, 8, 8),
            error: egui::Color32::from_rgb(230, 230, 230),
            error_container: egui::Color32::from_rgb(34, 34, 34),
            on_error_container: egui::Color32::from_rgb(245, 245, 245),
        }
    } else {
        UiPalette {
            primary: egui::Color32::from_rgb(17, 17, 17),
            on_primary: WHITE,
            primary_container: egui::Color32::from_rgb(235, 235, 235),
            on_primary_container: egui::Color32::from_rgb(17, 17, 17),
            secondary: egui::Color32::from_rgb(92, 92, 92),
            on_secondary: WHITE,
            secondary_container: egui::Color32::from_rgb(243, 243, 243),
            on_secondary_container: egui::Color32::from_rgb(38, 38, 38),
            tertiary: egui::Color32::from_rgb(92, 92, 92),
            on_tertiary: WHITE,
            tertiary_container: egui::Color32::from_rgb(243, 243, 243),
            on_tertiary_container: egui::Color32::from_rgb(38, 38, 38),
            surface: WHITE,
            surface_container_low: egui::Color32::from_rgb(252, 252, 252),
            surface_container: egui::Color32::from_rgb(247, 247, 247),
            surface_container_high: egui::Color32::from_rgb(242, 242, 242),
            surface_container_highest: egui::Color32::from_rgb(234, 234, 234),
            on_surface: egui::Color32::from_rgb(17, 17, 17),
            on_surface_variant: egui::Color32::from_rgb(92, 92, 92),
            outline: egui::Color32::from_rgb(128, 128, 128),
            outline_variant: egui::Color32::from_rgb(229, 229, 229),
            background: egui::Color32::from_rgb(250, 250, 250),
            error: egui::Color32::from_rgb(17, 17, 17),
            error_container: egui::Color32::from_rgb(235, 235, 235),
            on_error_container: egui::Color32::from_rgb(17, 17, 17),
        }
    }
}

fn luma_glass_palette(dark: bool) -> UiPalette {
    if dark {
        UiPalette {
            primary: egui::Color32::from_rgb(240, 245, 252),
            on_primary: egui::Color32::from_rgb(22, 30, 42),
            primary_container: egui::Color32::from_rgba_unmultiplied(224, 236, 250, 54),
            on_primary_container: egui::Color32::from_rgb(242, 247, 253),
            secondary: egui::Color32::from_rgb(182, 198, 216),
            on_secondary: egui::Color32::from_rgb(24, 34, 48),
            secondary_container: egui::Color32::from_rgba_unmultiplied(214, 229, 248, 38),
            on_secondary_container: egui::Color32::from_rgb(228, 237, 247),
            tertiary: egui::Color32::from_rgb(172, 190, 211),
            on_tertiary: egui::Color32::from_rgb(22, 30, 42),
            tertiary_container: egui::Color32::from_rgba_unmultiplied(196, 216, 240, 34),
            on_tertiary_container: egui::Color32::from_rgb(230, 239, 249),
            surface: egui::Color32::from_rgba_unmultiplied(31, 42, 57, 226),
            surface_container_low: egui::Color32::from_rgba_unmultiplied(204, 222, 244, 18),
            surface_container: egui::Color32::from_rgba_unmultiplied(204, 222, 244, 27),
            surface_container_high: egui::Color32::from_rgba_unmultiplied(204, 222, 244, 39),
            surface_container_highest: egui::Color32::from_rgba_unmultiplied(204, 222, 244, 52),
            on_surface: egui::Color32::from_rgb(240, 245, 251),
            on_surface_variant: egui::Color32::from_rgb(179, 193, 210),
            outline: egui::Color32::from_rgba_unmultiplied(222, 235, 250, 122),
            outline_variant: egui::Color32::from_rgba_unmultiplied(220, 234, 250, 62),
            background: egui::Color32::from_rgb(15, 23, 35),
            error: egui::Color32::from_rgb(255, 190, 185),
            error_container: egui::Color32::from_rgba_unmultiplied(119, 53, 56, 170),
            on_error_container: egui::Color32::from_rgb(255, 238, 235),
        }
    } else {
        UiPalette {
            primary: egui::Color32::from_rgb(39, 57, 78),
            on_primary: egui::Color32::WHITE,
            primary_container: egui::Color32::from_rgba_unmultiplied(79, 111, 149, 48),
            on_primary_container: egui::Color32::from_rgb(30, 48, 69),
            secondary: egui::Color32::from_rgb(78, 99, 123),
            on_secondary: egui::Color32::WHITE,
            secondary_container: egui::Color32::from_rgba_unmultiplied(105, 132, 165, 34),
            on_secondary_container: egui::Color32::from_rgb(38, 57, 79),
            tertiary: egui::Color32::from_rgb(89, 109, 133),
            on_tertiary: egui::Color32::WHITE,
            tertiary_container: egui::Color32::from_rgba_unmultiplied(118, 145, 177, 30),
            on_tertiary_container: egui::Color32::from_rgb(41, 60, 82),
            surface: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 230),
            surface_container_low: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 135),
            surface_container: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 166),
            surface_container_high: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 199),
            surface_container_highest: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 224),
            on_surface: egui::Color32::from_rgb(27, 41, 58),
            on_surface_variant: egui::Color32::from_rgb(80, 99, 121),
            outline: egui::Color32::from_rgba_unmultiplied(72, 94, 120, 110),
            outline_variant: egui::Color32::from_rgba_unmultiplied(94, 118, 147, 62),
            background: egui::Color32::from_rgb(231, 238, 247),
            error: egui::Color32::from_rgb(145, 49, 51),
            error_container: egui::Color32::from_rgba_unmultiplied(241, 208, 207, 220),
            on_error_container: egui::Color32::from_rgb(88, 30, 34),
        }
    }
}

pub(crate) fn ui_palette_for(style: UiStyle, dark: bool) -> UiPalette {
    match style {
        UiStyle::Terminal => terminal_palette(dark),
        UiStyle::Minimalist => minimalist_palette(dark),
        UiStyle::LumaGlass => luma_glass_palette(dark),
    }
}

pub(crate) fn ui_palette(dark: bool) -> UiPalette {
    ui_palette_for(ui_style(), dark)
}

pub(crate) fn ui_colors() -> UiPalette {
    ui_palette(dark_theme_enabled())
}

pub(crate) fn ui_text_style(role: &'static str) -> egui::TextStyle {
    egui::TextStyle::Name(role.into())
}

pub(crate) fn ui_font_regular() -> egui::FontFamily {
    font_regular_for(ui_style())
}

fn font_regular_for(style: UiStyle) -> egui::FontFamily {
    match style {
        UiStyle::Terminal => egui::FontFamily::Name("Sticky Mono".into()),
        UiStyle::Minimalist | UiStyle::LumaGlass => egui::FontFamily::Name("Sticky Sans".into()),
    }
}

pub(crate) fn ui_font_medium() -> egui::FontFamily {
    font_medium_for(ui_style())
}

fn font_medium_for(style: UiStyle) -> egui::FontFamily {
    match style {
        UiStyle::Terminal => egui::FontFamily::Name("Sticky Mono".into()),
        UiStyle::Minimalist | UiStyle::LumaGlass => egui::FontFamily::Name("Sticky Medium".into()),
    }
}

pub(crate) fn ui_primary() -> egui::Color32 {
    ui_colors().primary
}

pub(crate) fn ui_on_primary() -> egui::Color32 {
    ui_colors().on_primary
}

pub(crate) fn ui_primary_container() -> egui::Color32 {
    ui_colors().primary_container
}

pub(crate) fn ui_on_primary_container() -> egui::Color32 {
    ui_colors().on_primary_container
}

pub(crate) fn ui_secondary() -> egui::Color32 {
    ui_colors().secondary
}

pub(crate) fn ui_on_secondary() -> egui::Color32 {
    ui_colors().on_secondary
}

pub(crate) fn ui_secondary_container() -> egui::Color32 {
    ui_colors().secondary_container
}

pub(crate) fn ui_on_secondary_container() -> egui::Color32 {
    ui_colors().on_secondary_container
}

pub(crate) fn ui_tertiary() -> egui::Color32 {
    ui_colors().tertiary
}

pub(crate) fn ui_on_tertiary() -> egui::Color32 {
    ui_colors().on_tertiary
}

pub(crate) fn ui_tertiary_container() -> egui::Color32 {
    ui_colors().tertiary_container
}

pub(crate) fn ui_on_tertiary_container() -> egui::Color32 {
    ui_colors().on_tertiary_container
}

pub(crate) fn ui_on_surface() -> egui::Color32 {
    ui_colors().on_surface
}

pub(crate) fn ui_on_surface_variant() -> egui::Color32 {
    ui_colors().on_surface_variant
}

pub(crate) fn ui_surface() -> egui::Color32 {
    ui_colors().surface
}

pub(crate) fn ui_surface_container_low() -> egui::Color32 {
    ui_colors().surface_container_low
}

pub(crate) fn ui_surface_container() -> egui::Color32 {
    ui_colors().surface_container
}

pub(crate) fn ui_surface_container_high() -> egui::Color32 {
    ui_colors().surface_container_high
}

pub(crate) fn ui_surface_container_highest() -> egui::Color32 {
    ui_colors().surface_container_highest
}

pub(crate) fn ui_outline() -> egui::Color32 {
    ui_colors().outline
}

pub(crate) fn ui_outline_variant() -> egui::Color32 {
    ui_colors().outline_variant
}

pub(crate) fn ui_app_background() -> egui::Color32 {
    ui_colors().background
}

pub(crate) fn ui_error() -> egui::Color32 {
    ui_colors().error
}

pub(crate) fn ui_error_container() -> egui::Color32 {
    ui_colors().error_container
}

pub(crate) fn ui_on_error_container() -> egui::Color32 {
    ui_colors().on_error_container
}

pub(crate) fn ui_wall_surface() -> egui::Color32 {
    match ui_style() {
        UiStyle::Terminal => BLACK,
        UiStyle::Minimalist => ui_surface(),
        UiStyle::LumaGlass => ui_app_background(),
    }
}

pub(crate) fn ui_blend(from: egui::Color32, to: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
        channel(from.a(), to.a()),
    )
}

fn apply_minimalist_visuals(ctx: &egui::Context, dark: bool) {
    let palette = minimalist_palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = palette.surface;
    visuals.window_fill = palette.surface;
    visuals.window_corner_radius = egui::CornerRadius::same(8);
    visuals.window_stroke = egui::Stroke::new(0.7, palette.outline_variant);
    visuals.window_shadow = egui::epaint::Shadow::default();
    visuals.menu_corner_radius = egui::CornerRadius::same(8);
    visuals.extreme_bg_color = palette.background;
    visuals.text_edit_bg_color = Some(palette.surface_container_low);
    visuals.weak_text_color = Some(palette.on_surface_variant);
    visuals.faint_bg_color = palette.surface_container_low;
    visuals.selection.bg_fill = palette.primary_container;
    visuals.selection.stroke.color = palette.on_primary_container;
    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(0.7, palette.outline_variant);
    visuals.widgets.noninteractive.fg_stroke.color = palette.on_surface;
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.inactive.fg_stroke.color = palette.on_surface;
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.hovered.weak_bg_fill = palette.surface_container_high;
    visuals.widgets.hovered.bg_fill = palette.surface_container_high;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(0.7, palette.outline_variant);
    visuals.widgets.hovered.fg_stroke.color = palette.on_surface;
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.active.weak_bg_fill = palette.primary_container;
    visuals.widgets.active.bg_fill = palette.primary_container;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.outline);
    visuals.widgets.active.fg_stroke.color = palette.on_primary_container;
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
    visuals.widgets.open.weak_bg_fill = palette.surface_container_high;
    visuals.widgets.open.bg_fill = palette.surface_container_high;
    visuals.widgets.open.fg_stroke.color = palette.on_surface;
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(8);
    visuals.popup_shadow = egui::epaint::Shadow::default();
    visuals.button_frame = false;
    ctx.set_visuals(visuals);
}

fn apply_terminal_visuals(ctx: &egui::Context, dark: bool) {
    let palette = terminal_palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = palette.surface;
    visuals.window_fill = palette.surface;
    visuals.window_corner_radius = egui::CornerRadius::same(2);
    visuals.window_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.window_shadow = egui::epaint::Shadow::default();
    visuals.menu_corner_radius = egui::CornerRadius::same(2);
    visuals.extreme_bg_color = palette.background;
    visuals.text_edit_bg_color = Some(palette.surface);
    visuals.weak_text_color = Some(palette.on_surface_variant);
    visuals.faint_bg_color = palette.surface_container_low;
    visuals.selection.bg_fill = palette.primary_container;
    visuals.selection.stroke.color = palette.on_primary_container;
    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke.color = palette.outline_variant;
    visuals.widgets.noninteractive.fg_stroke.color = palette.on_surface;
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_fill = palette.surface;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.widgets.inactive.fg_stroke.color = palette.on_surface;
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.hovered.weak_bg_fill = palette.secondary_container;
    visuals.widgets.hovered.bg_fill = palette.secondary_container;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, palette.outline);
    visuals.widgets.hovered.fg_stroke.color = palette.on_surface;
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.active.weak_bg_fill = palette.primary_container;
    visuals.widgets.active.bg_fill = palette.primary_container;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.primary);
    visuals.widgets.active.fg_stroke.color = palette.on_primary_container;
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(2);
    visuals.widgets.open.weak_bg_fill = palette.secondary_container;
    visuals.widgets.open.bg_fill = palette.surface_container_high;
    visuals.widgets.open.fg_stroke.color = palette.on_surface;
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(2);
    visuals.popup_shadow = egui::epaint::Shadow::default();
    visuals.button_frame = false;
    ctx.set_visuals(visuals);
}

fn apply_luma_glass_visuals(ctx: &egui::Context, dark: bool) {
    let palette = luma_glass_palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = palette.background;
    visuals.window_fill = palette.surface;
    visuals.window_corner_radius = egui::CornerRadius::same(16);
    visuals.window_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.window_shadow = egui::epaint::Shadow::default();
    visuals.menu_corner_radius = egui::CornerRadius::same(14);
    visuals.extreme_bg_color = palette.background;
    visuals.text_edit_bg_color = Some(palette.surface_container_low);
    visuals.weak_text_color = Some(palette.on_surface_variant);
    visuals.faint_bg_color = palette.surface_container_low;
    visuals.selection.bg_fill = palette.primary_container;
    visuals.selection.stroke.color = palette.on_primary_container;
    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.widgets.noninteractive.fg_stroke.color = palette.on_surface;
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(14);
    visuals.widgets.inactive.weak_bg_fill = palette.surface_container_low;
    visuals.widgets.inactive.bg_fill = palette.surface_container_low;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.widgets.inactive.fg_stroke.color = palette.on_surface;
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);
    visuals.widgets.hovered.weak_bg_fill = palette.surface_container_high;
    visuals.widgets.hovered.bg_fill = palette.surface_container_high;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, palette.outline);
    visuals.widgets.hovered.fg_stroke.color = palette.on_surface;
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);
    visuals.widgets.active.weak_bg_fill = palette.surface_container_highest;
    visuals.widgets.active.bg_fill = palette.surface_container_highest;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, palette.outline);
    visuals.widgets.active.fg_stroke.color = palette.on_surface;
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);
    visuals.widgets.open.weak_bg_fill = palette.surface_container_high;
    visuals.widgets.open.bg_fill = palette.surface_container_high;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, palette.outline_variant);
    visuals.widgets.open.fg_stroke.color = palette.on_surface;
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(12);
    visuals.popup_shadow = egui::epaint::Shadow::default();
    visuals.button_frame = true;
    ctx.set_visuals(visuals);
}

pub(crate) fn apply_visuals_for_style(ctx: &egui::Context, dark: bool, style_variant: UiStyle) {
    match style_variant {
        UiStyle::Terminal => apply_terminal_visuals(ctx, dark),
        UiStyle::Minimalist => apply_minimalist_visuals(ctx, dark),
        UiStyle::LumaGlass => apply_luma_glass_visuals(ctx, dark),
    }
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            match style_variant {
                UiStyle::Terminal => {
                    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
                    style.spacing.button_padding = egui::vec2(10.0, 6.0);
                    style.spacing.interact_size = egui::vec2(32.0, 32.0);
                    style.animation_time = 0.1;
                }
                UiStyle::Minimalist => {
                    style.spacing.item_spacing = egui::vec2(7.0, 6.0);
                    style.spacing.button_padding = egui::vec2(10.0, 6.0);
                    style.spacing.interact_size = egui::vec2(36.0, 36.0);
                    style.animation_time = 0.12;
                }
                UiStyle::LumaGlass => {
                    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
                    style.spacing.button_padding = egui::vec2(12.0, 7.0);
                    style.spacing.interact_size = egui::vec2(38.0, 38.0);
                    style.animation_time = 0.18;
                }
            }
            let regular = font_regular_for(style_variant);
            let medium = font_medium_for(style_variant);
            let (
                display_large,
                display_medium,
                display_small,
                headline_large,
                headline_medium,
                headline_small,
                title_large,
                title_medium,
                title_small,
                body_large,
                body_medium,
                body_small,
                label_large,
                label_medium,
                label_small,
            ) = match style_variant {
                UiStyle::Terminal => (
                    32.0, 28.0, 24.0, 24.0, 20.0, 18.0, 17.0, 15.0, 14.0, 15.0, 14.0, 13.0, 13.0,
                    12.0, 11.0,
                ),
                UiStyle::Minimalist => (
                    34.0, 30.0, 26.0, 25.0, 21.0, 18.0, 18.0, 15.0, 13.0, 14.0, 13.0, 12.0, 12.0,
                    11.0, 10.0,
                ),
                UiStyle::LumaGlass => (
                    36.0, 31.0, 27.0, 26.0, 22.0, 19.0, 19.0, 16.0, 14.0, 15.0, 14.0, 12.0, 13.0,
                    12.0, 11.0,
                ),
            };
            for (text_style, size, family) in [
                (egui::TextStyle::Body, body_medium, regular.clone()),
                (egui::TextStyle::Button, 14.0, medium.clone()),
                (egui::TextStyle::Heading, headline_medium, regular.clone()),
                (egui::TextStyle::Small, body_small, regular.clone()),
            ] {
                style
                    .text_styles
                    .insert(text_style, egui::FontId::new(size, family));
            }
            for (role, size, family) in [
                ("DisplayLarge", display_large, regular.clone()),
                ("DisplayMedium", display_medium, regular.clone()),
                ("DisplaySmall", display_small, regular.clone()),
                ("HeadlineLarge", headline_large, regular.clone()),
                ("HeadlineMedium", headline_medium, regular.clone()),
                ("HeadlineSmall", headline_small, regular.clone()),
                ("TitleLarge", title_large, regular.clone()),
                ("TitleMedium", title_medium, medium.clone()),
                ("TitleSmall", title_small, medium.clone()),
                ("BodyLarge", body_large, regular.clone()),
                ("BodyMedium", body_medium, regular.clone()),
                ("BodySmall", body_small, regular.clone()),
                ("LabelLarge", label_large, medium.clone()),
                ("LabelMedium", label_medium, medium.clone()),
                ("LabelSmall", label_small, medium.clone()),
            ] {
                style
                    .text_styles
                    .insert(ui_text_style(role), egui::FontId::new(size, family));
            }
        });
    }
}

pub(crate) fn apply_workspace_visuals(ctx: &egui::Context, dark: bool) {
    UI_DARK_THEME.store(dark, Ordering::Relaxed);
    apply_visuals_for_style(ctx, dark, ui_style());
}
