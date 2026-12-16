use crate::*;

pub(crate) fn paint_sticker_paper_texture(painter: &egui::Painter, rect: egui::Rect, id: &str) {
    let texture_rect = rect.shrink(5.0);
    if !texture_rect.is_positive() {
        return;
    }

    let mut seed = id.bytes().fold(0x9E37_79B9_u32, |value, byte| {
        value.rotate_left(5) ^ u32::from(byte)
    });
    let mut next_fraction = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_215.0
    };
    let texture_painter = painter.with_clip_rect(texture_rect);
    for _ in 0..32 {
        let x = texture_rect.left() + next_fraction() * texture_rect.width();
        let y = texture_rect.top() + next_fraction() * texture_rect.height();
        let length = 2.0 + next_fraction() * 7.0;
        texture_painter.line_segment(
            [egui::pos2(x, y), egui::pos2(x + length, y + length * 0.08)],
            egui::Stroke::new(0.55, egui::Color32::from_rgba_unmultiplied(91, 77, 57, 10)),
        );
    }
}

pub(crate) fn paint_sticker_marker_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    marker: &str,
    symbol: &str,
    bulb_texture: &egui::TextureHandle,
    color: egui::Color32,
) {
    let center = rect.center();
    let stroke = egui::Stroke::new(2.0, color);
    match marker {
        "idea" => {
            painter.image(
                bulb_texture.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        "important" => {
            painter.line_segment(
                [
                    center + egui::vec2(0.0, -6.5),
                    center + egui::vec2(0.0, 1.5),
                ],
                egui::Stroke::new(3.2, color),
            );
            painter.circle_filled(center + egui::vec2(0.0, 6.0), 1.8, color);
        }
        "question" => {
            painter.circle_stroke(center, 7.0, stroke);
            painter.text(
                center + egui::vec2(0.0, -0.5),
                egui::Align2::CENTER_CENTER,
                "?",
                egui::FontId::proportional(11.0),
                color,
            );
        }
        "todo" => {
            painter.circle_stroke(center, 7.0, stroke);
            painter.add(egui::Shape::line(
                vec![
                    center + egui::vec2(-3.5, 0.0),
                    center + egui::vec2(-1.0, 2.5),
                    center + egui::vec2(4.0, -3.0),
                ],
                stroke,
            ));
        }
        _ => {
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                symbol,
                egui::FontId::proportional(12.0),
                color,
            );
        }
    }
}

fn lerp_color(from: egui::Color32, to: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |start: u8, end: u8| {
        (f32::from(start) + (f32::from(end) - f32::from(start)) * amount).round() as u8
    };
    egui::Color32::from_rgba_unmultiplied(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
        channel(from.a(), to.a()),
    )
}

pub(crate) fn draw_auth_hero(
    ui: &mut egui::Ui,
    app_logo: &egui::TextureHandle,
    selected_tab: &mut usize,
    changed_at: &mut std::time::Instant,
    dark_theme: &mut bool,
) {
    let width = ui.available_width();
    let compact = ui.available_height() < 720.0;
    let control_radius = ui_corner_radius();
    let now = std::time::Instant::now();
    if now.duration_since(*changed_at) >= std::time::Duration::from_secs(5) {
        *selected_tab = (*selected_tab + 1) % 3;
        *changed_at = now;
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(32));
    ui.vertical(|ui| {
        ui.add_space((ui.available_height() * 0.04).clamp(12.0, 28.0));
        ui.horizontal(|ui| {
            let (logo, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
            paint_app_logo(ui.painter(), logo, app_logo);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(tr("Sticky"))
                        .text_style(ui_text_style("TitleLarge"))
                        .color(ui_on_surface()),
                );
                ui.label(
                    egui::RichText::new(tr("ПРОСТРАНСТВО ДЛЯ ИДЕЙ"))
                        .text_style(ui_text_style("LabelSmall"))
                        .color(ui_on_surface_variant()),
                );
            });
        });
        ui.add_space((ui.available_height() * 0.05).clamp(20.0, 38.0));
        ui.horizontal(|ui| {
            for (index, label) in [tr("Идеи"), tr("Заметки"), tr("Рисунки")]
                .into_iter()
                .enumerate()
            {
                let active = *selected_tab == index;
                let selection = ui.ctx().animate_bool_with_time(
                    ui.scope_id().with(("auth-preview-tab", index)),
                    active,
                    0.2,
                );
                if ui
                    .add_sized(
                        [92.0, 38.0],
                        egui::Button::new(
                            egui::RichText::new(label)
                                .size(14.0)
                                .color(lerp_color(
                                    ui_on_surface_variant(),
                                    ui_on_primary_container(),
                                    selection,
                                )),
                        )
                        .fill(lerp_color(
                            ui_surface_container(),
                            ui_primary_container(),
                            selection,
                        ))
                        .corner_radius(egui::CornerRadius::same(control_radius))
                        .min_size(egui::vec2(92.0, 38.0)),
                    )
                    .clicked()
                {
                    *selected_tab = index;
                    *changed_at = std::time::Instant::now();
                }
                ui.add_space(6.0);
            }
        });
        ui.add_space(16.0);
        ui.label(
            egui::RichText::new(match *selected_tab {
                1 => tr("Собирай заметки\nв одном месте"),
                2 => tr("Рисуй то,\nчто сложно сказать"),
                _ => tr("Дай идеям\nпространство расти"),
            })
                .text_style(ui_text_style("DisplayMedium"))
                .color(ui_on_surface()),
        );
        ui.add_space(14.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(
                    match *selected_tab {
                        1 => tr("Разложи мысли по стикерам, соединяй их и двигай по свободной доске."),
                        2 => tr("Быстрые наброски и линии от руки — прямо рядом с твоими заметками."),
                        _ => tr("Свободный холст для заметок, фотографий, набросков и планов — без папок и лишних шагов."),
                    },
                )
                .text_style(ui_text_style("BodyLarge"))
                .color(ui_on_surface_variant()),
            )
            .wrap(),
        );
        ui.add_space(18.0);
        let art_width = width.min(560.0);
        let art_height = if compact { 190.0 } else { 220.0 };
        let (art, _) =
            ui.allocate_exact_size(egui::vec2(art_width, art_height), egui::Sense::hover());
        let painter = ui.painter().with_clip_rect(art);
        painter.rect_filled(
            art,
            egui::CornerRadius::same(30),
            ui_surface_container_low(),
        );
        painter.rect_stroke(
            art,
            egui::CornerRadius::same(30),
            egui::Stroke::new(1.0, ui_outline_variant()),
            egui::StrokeKind::Inside,
        );
        let grid_step = 24.0;
        let mut x = art.left() + 12.0;
        let mut grid_column = 0;
        while x < art.right() {
            painter.line_segment(
                [egui::pos2(x, art.top()), egui::pos2(x, art.bottom())],
                egui::Stroke::new(
                    0.8,
                    wall_grid_color(dark_theme_enabled(), grid_column % 5 == 0),
                ),
            );
            x += grid_step;
            grid_column += 1;
        }
        let mut y = art.top() + 12.0;
        let mut grid_row = 0;
        while y < art.bottom() {
            painter.line_segment(
                [egui::pos2(art.left(), y), egui::pos2(art.right(), y)],
                egui::Stroke::new(
                    0.8,
                    wall_grid_color(dark_theme_enabled(), grid_row % 5 == 0),
                ),
            );
            y += grid_step;
            grid_row += 1;
        }
        let elapsed = std::time::Instant::now()
            .duration_since(*changed_at)
            .as_secs_f32();
        let animation_elapsed = (elapsed - 0.55).max(0.0);
        match *selected_tab {
            0 => {
                let size = egui::vec2(art.width() * 0.48, art.height() * 0.62);
                let enter = (elapsed / 0.55).clamp(0.0, 1.0);
                let rise = (1.0 - (1.0 - enter).powi(3)) * 48.0 - 48.0;
                let note = egui::Rect::from_center_size(
                    art.center() + egui::vec2(0.0, 5.0 + rise),
                    size,
                );
                painter.rect_filled(
                    note.translate(egui::vec2(0.0, 6.0)),
                    egui::CornerRadius::same(22),
                    egui::Color32::from_black_alpha(30),
                );
                painter.rect_filled(
                    note,
                    egui::CornerRadius::same(22),
                    egui::Color32::from_rgb(199, 231, 207),
                );
                let message = tr("Свежая идея");
                let chars = ((animation_elapsed * 11.0) as usize).min(message.chars().count());
                let typed: String = message.chars().take(chars).collect();
                painter.text(
                    note.left_top() + egui::vec2(20.0, 25.0),
                    egui::Align2::LEFT_TOP,
                    typed,
                    egui::FontId::proportional(17.0),
                    egui::Color32::from_rgb(38, 67, 45),
                );
                painter.line_segment(
                    [
                        note.left_top() + egui::vec2(20.0, 58.0),
                        note.left_top() + egui::vec2(note.width() * 0.72, 58.0),
                    ],
                    egui::Stroke::new(3.0, egui::Color32::from_rgba_unmultiplied(56, 74, 60, 75)),
                );
                painter.circle_filled(
                    note.right_top() + egui::vec2(-18.0, 18.0),
                    4.0,
                    ui_primary(),
                );
            }
            1 => {
                for (index, (position, size, fill)) in [
                    (
                        egui::vec2(0.30, 0.48),
                        egui::vec2(0.27, 0.54),
                        egui::Color32::from_rgb(199, 231, 207),
                    ),
                    (
                        egui::vec2(0.60, 0.34),
                        egui::vec2(0.29, 0.48),
                        egui::Color32::from_rgb(255, 229, 143),
                    ),
                    (
                        egui::vec2(0.76, 0.72),
                        egui::vec2(0.25, 0.36),
                        egui::Color32::from_rgb(200, 226, 243),
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let item_elapsed = (elapsed - index as f32 * 0.12).max(0.0);
                    let enter = (item_elapsed / 0.55).clamp(0.0, 1.0);
                    let rise = (1.0 - (1.0 - enter).powi(3)) * 48.0 - 48.0;
                    let bob = (animation_elapsed * 2.4 + index as f32 * 1.7).sin() * 3.0;
                    let center = egui::pos2(
                        art.left() + art.width() * position.x,
                        art.top() + art.height() * position.y + bob + rise,
                    );
                    let rect = egui::Rect::from_center_size(
                        center,
                        egui::vec2(art.width() * size.x, art.height() * size.y),
                    );
                    painter.rect_filled(
                        rect.translate(egui::vec2(0.0, 5.0)),
                        egui::CornerRadius::same(20),
                        egui::Color32::from_black_alpha(30),
                    );
                    painter.rect_filled(rect, egui::CornerRadius::same(20), fill);
                    for line_index in 0..3 {
                        let line_y = rect.top() + 22.0 + line_index as f32 * 15.0;
                        let line_end = rect.left() + rect.width() * (0.55 + line_index as f32 * 0.08);
                        painter.line_segment(
                            [
                                egui::pos2(rect.left() + 14.0, line_y),
                                egui::pos2(line_end.min(rect.right() - 12.0), line_y),
                            ],
                            egui::Stroke::new(
                                2.0,
                                egui::Color32::from_rgba_unmultiplied(56, 74, 60, 100),
                            ),
                        );
                    }
                }
            }
            _ => {
                let enter = (elapsed / 0.55).clamp(0.0, 1.0);
                let rise = (1.0 - (1.0 - enter).powi(3)) * 48.0 - 48.0;
                let paper = egui::Rect::from_center_size(
                    art.center() + egui::vec2(-12.0, rise),
                    egui::vec2(art.width() * 0.56, art.height() * 0.68),
                );
                painter.rect_filled(
                    paper.translate(egui::vec2(0.0, 5.0)),
                    egui::CornerRadius::same(22),
                    egui::Color32::from_black_alpha(26),
                );
                painter.rect_filled(
                    paper,
                    egui::CornerRadius::same(22),
                    egui::Color32::from_rgb(252, 251, 246),
                );
                let points = [
                    egui::pos2(paper.left() + 28.0, paper.bottom() - 34.0),
                    egui::pos2(paper.left() + 56.0, paper.top() + 28.0),
                    egui::pos2(paper.right() - 72.0, paper.bottom() - 24.0),
                    egui::pos2(paper.right() - 28.0, paper.top() + 44.0),
                ];
                let bezier_point = |t: f32| {
                    let a = points[0] + (points[1] - points[0]) * t;
                    let b = points[1] + (points[2] - points[1]) * t;
                    let c = points[2] + (points[3] - points[2]) * t;
                    let d = a + (b - a) * t;
                    let e = b + (c - b) * t;
                    d + (e - d) * t
                };
                let bezier_tangent = |t: f32| {
                    let inverse = 1.0 - t;
                    (points[1] - points[0]) * (3.0 * inverse * inverse)
                        + (points[2] - points[1]) * (6.0 * inverse * t)
                        + (points[3] - points[2]) * (3.0 * t * t)
                };
                let progress = ((animation_elapsed - 0.1) / 1.8).clamp(0.0, 1.0);
                let steps = 48;
                let mut ink_path = Vec::with_capacity(steps + 1);
                let last_step = (progress * steps as f32).ceil() as usize;
                for step in 0..=last_step {
                    let t = (step as f32 / steps as f32).min(progress);
                    ink_path.push(bezier_point(t));
                }
                if ink_path.len() > 1 {
                    painter.add(egui::Shape::line(
                        ink_path,
                        egui::Stroke::new(3.5, ui_primary()),
                    ));
                }
                let pen_tip = bezier_point(progress);
                let tangent = bezier_tangent(progress).normalized();
                let axis = -tangent;
                let normal = egui::vec2(-axis.y, axis.x);
                let nib_base = pen_tip + axis * 10.0;
                let body_start = pen_tip + axis * 12.0;
                let body_end = pen_tip + axis * 36.0;
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        pen_tip,
                        nib_base + normal * 2.5,
                        nib_base - normal * 2.5,
                    ],
                    egui::Color32::from_rgb(155, 165, 151),
                    egui::Stroke::new(0.8, egui::Color32::from_rgb(83, 101, 84)),
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        body_start + normal * 3.6,
                        body_end + normal * 3.6,
                        body_end - normal * 3.6,
                        body_start - normal * 3.6,
                    ],
                    egui::Color32::from_rgb(55, 85, 63),
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(37, 61, 43)),
                ));
                painter.line_segment(
                    [
                        body_end + normal * 3.6,
                        body_end - normal * 3.6,
                    ],
                    egui::Stroke::new(1.3, egui::Color32::from_rgb(191, 215, 193)),
                );
            }
        }
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (icon, label) in [
                (UiIcon::Grid, tr("Интерактивные доски")),
                (UiIcon::Connector, tr("Связи")),
                (UiIcon::Users, tr("Совместная работа")),
                (UiIcon::History, tr("История")),
            ] {
                egui::Frame::new()
                    .fill(ui_surface_container())
                    .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                    .corner_radius(egui::CornerRadius::same(control_radius))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui.allocate_exact_size(
                                egui::vec2(18.0, 18.0),
                                egui::Sense::hover(),
                            );
                            paint_ui_icon(ui.painter(), icon_rect, icon, ui_primary());
                            ui.label(
                                egui::RichText::new(label)
                                    .size(12.0)
                                    .color(ui_on_surface_variant()),
                            );
                        });
                    });
            }
            egui::Frame::new()
                .fill(ui_surface_container())
                .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                .corner_radius(egui::CornerRadius::same(control_radius))
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let current_dark = *dark_theme;
                        if icon_button(
                            ui,
                            UiIcon::Moon,
                            current_dark,
                            current_dark,
                            egui::vec2(32.0, 32.0),
                        )
                        .on_hover_text(tr("Тёмная тема"))
                        .clicked()
                            && !current_dark
                        {
                            *dark_theme = true;
                            apply_workspace_visuals(ui.ctx(), true);
                        }
                        if icon_button(
                            ui,
                            UiIcon::Sun,
                            !current_dark,
                            !current_dark,
                            egui::vec2(32.0, 32.0),
                        )
                        .on_hover_text(tr("Светлая тема"))
                        .clicked()
                            && current_dark
                        {
                            *dark_theme = false;
                            apply_workspace_visuals(ui.ctx(), false);
                        }
                    });
                });
        });
    });
}

pub(crate) fn paint_project_preview(ui: &egui::Ui, rect: egui::Rect, summary: &ProjectSummary) {
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, egui::CornerRadius::same(12), ui_wall_surface());
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(12),
        egui::Stroke::new(
            1.0,
            if dark_theme_enabled() {
                ui_outline_variant()
            } else {
                egui::Color32::from_rgb(234, 234, 234)
            },
        ),
        egui::StrokeKind::Inside,
    );
    let grid_color = ui_outline_variant();
    let grid_color =
        egui::Color32::from_rgba_unmultiplied(grid_color.r(), grid_color.g(), grid_color.b(), 36);
    let mut x = rect.left() + 12.0;
    while x < rect.right() {
        let mut y = rect.top() + 12.0;
        while y < rect.bottom() {
            painter.circle_filled(egui::pos2(x, y), 1.0, grid_color);
            y += 18.0;
        }
        x += 18.0;
    }

    if summary.preview.is_empty() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            tr("Пустая доска"),
            egui::FontId::new(13.0, ui_font_medium()),
            ui_on_surface_variant(),
        );
        return;
    }

    let min_x = summary
        .preview
        .iter()
        .map(|sticker| sticker.x)
        .fold(f32::INFINITY, f32::min);
    let min_y = summary
        .preview
        .iter()
        .map(|sticker| sticker.y)
        .fold(f32::INFINITY, f32::min);
    let max_x = summary
        .preview
        .iter()
        .map(|sticker| sticker.x + sticker.width)
        .fold(f32::NEG_INFINITY, f32::max);
    let max_y = summary
        .preview
        .iter()
        .map(|sticker| sticker.y + sticker.height)
        .fold(f32::NEG_INFINITY, f32::max);
    let content = rect.shrink(12.0);
    let world_size = egui::vec2((max_x - min_x).max(1.0), (max_y - min_y).max(1.0));
    let scale = (content.width() / world_size.x)
        .min(content.height() / world_size.y)
        .clamp(0.01, 0.45);
    let world_center = egui::pos2((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
    let preview_center = content.center();
    for sticker in summary.preview.iter().rev() {
        let size = egui::vec2(
            (sticker.width * scale).clamp(44.0, 112.0),
            (sticker.height * scale).clamp(34.0, 84.0),
        );
        let center = preview_center
            + (egui::pos2(
                sticker.x + sticker.width * 0.5,
                sticker.y + sticker.height * 0.5,
            ) - world_center)
                * scale;
        let note_rect = egui::Rect::from_center_size(center, size);
        let radius = match sticker.shape.as_str() {
            "circle" => (size.x.min(size.y) * 0.5).clamp(0.0, 255.0) as u8,
            "round" => 16,
            _ => 12,
        };
        painter.rect_filled(
            note_rect.translate(egui::vec2(0.0, 3.0)),
            egui::CornerRadius::same(radius),
            egui::Color32::from_black_alpha(20),
        );
        painter.rect_filled(
            note_rect,
            egui::CornerRadius::same(radius),
            sticker_display_color(&sticker.color),
        );
        if size.x > 52.0 && size.y > 28.0 && !sticker.title.trim().is_empty() {
            painter.with_clip_rect(note_rect.shrink(6.0)).text(
                note_rect.left_top() + egui::vec2(6.0, 8.0),
                egui::Align2::LEFT_TOP,
                sticker.title.trim(),
                egui::FontId::new(9.0, ui_font_medium()),
                ui_on_surface(),
            );
        }
    }
}

pub(crate) fn terminal_text_item(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    width: f32,
    height: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let text = if selected {
        format!("> {label}")
    } else {
        label.to_owned()
    };
    let color = if selected || response.hovered() {
        ui_on_surface()
    } else {
        ui_on_surface_variant()
    };
    let text_rect = egui::Rect::from_min_max(
        rect.left_top() + egui::vec2(8.0, 0.0),
        rect.right_bottom() - egui::vec2(8.0, 0.0),
    );
    ui.painter().with_clip_rect(text_rect).text(
        egui::pos2(text_rect.left(), rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::new(13.0, ui_font_regular()),
        color,
    );
    response
}

pub(crate) fn sidebar_nav_item(
    ui: &mut egui::Ui,
    icon: UiIcon,
    label: &str,
    selected: bool,
    badge: Option<String>,
) -> bool {
    let enabled = ui.is_enabled();
    match ui_style() {
        UiStyle::Terminal => {
            let response =
                terminal_text_item(ui, label, selected && enabled, ui.available_width(), 34.0);
            if let Some(badge) = badge {
                let rect = response.rect;
                let badge_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.right() - 22.0, rect.center().y),
                    egui::vec2(28.0, 20.0),
                );
                ui.painter().text(
                    badge_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    badge,
                    egui::FontId::new(11.0, ui_font_regular()),
                    ui_on_surface_variant(),
                );
            }
            return enabled && response.clicked();
        }
        UiStyle::Minimalist | UiStyle::LumaGlass => {
            let glass = ui_style() == UiStyle::LumaGlass;
            let row_height = if glass { 34.0 } else { 28.0 };
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), row_height),
                egui::Sense::click(),
            );
            let fill = if enabled && selected {
                ui_surface_container_high()
            } else if enabled && response.hovered() {
                ui_surface_container_low()
            } else {
                egui::Color32::TRANSPARENT
            };
            if fill != egui::Color32::TRANSPARENT {
                if glass {
                    paint_glass_surface(
                        ui.painter(),
                        rect,
                        ui_corner_radius(),
                        response.hovered() || selected,
                        false,
                    );
                } else {
                    ui.painter().rect_filled(
                        rect,
                        egui::CornerRadius::same(ui_corner_radius()),
                        fill,
                    );
                }
            }
            let color = if enabled && selected {
                ui_on_surface()
            } else if enabled {
                ui_on_surface_variant()
            } else {
                ui_outline()
            };
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 16.0, rect.center().y),
                egui::vec2(15.0, 15.0),
            );
            paint_ui_icon(ui.painter(), icon_rect, icon, color);
            let label_right = rect.right() - if badge.is_some() { 34.0 } else { 8.0 };
            let label_rect = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 32.0, rect.top()),
                egui::pos2(label_right.max(rect.left() + 36.0), rect.bottom()),
            );
            ui.painter().with_clip_rect(label_rect).text(
                egui::pos2(rect.left() + 32.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::new(12.0, ui_font_regular()),
                color,
            );
            if let Some(badge) = badge {
                ui.painter().text(
                    egui::pos2(rect.right() - 12.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    badge,
                    egui::FontId::new(11.0, ui_font_regular()),
                    ui_on_surface_variant(),
                );
            }
            return enabled && response.clicked();
        }
    }
}

pub(crate) fn project_age_label(created_at: i64) -> String {
    let elapsed = now().saturating_sub(created_at).max(0);
    if elapsed < 60 {
        tr("Только что").to_owned()
    } else if elapsed < 3_600 {
        format!("{} {}", elapsed / 60, tr("мин. назад"))
    } else if elapsed < 86_400 {
        tr("Сегодня").to_owned()
    } else if elapsed < 172_800 {
        tr("Вчера").to_owned()
    } else {
        format!("{} {}", elapsed / 86_400, tr("дн. назад"))
    }
}

impl StickyApp {
    pub(crate) fn draw_room_creator(&mut self, ctx: &egui::Context) {
        if !self.show_room_creator {
            return;
        }
        let mut open = true;
        let mut create = false;
        let mut cancel = false;
        let terminal = ui_style() == UiStyle::Terminal;
        let title = tr(if self.share_after_room_setup {
            "Настроить общий доступ"
        } else {
            "Создать пароль"
        });
        let heading = ui_window_title(title);
        egui::Window::new(heading.clone())
            .id(egui::Id::unique("room-creator-dialog"))
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .frame(ui_dialog_frame(
                ui_surface_container_high(),
                if terminal { 16 } else { 20 },
            ))
            .show(ctx, |ui| {
                ui.set_min_width(390.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(heading)
                            .text_style(ui_text_style(if terminal {
                                "LabelLarge"
                            } else {
                                "TitleLarge"
                            }))
                            .color(ui_on_surface()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                self.loading.is_none(),
                                ui_text_button("×").min_size(egui::vec2(36.0, 36.0)),
                            )
                            .on_hover_text(tr("Закрыть"))
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(tr("Пароль для этой доски"))
                        .text_style(ui_text_style("TitleMedium"))
                        .color(ui_on_surface()),
                );
                ui.add_space(6.0);
                ui.label(if self.share_after_room_setup {
                    tr("После создания пароля откроется доступ по сети или Radmin VPN.")
                } else {
                    tr("Доска откроется локально. Общий доступ включается отдельно кнопкой Share.")
                });
                ui.add_space(20.0);

                if self.projects.is_empty() {
                    ui.label(tr("Сначала создайте проект, чтобы открыть его в комнате."));
                    if ui.add(ui_filled_button(tr("Создать проект"))).clicked() {
                        self.room_project_creation_pending = true;
                        self.show_room_creator = false;
                        self.show_project_creator = true;
                    }
                } else {
                    ui.label(tr("Проект"));
                    let selected_project = self
                        .room_project_id
                        .as_ref()
                        .and_then(|id| self.projects.iter().find(|project| &project.id == id))
                        .map(|project| project.name.clone())
                        .unwrap_or_else(|| tr("Выберите проект").to_owned());
                    egui::ComboBox::from_id_salt("room-project-picker")
                        .selected_text(selected_project)
                        .width(f32::INFINITY)
                        .show_ui(ui, |ui| {
                            for project in &self.projects {
                                if ui
                                    .selectable_label(
                                        self.room_project_id.as_deref()
                                            == Some(project.id.as_str()),
                                        &project.name,
                                    )
                                    .clicked()
                                {
                                    self.room_project_id = Some(project.id.clone());
                                    if self.room_name.trim().is_empty() {
                                        self.room_name = project.name.clone();
                                    }
                                }
                            }
                        });
                    ui.add_space(12.0);
                    ui.label(tr("Название комнаты"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.room_name)
                            .hint_text(tr("Например, Редизайн приложения"))
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(12.0);
                    ui.label(tr("Пароль комнаты"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.room_password)
                            .password(true)
                            .hint_text(tr("Не менее 8 символов"))
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(if self.share_after_room_setup {
                            tr("Участники увидят только выбранную доску.")
                        } else {
                            tr("Пароль понадобится, когда ты включишь общий доступ.")
                        })
                        .color(ui_on_surface_variant()),
                    );
                    ui.add_space(18.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                self.loading.is_none()
                                    && self.room_name.trim().chars().count() > 0
                                    && self.room_name.trim().chars().count() <= 60
                                    && self.room_password.trim().len() >= 8
                                    && self.room_project_id.is_some(),
                                ui_filled_button(if self.share_after_room_setup {
                                    tr("Создать пароль и поделиться")
                                } else {
                                    tr("Создать пароль и открыть доску")
                                }),
                            )
                            .clicked()
                        {
                            create = true;
                        }
                        if ui
                            .add_enabled(self.loading.is_none(), ui_outlined_button(tr("Отмена")))
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                    if self.loading.is_some() {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(tr("Открываем доступ к доске…"));
                        });
                    }
                }
            });
        if create {
            self.create_room();
        }
        if (cancel || !open) && self.loading.is_none() {
            self.show_room_creator = false;
            self.share_after_room_setup = false;
        }
    }

    pub(crate) fn draw_join_dialog(&mut self, ctx: &egui::Context) {
        let Some(peer) = self.joining_peer.clone() else {
            return;
        };
        let mut open = true;
        let mut connect = false;
        let mut cancel = false;
        let terminal = ui_style() == UiStyle::Terminal;
        egui::Window::new(ui_window_title(tr("Подключиться к Sticky")))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .frame(ui_dialog_frame(
                ui_surface_container_high(),
                if terminal { 16 } else { 20 },
            ))
            .show(ctx, |ui| {
                ui.set_min_width(320.0);
                ui.label(format!(
                    "{}: {}",
                    tr("Общее пространство"),
                    peer.name.trim_end_matches("._sticky._tcp.local.")
                ));
                ui.add_space(42.0);
                ui.label(tr("Введите пароль комнаты, установленный её создателем."));
                let password = ui.add(
                    egui::TextEdit::singleline(&mut self.peer_password)
                        .password(true)
                        .hint_text(tr("Пароль комнаты"))
                        .desired_width(f32::INFINITY),
                );
                if password.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    connect = true;
                }
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            self.loading.is_none() && !self.peer_password.is_empty(),
                            ui_filled_button(tr("Подключиться")),
                        )
                        .clicked()
                    {
                        connect = true;
                    }
                    if ui.add(ui_outlined_button(tr("Отмена"))).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if !open && self.loading.is_none() {
            self.joining_peer = None;
            self.peer_password.clear();
        }
        if connect && self.loading.is_none() {
            self.connect_to_peer();
        }
    }

    pub(crate) fn draw_note_editor(&mut self, ctx: &egui::Context) {
        let Some(id) = self.editing_sticker.clone() else {
            return;
        };
        let Some(index) = self.stickers.iter().position(|sticker| sticker.id == id) else {
            self.editing_sticker = None;
            return;
        };
        let mut sticker = self.stickers[index].clone();
        let mut open = true;
        let mut close_requested = false;
        let mut changed = false;
        let screen_size = ctx.content_rect().size();
        let terminal = ui_style() == UiStyle::Terminal;
        let arrow_mode = self.note_arrow_mode.as_deref() == Some(id.as_str());
        let editor_width = ((screen_size.x - 410.0).max(360.0) * 0.9).clamp(360.0, 1400.0);
        let editor_left = 190.0 + ((screen_size.x - 410.0).max(360.0) - editor_width) * 0.5;
        let editor_pos = egui::pos2(
            ctx.content_rect().left() + editor_left,
            ctx.content_rect().top() + screen_size.y * 0.08,
        );
        egui::Window::new(ui_window_title(tr("Редактор заметки")))
            .id(egui::Id::unique(("note-editor", id.as_str())))
            .open(&mut open)
            .default_pos(editor_pos)
            .default_size([editor_width, (screen_size.y * 0.84).clamp(480.0, 1000.0)])
            .resizable(true)
            .frame(ui_dialog_frame(
                sticker_display_color(&sticker.color),
                if terminal { 14 } else { 16 },
            ))
            .show(ctx, |ui| {
                ui.label(tr("Заголовок"));
                changed |= ui
                    .add(
                        egui::TextEdit::singleline(&mut sticker.title)
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY),
                    )
                    .changed();
                ui.add_space(8.0);
                ui.label(tr("Идея"));
                let body_font = egui::FontId::new(18.0, ui_font_regular());
                let previous_selection = self.text_selections.get(&id).copied();
                let body_styles = &sticker.text_styles;
                let mut body_layouter =
                    |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
                        let mut job = sticker_text_layout_job(
                            text.as_str(),
                            body_styles,
                            body_font.clone(),
                            ui_on_surface(),
                        );
                        job.wrap.max_width = wrap_width;
                        ui.fonts_mut(|fonts| fonts.layout_job(job))
                    };
                let body = egui::TextEdit::multiline(&mut sticker.body)
                    .id_salt(("note-editor-body", id.as_str()))
                    .desired_width(f32::INFINITY)
                    .desired_rows(18)
                    .font(body_font.clone())
                    .frame(egui::Frame::NONE)
                    .interactive(!arrow_mode)
                    .layouter(&mut body_layouter)
                    .show(ui);
                changed |= body.response.changed();
                if body.response.has_focus() && !self.selected_stickers.contains(&id) {
                    self.selected_stickers.clear();
                    self.selected_stickers.insert(id.clone());
                }
                let (pointer, primary_pressed, primary_down, primary_released) =
                    ctx.input(|input| {
                        (
                            input.pointer.interact_pos().or(input.pointer.hover_pos()),
                            input.pointer.button_pressed(egui::PointerButton::Primary),
                            input.pointer.button_down(egui::PointerButton::Primary),
                            input.pointer.button_released(egui::PointerButton::Primary),
                        )
                    });
                let cursor = pointer.map(|position| {
                    body.galley
                        .cursor_from_pos(position - body.galley_pos)
                        .index
                        .into()
                });
                let mut moved_selection = None;
                let drag_update = if self.text_move_mode
                    && !self
                        .active_positioned_text
                        .as_ref()
                        .is_some_and(|(active_id, _)| active_id == &id)
                {
                    update_text_drag(
                        &mut self.active_text_drag,
                        &id,
                        previous_selection,
                        pointer,
                        pointer.is_some_and(|position| body.response.rect.contains(position)),
                        cursor,
                        primary_pressed,
                        primary_down,
                        primary_released,
                        std::time::Instant::now(),
                    )
                } else {
                    self.active_text_drag = None;
                    TextDragUpdate::None
                };
                match drag_update {
                    TextDragUpdate::Waiting => {
                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                    }
                    TextDragUpdate::Active {
                        start,
                        end,
                        pointer,
                    } => {
                        paint_text_drag_preview(
                            ui,
                            &sticker.body,
                            start,
                            end,
                            pointer,
                            body_font.clone(),
                            ui_on_surface(),
                        );
                        ctx.request_repaint();
                    }
                    TextDragUpdate::Released {
                        source_id,
                        target_id,
                        start,
                        end,
                        pointer,
                        ..
                    } => {
                        if source_id == target_id && source_id == id {
                            if let Some((text, styles)) = extract_text_range(
                                &mut sticker.body,
                                &mut sticker.text_styles,
                                start,
                                end,
                            ) {
                                let rect = body.response.rect;
                                sticker.positioned_text.push(StickerTextBlock {
                                    text,
                                    styles,
                                    x: ((pointer.x - rect.left()) / rect.width().max(1.0))
                                        .clamp(0.0, 1.0),
                                    y: ((pointer.y - rect.top()) / rect.height().max(1.0))
                                        .clamp(0.0, 1.0),
                                });
                                changed = true;
                                moved_selection = Some((start, start));
                            }
                        }
                    }
                    TextDragUpdate::None => {}
                }
                if primary_released
                    && self
                        .active_text_drag
                        .as_ref()
                        .is_some_and(|drag| drag.sticker_id == id)
                {
                    self.active_text_drag = None;
                }
                if body.response.changed() {
                    reconcile_text_styles(
                        &self.stickers[index].body,
                        &sticker.body,
                        &mut sticker.text_styles,
                    );
                }
                let selection = body
                    .cursor_range
                    .or_else(|| body.state.cursor.char_range())
                    .map(|range| {
                        let range = range.as_sorted_char_range();
                        (range.start.into(), range.end.into())
                    });
                update_text_selection(
                    &mut self.text_selections,
                    &id,
                    body.response.has_focus(),
                    selection,
                );
                if body.response.has_focus() {
                    self.active_positioned_text = None;
                }
                if let Some(selection) = moved_selection {
                    self.text_selections.insert(id.clone(), selection);
                }
                let text_area = body.response.rect;
                let text_color = ui_on_surface();
                for block_index in 0..sticker.positioned_text.len() {
                    let block = sticker.positioned_text[block_index].clone();
                    let desired_position = egui::pos2(
                        text_area.left() + block.x * text_area.width(),
                        text_area.top() + block.y * text_area.height(),
                    );
                    let block_left = desired_position
                        .x
                        .clamp(text_area.left(), text_area.right());
                    let wrap_width = (text_area.right() - block_left).max(1.0);
                    let galley = positioned_text_galley(
                        ui,
                        &block,
                        body_font.clone(),
                        text_color,
                        wrap_width,
                    );
                    let block_position = egui::pos2(
                        block_left,
                        desired_position.y.clamp(
                            text_area.top(),
                            (text_area.bottom() - galley.size().y).max(text_area.top()),
                        ),
                    );
                    let rect = egui::Rect::from_min_size(
                        block_position,
                        egui::vec2(wrap_width, galley.size().y),
                    );
                    let mut restore_positioned_text = false;
                    let mut delete_positioned_text = false;
                    let mut editable_text = block.text.clone();
                    let mut editable_styles = block.styles.clone();
                    let old_text = editable_text.clone();
                    let editable_font = body_font.clone();
                    let output = ui
                        .scope_builder(
                            egui::UiBuilder::new()
                                .id_salt(("positioned-note-text-edit", id.as_str(), block_index))
                                .max_rect(rect),
                            |child| {
                                egui::TextEdit::multiline(&mut editable_text)
                                    .id_salt((
                                        "positioned-note-text-edit",
                                        id.as_str(),
                                        block_index,
                                    ))
                                    .desired_width(rect.width())
                                    .desired_rows(1)
                                    .font(editable_font.clone())
                                    .text_color(text_color)
                                    .min_size(rect.size())
                                    .frame(egui::Frame::NONE)
                                    .show(child)
                            },
                        )
                        .inner;
                    let response = &output.response;
                    if response.changed() {
                        reconcile_text_styles(&old_text, &editable_text, &mut editable_styles);
                        sticker.positioned_text[block_index].text = editable_text;
                        sticker.positioned_text[block_index].styles = editable_styles;
                        changed = true;
                    }
                    if let Some(range) = output.cursor_range {
                        let range = range.as_sorted_char_range();
                        let selection = (range.start.into(), range.end.into());
                        if selection.0 != selection.1 {
                            self.positioned_text_selections
                                .insert((id.clone(), block_index), selection);
                            self.active_positioned_text = Some((id.clone(), block_index));
                        }
                    }
                    if response.has_focus() {
                        self.active_positioned_text = Some((id.clone(), block_index));
                    }
                    response.context_menu(|menu| {
                        if menu.button(tr("Вернуть текст в редактор")).clicked()
                        {
                            restore_positioned_text = true;
                            menu.close();
                        }
                        if menu.button(tr("Удалить текст")).clicked() {
                            delete_positioned_text = true;
                            menu.close();
                        }
                    });
                    if self.text_move_mode {
                        let (pointer, primary_pressed, primary_down, primary_released) =
                            ctx.input(|input| {
                                (
                                    input.pointer.interact_pos().or(input.pointer.hover_pos()),
                                    input.pointer.button_pressed(egui::PointerButton::Primary),
                                    input.pointer.button_down(egui::PointerButton::Primary),
                                    input.pointer.button_released(egui::PointerButton::Primary),
                                )
                            });
                        let selection = self
                            .positioned_text_selections
                            .get(&(id.clone(), block_index))
                            .copied();
                        let drag_id = format!("positioned-note-text:{}:{}", id, block_index);
                        let cursor =
                            pointer
                                .filter(|position| rect.contains(*position))
                                .map(|position| {
                                    output
                                        .galley
                                        .cursor_from_pos(position - output.galley_pos)
                                        .index
                                        .into()
                                });
                        if primary_pressed
                            && selection.is_some_and(|(start, end)| start < end)
                            && pointer.is_some_and(|position| rect.contains(position))
                        {
                            self.positioned_text_drag = Some((id.clone(), block_index));
                        }
                        let drag_update = update_text_drag_with_drop_target(
                            &mut self.active_positioned_text_drag,
                            &drag_id,
                            selection,
                            pointer,
                            pointer.is_some_and(|position| rect.contains(position)),
                            pointer.is_some_and(|position| text_area.contains(position)),
                            cursor,
                            primary_pressed,
                            primary_down,
                            primary_released,
                            std::time::Instant::now(),
                        );
                        match drag_update {
                            TextDragUpdate::Waiting => {
                                if self.positioned_text_drag.as_ref()
                                    == Some(&(id.clone(), block_index))
                                {
                                    ctx.request_repaint_after(std::time::Duration::from_millis(16));
                                }
                            }
                            TextDragUpdate::Active {
                                start,
                                end,
                                pointer,
                            } => {
                                if self.positioned_text_drag.as_ref()
                                    == Some(&(id.clone(), block_index))
                                {
                                    paint_text_drag_preview(
                                        ui,
                                        &block.text,
                                        start,
                                        end,
                                        pointer,
                                        body_font.clone(),
                                        text_color,
                                    );
                                    ctx.request_repaint();
                                }
                            }
                            TextDragUpdate::Released {
                                start,
                                end,
                                pointer,
                                ..
                            } => {
                                if let Some((source_id, source_index)) =
                                    self.positioned_text_drag.take()
                                    && source_id == id
                                    && move_positioned_text_range(
                                        &mut sticker,
                                        source_index,
                                        start,
                                        end,
                                        [
                                            (pointer.x + 12.0 - text_area.left())
                                                / text_area.width().max(1.0),
                                            (pointer.y + 12.0 - text_area.top())
                                                / text_area.height().max(1.0),
                                        ],
                                    )
                                {
                                    self.positioned_text_selections
                                        .insert((source_id.clone(), source_index), (start, start));
                                    changed = true;
                                }
                            }
                            TextDragUpdate::None => {}
                        }
                    }
                    if restore_positioned_text {
                        append_positioned_text_to_body(
                            &mut sticker.body,
                            &mut sticker.text_styles,
                            &block,
                        );
                        sticker.positioned_text.remove(block_index);
                        changed = true;
                    } else if delete_positioned_text {
                        sticker.positioned_text.remove(block_index);
                        changed = true;
                    }
                }
                if arrow_mode {
                    let arrow_response = ui.interact(
                        body.response.rect,
                        ui.make_persistent_id(("note-editor-arrow", id.as_str())),
                        egui::Sense::drag(),
                    );
                    let local_position = |position: egui::Pos2| {
                        [
                            ((position.x - body.response.rect.left())
                                / body.response.rect.width().max(1.0))
                            .clamp(0.0, 1.0),
                            ((position.y - body.response.rect.top())
                                / body.response.rect.height().max(1.0))
                            .clamp(0.0, 1.0),
                        ]
                    };
                    if arrow_response.drag_started()
                        && let Some(position) = ctx.input(|input| input.pointer.interact_pos())
                    {
                        let point = local_position(position);
                        self.pending_note_arrow = Some((id.clone(), point, point));
                    }
                    if arrow_response.dragged()
                        && let Some(position) = ctx.input(|input| input.pointer.interact_pos())
                        && let Some((pending_id, start, _)) = self.pending_note_arrow.clone()
                        && pending_id == id
                    {
                        self.pending_note_arrow =
                            Some((id.clone(), start, local_position(position)));
                    }
                    if arrow_response.drag_stopped()
                        && let Some((pending_id, start, end)) = self.pending_note_arrow.take()
                        && pending_id == id
                        && start != end
                    {
                        sticker.note_arrows.push(StickerArrow {
                            start,
                            end,
                            style: self.note_arrow_style,
                        });
                        changed = true;
                    }
                }
                for arrow in &sticker.note_arrows {
                    paint_sticker_arrow(
                        &ui.painter().with_clip_rect(body.response.rect),
                        body.response.rect,
                        arrow,
                        ui_primary(),
                        1.0,
                    );
                }
                if let Some((pending_id, start, end)) = &self.pending_note_arrow
                    && pending_id == &id
                {
                    paint_sticker_arrow(
                        &ui.painter().with_clip_rect(body.response.rect),
                        body.response.rect,
                        &StickerArrow {
                            start: *start,
                            end: *end,
                            style: self.note_arrow_style,
                        },
                        ui_primary(),
                        1.0,
                    );
                }
                ui.label(
                    egui::RichText::new(tr("Изменения сохраняются автоматически."))
                        .small()
                        .color(ui_outline()),
                );
                ui.horizontal(|ui| {
                    if ui.button(tr("Закрыть")).clicked() {
                        close_requested = true;
                    }
                });
            });
        if close_requested {
            open = false;
        }
        if ctx.input(|input| input.pointer.button_released(egui::PointerButton::Primary))
            && self.active_positioned_text_drag.is_some()
        {
            self.active_positioned_text_drag = None;
            self.positioned_text_drag = None;
        }
        if changed {
            if !self.pending_edits.contains(&id) {
                self.push_undo_snapshot();
            }
            sticker.updated_at = now();
            self.stickers[index] = sticker;
            self.pending_edits.insert(id.clone());
        }
        if !open {
            if self.pending_edits.remove(&id) {
                self.save_sticker(&self.stickers[index].clone());
                self.record_history(tr("Изменён текст стикера"));
            }
            self.editing_sticker = None;
        }
    }
}
