use crate::*;

#[derive(Clone, Copy)]
pub(crate) enum UiIcon {
    Grid,
    History,
    Folder,
    Plus,
    Minus,
    Photo,
    Clock,
    Text,
    Square,
    Connector,
    Users,
    Sun,
    Moon,
    Eye,
    EyeOff,
    Expand,
    Play,
    Star,
    Home,
    Search,
    Check,
    Cursor,
    Deselect,
    Brush,
    Eraser,
    Lock,
    Minimap,
}

pub(crate) fn paint_ui_sheen(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: u8,
    circular: bool,
) {
    paint_ui_sheen_with_strength(painter, rect, radius, circular, 1.0);
}

pub(crate) fn paint_button_sheen(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: u8,
    circular: bool,
) {
    paint_ui_sheen_with_strength(painter, rect, radius, circular, 0.6);
}

fn paint_ui_sheen_with_strength(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: u8,
    circular: bool,
    strength: f32,
) {
    if rect.is_negative() {
        return;
    }
    if is_luma_glass() {
        if !luma_glass_effects_enabled() {
            return;
        }
        let alpha = if dark_theme_enabled() { 70.0 } else { 110.0 };
        let stroke = egui::Stroke::new(
            0.75 * strength,
            egui::Color32::from_white_alpha((alpha * strength).round() as u8),
        );
        if circular {
            let center = rect.center();
            let radius = rect.width().min(rect.height()) * 0.5;
            painter.line_segment(
                [
                    center + egui::vec2(-radius * 0.48, -radius * 0.54),
                    center + egui::vec2(radius * 0.48, -radius * 0.54),
                ],
                stroke,
            );
        } else {
            let inset = f32::from(radius).min(rect.height() * 0.5).max(1.0);
            painter.line_segment(
                [
                    rect.left_top() + egui::vec2(inset, 1.0),
                    rect.right_top() - egui::vec2(inset, 1.0),
                ],
                stroke,
            );
        }
        return;
    }
    if ui_style() != UiStyle::Minimalist {
        return;
    }

    let alpha: u8 = if dark_theme_enabled() { 86 } else { 78 };
    let stroke = egui::Stroke::new(
        0.75 * strength,
        egui::Color32::from_white_alpha((f32::from(alpha) * strength).round() as u8),
    );
    if circular {
        let center = rect.center();
        let base_radius = rect.width().min(rect.height()) * 0.5;
        let arc_radius = (base_radius - 1.0).max(0.0);
        let points = (0..=16)
            .map(|step| {
                let angle = 5.0 * std::f32::consts::FRAC_PI_4
                    + step as f32 * std::f32::consts::FRAC_PI_2 / 16.0;
                center + egui::vec2(angle.cos(), angle.sin()) * arc_radius
            })
            .collect();
        painter.add(egui::Shape::line(points, stroke));
    } else {
        let radius = f32::from(radius)
            .min(rect.width() * 0.5)
            .min(rect.height() * 0.5);
        painter.add(egui::Shape::line(
            rounded_top_edge(rect, radius, 1.0),
            stroke,
        ));
    }
}

fn rounded_top_edge(rect: egui::Rect, radius: f32, inset: f32) -> Vec<egui::Pos2> {
    let arc_radius = (radius - inset).max(0.0);
    if arc_radius < 0.5 {
        return vec![
            egui::pos2(rect.left() + inset, rect.top() + inset),
            egui::pos2(rect.right() - inset, rect.top() + inset),
        ];
    }

    let left_center = egui::pos2(rect.left() + radius, rect.top() + radius);
    let right_center = egui::pos2(rect.right() - radius, rect.top() + radius);
    let mut points = Vec::with_capacity(19);
    for step in 0..=8 {
        let angle =
            5.0 * std::f32::consts::FRAC_PI_4 + step as f32 * std::f32::consts::FRAC_PI_4 / 8.0;
        points.push(left_center + egui::vec2(angle.cos(), angle.sin()) * arc_radius);
    }
    for step in 0..=8 {
        let angle =
            3.0 * std::f32::consts::FRAC_PI_2 + step as f32 * std::f32::consts::FRAC_PI_4 / 8.0;
        points.push(right_center + egui::vec2(angle.cos(), angle.sin()) * arc_radius);
    }
    points
}

pub(crate) fn paint_glass_surface(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: u8,
    hovered: bool,
    with_shadow: bool,
) {
    if !is_luma_glass() {
        return;
    }
    if with_shadow && luma_glass_effects_enabled() {
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, 3.0)),
            egui::CornerRadius::same(radius),
            egui::Color32::from_black_alpha(if dark_theme_enabled() { 24 } else { 14 }),
        );
    }
    painter.rect_filled(
        rect,
        egui::CornerRadius::same(radius),
        if hovered {
            ui_surface_container_high()
        } else {
            ui_surface_container()
        },
    );
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(radius),
        egui::Stroke::new(
            1.0,
            if hovered {
                ui_outline()
            } else {
                ui_outline_variant()
            },
        ),
        egui::StrokeKind::Inside,
    );
    if luma_glass_effects_enabled() {
        paint_ui_sheen_with_strength(
            painter,
            rect,
            radius,
            false,
            if hovered { 0.8 } else { 0.55 },
        );
    }
}

pub(crate) struct SheenButton {
    button: egui::Button<'static>,
    sheen: bool,
}

impl SheenButton {
    fn new(button: egui::Button<'static>, sheen: bool) -> Self {
        Self { button, sheen }
    }

    pub(crate) fn min_size(mut self, size: egui::Vec2) -> Self {
        self.button = self.button.min_size(size);
        self
    }
}

impl egui::Widget for SheenButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let enabled = ui.is_enabled();
        let sheen = self.sheen;
        let response = ui.add(self.button);
        if enabled && sheen {
            match ui_style() {
                UiStyle::Minimalist => {
                    paint_button_sheen(ui.painter(), response.rect, ui_corner_radius(), false);
                }
                UiStyle::LumaGlass => {
                    let strength = if response.is_pointer_button_down_on() {
                        0.35
                    } else if response.hovered() {
                        1.0
                    } else {
                        0.55
                    };
                    paint_ui_sheen_with_strength(
                        ui.painter(),
                        response.rect,
                        ui_corner_radius(),
                        false,
                        strength,
                    );
                }
                UiStyle::Terminal => {}
            }
        }
        response
    }
}

pub(crate) fn paint_app_logo(
    painter: &egui::Painter,
    rect: egui::Rect,
    texture: &egui::TextureHandle,
) {
    painter.image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
}

pub(crate) fn ui_filled_button(text: impl Into<String>) -> SheenButton {
    let style = ui_style();
    let glass = style == UiStyle::LumaGlass;
    let (radius, height) = match style {
        UiStyle::Terminal => (2, 34.0),
        UiStyle::Minimalist => (8, 36.0),
        UiStyle::LumaGlass => (14, 38.0),
    };
    let button = egui::Button::new(egui::RichText::new(text.into()).color(if glass {
        ui_on_surface()
    } else {
        ui_on_primary()
    }))
    .corner_radius(egui::CornerRadius::same(radius))
    .min_size(egui::vec2(0.0, height));
    let button = if glass {
        button.stroke(egui::Stroke::new(1.0, ui_outline()))
    } else {
        button.fill(ui_primary()).stroke(egui::Stroke::NONE)
    };
    SheenButton::new(button, true)
}

pub(crate) fn ui_tonal_button(text: impl Into<String>) -> SheenButton {
    let style = ui_style();
    let terminal = style == UiStyle::Terminal;
    let glass = style == UiStyle::LumaGlass;
    let (radius, height) = match style {
        UiStyle::Terminal => (2, 32.0),
        UiStyle::Minimalist => (8, 32.0),
        UiStyle::LumaGlass => (12, 34.0),
    };
    let button = egui::Button::new(
        egui::RichText::new(text.into()).color(if terminal || glass {
            ui_on_surface()
        } else {
            ui_on_primary_container()
        }),
    )
    .corner_radius(egui::CornerRadius::same(radius))
    .min_size(egui::vec2(0.0, height));
    let button = if glass {
        button.stroke(egui::Stroke::new(1.0, ui_outline_variant()))
    } else {
        button
            .fill(if terminal {
                ui_surface()
            } else {
                ui_primary_container()
            })
            .stroke(if terminal {
                egui::Stroke::new(1.0, ui_outline_variant())
            } else {
                egui::Stroke::NONE
            })
    };
    SheenButton::new(button, !terminal)
}

pub(crate) fn ui_outlined_button(text: impl Into<String>) -> SheenButton {
    let style = ui_style();
    let terminal = style == UiStyle::Terminal;
    let glass = style == UiStyle::LumaGlass;
    let (radius, height) = match style {
        UiStyle::Terminal => (2, 32.0),
        UiStyle::Minimalist => (8, 32.0),
        UiStyle::LumaGlass => (12, 34.0),
    };
    SheenButton::new(
        egui::Button::new(egui::RichText::new(text.into()).color(ui_on_surface()))
            .stroke(egui::Stroke::new(
                1.0,
                if terminal {
                    ui_outline_variant()
                } else {
                    ui_outline()
                },
            ))
            .corner_radius(egui::CornerRadius::same(radius))
            .min_size(egui::vec2(0.0, height)),
        !terminal || glass,
    )
}

pub(crate) fn ui_text_button(text: impl Into<String>) -> SheenButton {
    let style = ui_style();
    let glass = style == UiStyle::LumaGlass;
    let (radius, height) = match style {
        UiStyle::Terminal => (2, 28.0),
        UiStyle::Minimalist => (8, 30.0),
        UiStyle::LumaGlass => (12, 30.0),
    };
    let mut button = egui::Button::new(egui::RichText::new(text.into()).color(if glass {
        ui_on_surface()
    } else {
        ui_primary()
    }))
    .corner_radius(egui::CornerRadius::same(radius))
    .min_size(egui::vec2(0.0, height));
    if glass {
        button = button.stroke(egui::Stroke::new(0.75, ui_outline_variant()));
    } else {
        button = button.frame(false);
    }
    SheenButton::new(button, glass)
}

pub(crate) fn ui_danger_button(text: impl Into<String>) -> SheenButton {
    let (radius, height) = match ui_style() {
        UiStyle::Terminal => (2, 32.0),
        UiStyle::Minimalist => (8, 32.0),
        UiStyle::LumaGlass => (12, 34.0),
    };
    SheenButton::new(
        egui::Button::new(egui::RichText::new(text.into()).color(ui_on_error_container()))
            .fill(ui_error_container())
            .stroke(egui::Stroke::NONE)
            .corner_radius(egui::CornerRadius::same(radius))
            .min_size(egui::vec2(0.0, height)),
        true,
    )
}

pub(crate) fn icon_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    primary: bool,
    selected: bool,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let terminal = ui_style() == UiStyle::Terminal;
    let selection_duration = if terminal { 0.08 } else { 0.18 };
    let hover_duration = if terminal { 0.06 } else { 0.12 };
    let selection =
        ui.ctx()
            .animate_bool_with_time(response.id.with("selected"), selected, selection_duration);
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() && !selected && !primary,
        hover_duration,
    );
    let radius = match ui_style() {
        UiStyle::Terminal => 2,
        UiStyle::Minimalist => 8,
        UiStyle::LumaGlass => 12,
    };
    let fill = if !ui.is_enabled() {
        ui_surface_container()
    } else if primary {
        ui_primary()
    } else {
        let idle_fill = if terminal {
            egui::Color32::TRANSPARENT
        } else {
            ui_surface_container()
        };
        let hovered = ui_blend(idle_fill, ui_secondary_container(), hover);
        ui_blend(hovered, ui_primary_container(), selection)
    };
    let fill = if is_luma_glass() && response.is_pointer_button_down_on() {
        ui_blend(fill, ui_surface_container_highest(), 0.55)
    } else {
        fill
    };
    if fill != egui::Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(radius), fill);
        if is_luma_glass() {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(radius),
                egui::Stroke::new(
                    1.0,
                    if response.hovered() {
                        ui_outline()
                    } else {
                        ui_outline_variant()
                    },
                ),
                egui::StrokeKind::Inside,
            );
        }
        if selection > 0.0 && ui_style() == UiStyle::Terminal {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(radius),
                egui::Stroke::new(1.0, ui_blend(ui_outline_variant(), ui_primary(), selection)),
                egui::StrokeKind::Inside,
            );
        }
        if !terminal && ui.is_enabled() {
            if is_luma_glass() {
                paint_ui_sheen_with_strength(
                    ui.painter(),
                    rect,
                    radius,
                    false,
                    if response.is_pointer_button_down_on() {
                        0.35
                    } else if response.hovered() {
                        1.0
                    } else {
                        0.55
                    },
                );
            } else {
                paint_button_sheen(ui.painter(), rect, radius, false);
            }
        }
    }
    let color = if !ui.is_enabled() {
        ui_outline()
    } else if primary {
        ui_on_primary()
    } else {
        ui_blend(
            ui_blend(ui_on_surface(), ui_primary(), hover),
            ui_primary(),
            selection,
        )
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), size * 0.62);
    paint_ui_icon(ui.painter(), icon_rect, icon, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn plain_icon_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    selected: bool,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let terminal = ui_style() == UiStyle::Terminal;
    let selection_duration = if terminal { 0.08 } else { 0.18 };
    let hover_duration = if terminal { 0.06 } else { 0.12 };
    let selection =
        ui.ctx()
            .animate_bool_with_time(response.id.with("selected"), selected, selection_duration);
    let hover = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() && !selected && ui.is_enabled(),
        hover_duration,
    );
    let radius = match ui_style() {
        UiStyle::Terminal => 2,
        UiStyle::Minimalist => 8,
        UiStyle::LumaGlass => 12,
    };
    let fill = if !ui.is_enabled() {
        ui_surface_container()
    } else {
        let idle_fill = if terminal {
            egui::Color32::TRANSPARENT
        } else {
            ui_surface_container()
        };
        let hovered = ui_blend(idle_fill, ui_secondary_container(), hover);
        ui_blend(hovered, ui_primary_container(), selection)
    };
    let fill = if is_luma_glass() && response.is_pointer_button_down_on() {
        ui_blend(fill, ui_surface_container_highest(), 0.55)
    } else {
        fill
    };
    if fill != egui::Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(radius), fill);
        if is_luma_glass() {
            ui.painter().rect_stroke(
                rect,
                egui::CornerRadius::same(radius),
                egui::Stroke::new(
                    1.0,
                    if response.hovered() {
                        ui_outline()
                    } else {
                        ui_outline_variant()
                    },
                ),
                egui::StrokeKind::Inside,
            );
        }
        if !terminal && ui.is_enabled() {
            if is_luma_glass() {
                paint_ui_sheen_with_strength(
                    ui.painter(),
                    rect,
                    radius,
                    false,
                    if response.is_pointer_button_down_on() {
                        0.35
                    } else if response.hovered() {
                        1.0
                    } else {
                        0.55
                    },
                );
            } else {
                paint_button_sheen(ui.painter(), rect, radius, false);
            }
        }
    }
    let color = if !ui.is_enabled() {
        ui_outline()
    } else {
        ui_blend(ui_on_surface(), ui_primary(), selection.max(hover * 0.65))
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), size * 0.62);
    paint_ui_icon(ui.painter(), icon_rect, icon, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn ui_checkbox(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> egui::Response {
    let font_id = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| egui::FontId::proportional(14.0));
    let text_color = if ui.is_enabled() {
        ui_on_surface()
    } else {
        ui_outline()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font_id, text_color);
    let side = 18.0;
    let gap = if label.is_empty() {
        0.0
    } else {
        ui.spacing().icon_spacing
    };
    let size = egui::vec2(side + gap + galley.size().x, side.max(galley.size().y));
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *checked, label)
    });

    let checkbox = egui::Rect::from_center_size(
        egui::pos2(rect.left() + side * 0.5, rect.center().y),
        egui::vec2(side, side),
    );
    let fill = if *checked && ui.is_enabled() {
        ui_primary()
    } else {
        ui_surface_container_low()
    };
    let stroke = if *checked {
        egui::Stroke::NONE
    } else {
        egui::Stroke::new(
            if response.hovered() { 1.5 } else { 1.0 },
            if response.hovered() {
                ui_primary()
            } else {
                ui_outline()
            },
        )
    };
    ui.painter().rect(
        checkbox,
        egui::CornerRadius::same(match ui_style() {
            UiStyle::Terminal => 2,
            UiStyle::Minimalist => 2,
            UiStyle::LumaGlass => 4,
        }),
        fill,
        stroke,
        egui::StrokeKind::Inside,
    );
    if *checked {
        let color = if ui.is_enabled() {
            ui_on_primary()
        } else {
            ui_outline()
        };
        ui.painter().add(egui::Shape::line(
            vec![
                checkbox.center() + egui::vec2(-4.5, 0.0),
                checkbox.center() + egui::vec2(-1.0, 3.5),
                checkbox.center() + egui::vec2(5.0, -4.0),
            ],
            egui::Stroke::new(2.0, color),
        ));
    }
    if !label.is_empty() {
        ui.painter().galley(
            egui::pos2(
                checkbox.right() + gap,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            text_color,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn history_icon_button(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let enabled = ui.is_enabled();
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    if !enabled || hover > 0.0 {
        let radius = match ui_style() {
            UiStyle::Terminal => 2,
            UiStyle::Minimalist => 4,
            UiStyle::LumaGlass => 8,
        };
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(radius),
            ui_blend(ui_surface_container(), ui_secondary_container(), hover),
        );
    }
    let color = if enabled {
        ui_on_surface()
    } else {
        ui_outline()
    };
    let icon_rect = egui::Rect::from_center_size(rect.center(), size * 0.68);
    ui.painter().image(
        texture.id(),
        icon_rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        color,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn participant_button(ui: &mut egui::Ui, count: usize, compact: bool) -> egui::Response {
    let style = ui_style();
    let terminal = style == UiStyle::Terminal;
    let size = if terminal {
        egui::vec2(112.0, 32.0)
    } else if compact {
        egui::vec2(58.0, 32.0)
    } else {
        egui::vec2(70.0, 36.0)
    };
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let background = if response.hovered() {
        ui_secondary_container()
    } else {
        ui_surface_container_highest()
    };
    if terminal {
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(2),
            background,
            egui::Stroke::new(1.0, ui_outline_variant()),
            egui::StrokeKind::Inside,
        );
    } else if style == UiStyle::Minimalist {
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(8),
            background,
            egui::Stroke::new(1.0, ui_outline_variant()),
            egui::StrokeKind::Inside,
        );
    } else {
        paint_glass_surface(ui.painter(), rect, 18, response.hovered(), true);
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(
            if terminal {
                rect.center().x - 13.0
            } else {
                rect.left() + if compact { 16.0 } else { 20.0 }
            },
            rect.center().y,
        ),
        egui::vec2(
            if compact { 16.0 } else { 18.0 },
            if compact { 16.0 } else { 18.0 },
        ),
    );
    paint_ui_icon(
        ui.painter(),
        icon_rect,
        UiIcon::Users,
        ui_on_secondary_container(),
    );
    let count_center = egui::pos2(
        if terminal {
            rect.center().x + 14.0
        } else {
            rect.left() + if compact { 43.0 } else { 52.0 }
        },
        rect.center().y,
    );
    if terminal {
        let count_rect = egui::Rect::from_center_size(count_center, egui::vec2(16.0, 16.0));
        ui.painter()
            .rect_filled(count_rect, egui::CornerRadius::same(1), ui_secondary());
        ui.painter().text(
            count_center,
            egui::Align2::CENTER_CENTER,
            count.to_string(),
            egui::FontId::new(12.0, ui_font_medium()),
            ui_on_secondary(),
        );
    } else {
        ui.painter()
            .circle_filled(count_center, 8.0, ui_secondary());
        ui.painter().text(
            count_center,
            egui::Align2::CENTER_CENTER,
            count.to_string(),
            egui::FontId::new(12.0, ui_font_medium()),
            ui_on_secondary(),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub(crate) fn paint_ui_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    icon: UiIcon,
    color: egui::Color32,
) {
    // Keep asymmetric glyphs visually centered within the shared icon grid.
    let optical_y = match icon {
        UiIcon::Home => -2.5,
        UiIcon::Folder => -1.5,
        UiIcon::Connector => -1.0,
        _ => 0.0,
    };
    let center = rect.center() + egui::vec2(0.0, optical_y);
    let stroke = egui::Stroke::new(2.0, color);
    let line = |from: egui::Pos2, to: egui::Pos2| painter.line_segment([from, to], stroke);
    match icon {
        UiIcon::Grid => {
            for x in [-4.0, 2.0] {
                for y in [-4.0, 2.0] {
                    painter.rect_stroke(
                        egui::Rect::from_min_size(center + egui::vec2(x, y), egui::vec2(4.0, 4.0)),
                        egui::CornerRadius::same(1),
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        UiIcon::Minimap => {
            let map = egui::Rect::from_center_size(center, egui::vec2(15.0, 12.0));
            painter.rect_stroke(
                map,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    egui::pos2(map.left() + 5.0, map.top() + 1.0),
                    egui::pos2(map.left() + 5.0, map.bottom() - 1.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(map.right() - 5.0, map.top() + 1.0),
                    egui::pos2(map.right() - 5.0, map.bottom() - 1.0),
                ],
                stroke,
            );
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(5.0, 4.0)),
                egui::CornerRadius::same(1),
                egui::Stroke::new(1.0, color),
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::History | UiIcon::Clock => {
            painter.circle_stroke(center, 6.0, stroke);
            line(center, center + egui::vec2(0.0, -3.2));
            line(center, center + egui::vec2(3.0, 1.8));
            if matches!(icon, UiIcon::History) {
                line(
                    center + egui::vec2(-7.0, -3.0),
                    center + egui::vec2(-7.0, 1.0),
                );
                line(
                    center + egui::vec2(-7.0, -3.0),
                    center + egui::vec2(-4.5, -1.0),
                );
            }
        }
        UiIcon::Folder => {
            let left = rect.left() + 2.0;
            let right = rect.right() - 2.0;
            let top = rect.top() + 4.0;
            let bottom = rect.bottom() - 3.0;
            line(
                egui::pos2(left, top + 2.0),
                egui::pos2(center.x - 1.0, top + 2.0),
            );
            line(
                egui::pos2(center.x - 1.0, top + 2.0),
                egui::pos2(center.x + 1.0, top + 4.0),
            );
            line(
                egui::pos2(center.x + 1.0, top + 4.0),
                egui::pos2(right, top + 4.0),
            );
            line(egui::pos2(right, top + 4.0), egui::pos2(right, bottom));
            line(egui::pos2(right, bottom), egui::pos2(left, bottom));
            line(egui::pos2(left, bottom), egui::pos2(left, top + 2.0));
        }
        UiIcon::Plus => {
            line(
                center + egui::vec2(-5.0, 0.0),
                center + egui::vec2(5.0, 0.0),
            );
            line(
                center + egui::vec2(0.0, -5.0),
                center + egui::vec2(0.0, 5.0),
            );
        }
        UiIcon::Minus => {
            line(
                center + egui::vec2(-5.0, 0.0),
                center + egui::vec2(5.0, 0.0),
            );
        }
        UiIcon::Photo => {
            let photo = rect.shrink(2.0);
            painter.rect_stroke(
                photo,
                egui::CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_filled(
                egui::pos2(photo.left() + 5.0, photo.top() + 5.0),
                1.4,
                color,
            );
            painter.add(egui::Shape::line(
                vec![
                    egui::pos2(photo.left() + 2.5, photo.bottom() - 3.0),
                    egui::pos2(photo.left() + 7.0, photo.center().y + 1.0),
                    egui::pos2(photo.center().x, photo.bottom() - 6.0),
                    egui::pos2(photo.right() - 2.5, photo.bottom() - 3.0),
                ],
                stroke,
            ));
        }
        UiIcon::Text => {
            line(
                center + egui::vec2(-6.0, -5.0),
                center + egui::vec2(6.0, -5.0),
            );
            line(
                center + egui::vec2(0.0, -5.0),
                center + egui::vec2(0.0, 6.0),
            );
        }
        UiIcon::Square => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(12.0, 12.0)),
                egui::CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        UiIcon::Connector => {
            line(
                center + egui::vec2(-6.0, 6.0),
                center + egui::vec2(4.0, -4.0),
            );
            line(
                center + egui::vec2(0.0, -4.0),
                center + egui::vec2(4.0, -4.0),
            );
            line(
                center + egui::vec2(4.0, -4.0),
                center + egui::vec2(4.0, 0.0),
            );
            painter.circle_filled(center + egui::vec2(-6.0, 6.0), 2.0, color);
        }
        UiIcon::Users => {
            painter.circle_stroke(center + egui::vec2(-2.0, -3.0), 3.0, stroke);
            painter.circle_stroke(center + egui::vec2(4.0, -2.0), 2.4, stroke);
            painter.add(egui::Shape::line(
                vec![
                    center + egui::vec2(-8.0, 6.0),
                    center + egui::vec2(-7.0, 2.0),
                    center + egui::vec2(-2.0, 0.0),
                    center + egui::vec2(3.0, 2.0),
                    center + egui::vec2(4.0, 6.0),
                ],
                stroke,
            ));
            line(center + egui::vec2(5.0, 1.0), center + egui::vec2(8.0, 3.0));
            line(center + egui::vec2(8.0, 3.0), center + egui::vec2(8.0, 6.0));
        }
        UiIcon::Eye | UiIcon::EyeOff => {
            painter.add(egui::Shape::line(
                vec![
                    center + egui::vec2(-8.0, 0.0),
                    center + egui::vec2(-4.5, -4.0),
                    center + egui::vec2(0.0, -5.5),
                    center + egui::vec2(4.5, -4.0),
                    center + egui::vec2(8.0, 0.0),
                    center + egui::vec2(4.5, 4.0),
                    center + egui::vec2(0.0, 5.5),
                    center + egui::vec2(-4.5, 4.0),
                    center + egui::vec2(-8.0, 0.0),
                ],
                stroke,
            ));
            painter.circle_stroke(center, 2.5, stroke);
            if matches!(icon, UiIcon::EyeOff) {
                line(
                    center + egui::vec2(-7.0, 7.0),
                    center + egui::vec2(7.0, -7.0),
                );
            }
        }
        UiIcon::Sun => {
            painter.circle_stroke(center, 3.5, stroke);
            for index in 0..8 {
                let angle = std::f32::consts::TAU * index as f32 / 8.0;
                let direction = egui::vec2(angle.cos(), angle.sin());
                line(center + direction * 6.0, center + direction * 8.5);
            }
        }
        UiIcon::Moon => {
            painter.circle_filled(center, 7.0, stroke.color);
            painter.circle_filled(
                center + egui::vec2(4.0, -3.0),
                6.5,
                ui_surface_container_high(),
            );
        }
        UiIcon::Expand => {
            line(
                center + egui::vec2(-6.0, -2.0),
                center + egui::vec2(-6.0, -6.0),
            );
            line(
                center + egui::vec2(-6.0, -6.0),
                center + egui::vec2(-2.0, -6.0),
            );
            line(center + egui::vec2(6.0, 2.0), center + egui::vec2(6.0, 6.0));
            line(center + egui::vec2(6.0, 6.0), center + egui::vec2(2.0, 6.0));
            line(
                center + egui::vec2(2.0, -6.0),
                center + egui::vec2(6.0, -6.0),
            );
            line(
                center + egui::vec2(6.0, -6.0),
                center + egui::vec2(6.0, -2.0),
            );
            line(
                center + egui::vec2(-2.0, 6.0),
                center + egui::vec2(-6.0, 6.0),
            );
            line(
                center + egui::vec2(-6.0, 6.0),
                center + egui::vec2(-6.0, 2.0),
            );
        }
        UiIcon::Play => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(-4.0, -6.0),
                    center + egui::vec2(6.0, 0.0),
                    center + egui::vec2(-4.0, 6.0),
                ],
                color,
                egui::Stroke::NONE,
            ));
        }
        UiIcon::Star => {
            let points = (0..10)
                .map(|index| {
                    let angle =
                        -std::f32::consts::FRAC_PI_2 + index as f32 * std::f32::consts::PI / 5.0;
                    let radius = if index % 2 == 0 { 7.0 } else { 3.2 };
                    center + egui::vec2(angle.cos(), angle.sin()) * radius
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(
                points,
                color.gamma_multiply(0.28),
                stroke,
            ));
        }
        UiIcon::Home => {
            painter.add(egui::Shape::line(
                vec![
                    center + egui::vec2(-7.0, -1.0),
                    center,
                    center + egui::vec2(7.0, -1.0),
                ],
                stroke,
            ));
            painter.rect_stroke(
                egui::Rect::from_center_size(center + egui::vec2(0.0, 3.0), egui::vec2(11.0, 9.0)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            line(
                center + egui::vec2(-2.0, 7.0),
                center + egui::vec2(-2.0, 3.0),
            );
        }
        UiIcon::Search => {
            painter.circle_stroke(center + egui::vec2(-1.5, -1.5), 5.0, stroke);
            line(center + egui::vec2(2.0, 2.0), center + egui::vec2(7.0, 7.0));
        }
        UiIcon::Check => {
            painter.add(egui::Shape::line(
                vec![
                    center + egui::vec2(-5.0, 0.0),
                    center + egui::vec2(-1.5, 3.5),
                    center + egui::vec2(5.5, -4.0),
                ],
                stroke,
            ));
        }
        UiIcon::Cursor => {
            let points = vec![
                center + egui::vec2(-5.0, -7.0),
                center + egui::vec2(5.5, 2.0),
                center + egui::vec2(1.0, 2.0),
                center + egui::vec2(3.0, 7.0),
                center + egui::vec2(0.0, 8.0),
                center + egui::vec2(-2.0, 3.0),
                center + egui::vec2(-5.0, 6.0),
            ];
            painter.add(egui::Shape::convex_polygon(points, color, stroke));
        }
        UiIcon::Deselect => {
            let selection = egui::Rect::from_center_size(center, egui::vec2(12.0, 12.0));
            painter.rect_stroke(
                selection,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            line(
                center + egui::vec2(-2.5, -2.5),
                center + egui::vec2(2.5, 2.5),
            );
            line(
                center + egui::vec2(2.5, -2.5),
                center + egui::vec2(-2.5, 2.5),
            );
        }
        UiIcon::Brush => {
            line(
                center + egui::vec2(-5.0, 5.0),
                center + egui::vec2(4.0, -5.0),
            );
            painter.circle_filled(center + egui::vec2(-5.0, 5.0), 2.0, color);
            painter.line_segment(
                [
                    center + egui::vec2(3.0, -6.0),
                    center + egui::vec2(6.0, -3.0),
                ],
                egui::Stroke::new(4.0, color),
            );
        }
        UiIcon::Eraser => {
            let points = vec![
                center + egui::vec2(-7.0, -2.0),
                center + egui::vec2(-2.0, -7.0),
                center + egui::vec2(7.0, 2.0),
                center + egui::vec2(2.0, 7.0),
            ];
            painter.add(egui::Shape::convex_polygon(
                points,
                color.gamma_multiply(0.18),
                stroke,
            ));
            line(
                center + egui::vec2(-2.0, 3.0),
                center + egui::vec2(3.0, -2.0),
            );
        }
        UiIcon::Lock => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center + egui::vec2(0.0, 3.0), egui::vec2(12.0, 9.0)),
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_stroke(center + egui::vec2(0.0, -3.0), 4.0, stroke);
            painter.rect_filled(
                egui::Rect::from_min_max(
                    center + egui::vec2(-4.0, -3.0),
                    center + egui::vec2(4.0, 0.0),
                ),
                egui::CornerRadius::ZERO,
                ui_surface_container(),
            );
        }
    }
}
