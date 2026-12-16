use super::glass::{glass_backdrop_shape, paint_glass_overlay};
use crate::*;
use std::ops::RangeInclusive;

fn size_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: RangeInclusive<f64>,
) -> egui::Response {
    ui.label(
        egui::RichText::new(label)
            .text_style(ui_text_style("LabelMedium"))
            .color(ui_on_surface_variant()),
    );
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.selection.bg_fill = ui_primary();
        visuals.selection.stroke.color = ui_on_primary();
        visuals.widgets.inactive.bg_fill = ui_surface_container_highest();
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.2, ui_outline());
        visuals.widgets.hovered.bg_fill = ui_primary_container();
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, ui_primary());
        visuals.widgets.active.bg_fill = ui_primary();
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5, ui_primary());
        ui.horizontal(|ui| {
            let slider_width = (ui.available_width() - 48.0).max(56.0);
            let slider = ui.add_sized(
                [slider_width, 24.0],
                egui::Slider::new(value, range)
                    .show_value(false)
                    .trailing_fill(true),
            );
            let (value_rect, _) =
                ui.allocate_exact_size(egui::vec2(48.0, 24.0), egui::Sense::hover());
            ui.painter().text(
                value_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{value:.2}"),
                egui::FontId::new(13.0, ui_font_medium()),
                ui_on_surface(),
            );
            slider
        })
    })
    .inner
    .inner
}

fn style_choice_tile(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    label: &str,
    selected: bool,
) -> egui::Response {
    let width = ui.available_width().clamp(104.0, 136.0);
    let image_size = (width - 12.0).min(88.0);
    let size = egui::vec2(width, image_size + 34.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let fill = if selected {
        ui_surface_container_low()
    } else if response.hovered() {
        ui_surface_container()
    } else {
        egui::Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(ui_corner_radius()), fill);
    if selected {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(ui_corner_radius()),
            egui::Stroke::new(1.0, ui_primary()),
            egui::StrokeKind::Inside,
        );
    }
    let image_rect = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.top() + 6.0 + image_size * 0.5),
        egui::vec2(image_size, image_size),
    );
    ui.painter().image(
        texture.id(),
        image_rect,
        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        egui::Color32::WHITE,
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 13.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::new(12.0, ui_font_medium()),
        if selected {
            ui_on_surface()
        } else {
            ui_on_surface_variant()
        },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn luma_glass_style_choice_tile(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let width = ui.available_width().clamp(104.0, 136.0);
    let image_size = (width - 12.0).min(88.0);
    let size = egui::vec2(width, image_size + 34.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            egui::CornerRadius::same(ui_corner_radius()),
            ui_surface_container_low(),
        );
    }
    let preview = egui::Rect::from_center_size(
        egui::pos2(rect.center().x, rect.top() + 6.0 + image_size * 0.5),
        egui::vec2(image_size, image_size),
    );
    let dark = dark_theme_enabled();
    ui.painter().rect_filled(
        preview,
        egui::CornerRadius::same(8),
        if dark {
            egui::Color32::from_rgb(25, 34, 47)
        } else {
            egui::Color32::from_rgb(225, 233, 243)
        },
    );
    let pane = preview.shrink2(egui::vec2(11.0, 15.0));
    ui.painter().rect_filled(
        pane.translate(egui::vec2(0.0, 3.0)),
        egui::CornerRadius::same(6),
        egui::Color32::from_black_alpha(24),
    );
    ui.painter().rect_filled(
        pane,
        egui::CornerRadius::same(6),
        if dark {
            egui::Color32::from_rgba_unmultiplied(225, 237, 250, 38)
        } else {
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 210)
        },
    );
    ui.painter().rect_stroke(
        pane,
        egui::CornerRadius::same(6),
        egui::Stroke::new(
            1.0,
            if dark {
                egui::Color32::from_white_alpha(120)
            } else {
                egui::Color32::from_rgb(176, 191, 210)
            },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().line_segment(
        [
            pane.left_top() + egui::vec2(7.0, 4.0),
            pane.right_top() - egui::vec2(7.0, 0.0),
        ],
        egui::Stroke::new(
            1.0,
            egui::Color32::from_white_alpha(if dark { 115 } else { 190 }),
        ),
    );
    if selected {
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::same(ui_corner_radius()),
            egui::Stroke::new(1.0, ui_primary()),
            egui::StrokeKind::Inside,
        );
    }
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 13.0),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::new(12.0, ui_font_medium()),
        if selected {
            ui_on_surface()
        } else {
            ui_on_surface_variant()
        },
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl StickyApp {
    pub(crate) fn draw_sidebar(&mut self, root_ui: &mut egui::Ui) {
        let screen_rect = root_ui.available_rect_before_wrap();
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let glass_effects = is_luma_glass() && luma_glass_effects_enabled();
        let sidebar_width = if minimalist { 154.0 } else { 232.0 };
        let mut backup_requested = false;
        let mut sidebar_backdrop_shape = None;
        let sidebar_panel = egui::Panel::left("sidebar")
            .default_size(sidebar_width)
            .resizable(false)
            .min_size(if minimalist { 148.0 } else { 164.0 })
            .max_size(280.0)
            .frame(
                egui::Frame::new()
                    .fill(if glass_effects {
                        egui::Color32::TRANSPARENT
                    } else {
                        ui_surface()
                    })
                    .stroke(if is_luma_glass() && !glass_effects {
                        egui::Stroke::new(1.0, ui_outline_variant())
                    } else {
                        egui::Stroke::NONE
                    })
                    .inner_margin(egui::Margin::symmetric(
                        if minimalist { 8 } else { 12 },
                        if terminal { 10 } else { 12 },
                    )),
            )
            .show(root_ui, |ui| {
                if glass_effects {
                    sidebar_backdrop_shape = Some(ui.painter().add(egui::Shape::Noop));
                }
                if terminal {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("STICKY")
                                .text_style(ui_text_style("TitleLarge"))
                                .color(ui_on_surface()),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("WORKSPACE")
                                    .text_style(ui_text_style("LabelSmall"))
                                    .color(ui_on_surface_variant()),
                            );
                        });
                    });
                } else if minimalist {
                    ui.horizontal(|ui| {
                        let (logo, _) =
                            ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        paint_app_logo(ui.painter(), logo, &self.app_logo_texture);
                        ui.label(
                            egui::RichText::new(tr("Sticky"))
                                .font(egui::FontId::new(14.0, ui_font_medium()))
                                .color(ui_on_surface()),
                        );
                    });
                } else {
                    ui.horizontal(|ui| {
                        let (logo, _) =
                            ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                        paint_app_logo(ui.painter(), logo, &self.app_logo_texture);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(tr("Sticky"))
                                    .text_style(ui_text_style("TitleLarge"))
                                    .color(ui_on_surface()),
                            );
                            ui.label(
                                egui::RichText::new(tr("Твои идеи. Всегда рядом."))
                                    .size(11.0)
                                    .color(ui_on_surface_variant()),
                            );
                        });
                    });
                }
                ui.add_space(if terminal || minimalist { 12.0 } else { 16.0 });
                if terminal {
                    egui::Frame::new()
                        .fill(ui_surface())
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(egui::CornerRadius::ZERO)
                        .inner_margin(egui::Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.add_sized(
                                [ui.available_width(), 30.0],
                                egui::TextEdit::singleline(&mut self.search_query)
                                    .font(egui::FontId::new(13.0, ui_font_regular()))
                                    .hint_text(tr("⌕  Поиск…"))
                                    .frame(egui::Frame::NONE)
                                    .align(egui::Align2::LEFT_CENTER),
                            );
                        });
                } else if minimalist {
                    ui.add_sized(
                        [ui.available_width(), 30.0],
                        egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text(tr("⌕  Поиск…"))
                            .align(egui::Align2::LEFT_CENTER),
                    );
                } else {
                    ui.add_sized(
                        [ui.available_width(), 48.0],
                        egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text(tr("⌕  Поиск…"))
                            .align(egui::Align2::LEFT_CENTER),
                    );
                }
                ui.add_space(if terminal || minimalist { 10.0 } else { 12.0 });
                let scroll_height = (ui.available_height()
                    - if terminal {
                        100.0
                    } else if minimalist {
                        150.0
                    } else {
                        220.0
                    })
                .max(180.0);
                egui::ScrollArea::vertical()
                    .max_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if minimalist || is_luma_glass() {
                            ui.spacing_mut().item_spacing.y = 4.0;
                        }
                        if sidebar_nav_item(
                            ui,
                            UiIcon::Home,
                            tr("Главная"),
                            self.workspace_view == WorkspaceView::Projects,
                            None,
                        ) {
                            self.workspace_view = WorkspaceView::Projects;
                            self.project_summaries_dirty = true;
                        }
                        if sidebar_nav_item(
                            ui,
                            UiIcon::Star,
                            tr("Избранное"),
                            self.workspace_view == WorkspaceView::Favorites,
                            None,
                        ) {
                            self.workspace_view = WorkspaceView::Favorites;
                            self.project_summaries_dirty = true;
                        }
                        if sidebar_nav_item(
                            ui,
                            UiIcon::Clock,
                            tr("Недавние"),
                            self.workspace_view == WorkspaceView::RecentProjects,
                            None,
                        ) {
                            self.workspace_view = WorkspaceView::RecentProjects;
                            self.project_summaries_dirty = true;
                        }
                        if sidebar_nav_item(
                            ui,
                            UiIcon::History,
                            tr("История"),
                            self.workspace_view == WorkspaceView::History,
                            None,
                        ) {
                            self.workspace_view = if self.workspace_view == WorkspaceView::History {
                                WorkspaceView::Board
                            } else {
                                WorkspaceView::History
                            };
                        }
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(if terminal {
                                    "PROJECTS"
                                } else {
                                    tr("МОИ ПРОЕКТЫ")
                                })
                                .text_style(ui_text_style("LabelSmall"))
                                .color(ui_on_surface_variant()),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(if terminal {
                                            ui_text_button("[+]").min_size(egui::vec2(34.0, 28.0))
                                        } else {
                                            ui_text_button("+").min_size(egui::vec2(26.0, 26.0))
                                        })
                                        .on_hover_text(tr("Создать проект"))
                                        .clicked()
                                    {
                                        self.project_name.clear();
                                        self.editing_project = None;
                                        self.show_project_creator = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);
                        let mut selected = None;
                        let query = self.search_query.trim().to_lowercase();
                        for project in &self.projects {
                            if terminal
                                && !query.is_empty()
                                && !project.name.to_lowercase().contains(&query)
                            {
                                continue;
                            }
                            let active = self.workspace_view == WorkspaceView::Board
                                && self.selected_project.as_deref() == Some(&project.id);
                            if sidebar_nav_item(ui, UiIcon::Folder, &project.name, active, None) {
                                selected = Some(project.id.clone());
                            }
                        }
                        if let Some(id) = selected {
                            self.select_project(id);
                        }
                    });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if self.remote.is_some() {
                        ui.add_space(64.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 40.0],
                                if terminal {
                                    ui_text_button("[DISCONNECT]")
                                } else {
                                    ui_outlined_button(tr("Отключиться от проекта"))
                                },
                            )
                            .on_hover_text(tr("Отключиться от проекта"))
                            .clicked()
                        {
                            self.leave_remote();
                        }
                    }
                });
            });
        if let Some(shape) = sidebar_backdrop_shape {
            let rect = sidebar_panel.response.rect;
            root_ui.painter().set(
                shape,
                glass_backdrop_shape(
                    rect,
                    0,
                    dark_theme_enabled(),
                    root_ui.ctx().input(|input| input.pointer.hover_pos()),
                ),
            );
            paint_glass_overlay(root_ui.painter(), rect, 0, dark_theme_enabled());
        }
        if minimalist || (is_luma_glass() && !glass_effects) {
            let rect = sidebar_panel.response.rect;
            root_ui.painter().line_segment(
                [rect.right_top(), rect.right_bottom()],
                egui::Stroke::new(
                    1.0,
                    if dark_theme_enabled() {
                        ui_outline_variant()
                    } else {
                        egui::Color32::from_rgb(234, 234, 234)
                    },
                ),
            );
            if is_luma_glass() && luma_glass_effects_enabled() {
                root_ui.painter().line_segment(
                    [
                        rect.right_top() - egui::vec2(1.0, 0.0),
                        rect.right_bottom() - egui::vec2(1.0, 0.0),
                    ],
                    egui::Stroke::new(0.7, egui::Color32::from_white_alpha(58)),
                );
            }
        }
        egui::Area::new(egui::Id::unique("sidebar-footer-controls"))
            .order(egui::Order::Foreground)
            .movable(false)
            .fixed_pos(egui::pos2(
                screen_rect.left() + if minimalist { 8.0 } else { 12.0 },
                screen_rect.bottom() - if minimalist { 76.0 } else { 54.0 },
            ))
            .constrain_to(screen_rect)
            .show(root_ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(if minimalist {
                        ui_surface()
                    } else {
                        ui_surface()
                    })
                    .stroke(if is_luma_glass() {
                        egui::Stroke::new(1.0, ui_outline_variant())
                    } else {
                        egui::Stroke::NONE
                    })
                    .corner_radius(egui::CornerRadius::same(if terminal {
                        0
                    } else {
                        ui_corner_radius()
                    }))
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .show(ui, |ui| {
                        ui.spacing_mut().interact_size = if minimalist {
                            egui::vec2(28.0, 26.0)
                        } else {
                            egui::vec2(30.0, 30.0)
                        };
                        ui.spacing_mut().item_spacing.x = 2.0;
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let footer_layout = if minimalist {
                            egui::Layout::top_down(egui::Align::LEFT)
                        } else {
                            egui::Layout::left_to_right(egui::Align::Center)
                        };
                        ui.with_layout(footer_layout, |ui| {
                            let mut language_changed = false;
                            let mut selected_style = ui_style();
                            let mut style_changed = false;
                            let mut settings_popup_backdrop = None;
                            let settings_menu_config = egui::menu::MenuConfig::default()
                                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
                            let settings_menu_config = if glass_effects {
                                settings_menu_config.style(|style: &mut egui::Style| {
                                    style.visuals.window_fill = egui::Color32::TRANSPARENT;
                                    style.visuals.window_stroke = egui::Stroke::NONE;
                                })
                            } else {
                                settings_menu_config
                            };
                            egui::menu::MenuButton::new(
                                egui::RichText::new(if terminal {
                                    "[SETTINGS]".to_owned()
                                } else {
                                    format!("⚙  {}", tr("Настройки"))
                                })
                                .color(ui_on_surface()),
                            )
                            .config(settings_menu_config)
                            .ui(ui, |ui| {
                                let popup_backdrop_shape =
                                    glass_effects.then(|| ui.painter().add(egui::Shape::Noop));
                                let theme_label = if self.dark_theme {
                                    tr("Светлая тема")
                                } else {
                                    tr("Тёмная тема")
                                };
                                if ui.button(theme_label).clicked() {
                                    self.dark_theme = !self.dark_theme;
                                    apply_workspace_visuals(ui.ctx(), self.dark_theme);
                                    self.persist_ui_preferences();
                                    ui.close();
                                }
                                ui.separator();
                                if is_luma_glass() {
                                    let mut glass_effects = luma_glass_effects_enabled();
                                    if ui_checkbox(
                                        ui,
                                        &mut glass_effects,
                                        tr("Размытие и преломление"),
                                    )
                                    .changed()
                                    {
                                        set_luma_glass_effects_enabled(glass_effects);
                                        self.persist_ui_preferences();
                                    }
                                    ui.separator();
                                }
                                ui_checkbox(ui, &mut self.show_grid, tr("Показывать сетку"));
                                ui_checkbox(
                                    ui,
                                    &mut self.inspector_layers,
                                    tr("Открыть список слоёв"),
                                );
                                ui.separator();
                                ui.label(tr("Имя автора"));
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.comment_author)
                                            .hint_text(tr("Имя для обсуждений"))
                                            .desired_width(150.0)
                                            .align(egui::Align2::LEFT_CENTER)
                                            .char_limit(60),
                                    );
                                    if self.comment_author != self.saved_comment_author
                                        && ui.add(ui_text_button(tr("Сохранить имя"))).clicked()
                                    {
                                        self.save_comment_author_setting();
                                    }
                                });
                                if terminal {
                                    if ui.add(ui_text_button(tr("Центрировать доску"))).clicked()
                                    {
                                        self.view_offset = egui::Vec2::ZERO;
                                        self.pan_velocity = egui::Vec2::ZERO;
                                        self.zoom_anchor = None;
                                        self.zoom = 1.0;
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui
                                        .add(ui_text_button(tr("Создать резервную копию")))
                                        .clicked()
                                    {
                                        backup_requested = true;
                                        ui.close();
                                    }
                                    ui.separator();
                                }
                                ui.label(tr("Визуальный стиль"));
                                ui.set_min_width(380.0);
                                ui.columns(3, |columns| {
                                    if style_choice_tile(
                                        &mut columns[0],
                                        &self.minimalist_style_texture,
                                        tr("Минималистичный"),
                                        selected_style == UiStyle::Minimalist,
                                    )
                                    .clicked()
                                    {
                                        selected_style = UiStyle::Minimalist;
                                        style_changed = true;
                                    }
                                    if style_choice_tile(
                                        &mut columns[1],
                                        &self.terminal_style_texture,
                                        "Terminal",
                                        selected_style == UiStyle::Terminal,
                                    )
                                    .clicked()
                                    {
                                        selected_style = UiStyle::Terminal;
                                        style_changed = true;
                                    }
                                    if luma_glass_style_choice_tile(
                                        &mut columns[2],
                                        "Luma Glass",
                                        selected_style == UiStyle::LumaGlass,
                                    )
                                    .clicked()
                                    {
                                        selected_style = UiStyle::LumaGlass;
                                        style_changed = true;
                                    }
                                });
                                ui.separator();
                                ui.label(tr("Язык интерфейса"));
                                language_changed |= ui
                                    .selectable_value(
                                        &mut self.language,
                                        UiLanguage::English,
                                        tr("English"),
                                    )
                                    .clicked();
                                language_changed |= ui
                                    .selectable_value(
                                        &mut self.language,
                                        UiLanguage::Russian,
                                        tr("Русский"),
                                    )
                                    .clicked();
                                if let Some(shape) = popup_backdrop_shape {
                                    settings_popup_backdrop = Some((
                                        ui.painter().clone(),
                                        shape,
                                        ui.min_rect().expand(8.0),
                                    ));
                                }
                            });
                            if let Some((painter, shape, rect)) = settings_popup_backdrop.take() {
                                painter.set(
                                    shape,
                                    glass_backdrop_shape(
                                        rect,
                                        14,
                                        dark_theme_enabled(),
                                        ui.ctx().input(|input| input.pointer.hover_pos()),
                                    ),
                                );
                                paint_glass_overlay(&painter, rect, 14, dark_theme_enabled());
                            }
                            if minimalist {
                                egui::menu::MenuButton::new(
                                    egui::RichText::new(format!("⋯  {}", tr("Подробнее")))
                                        .color(ui_on_surface()),
                                )
                                .ui(ui, |ui| {
                                    if ui.add(ui_text_button(tr("Центрировать доску"))).clicked()
                                    {
                                        self.view_offset = egui::Vec2::ZERO;
                                        self.pan_velocity = egui::Vec2::ZERO;
                                        self.zoom_anchor = None;
                                        self.zoom = 1.0;
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui
                                        .add(ui_text_button(tr("Создать резервную копию")))
                                        .clicked()
                                    {
                                        backup_requested = true;
                                        ui.close();
                                    }
                                });
                            }
                            if language_changed {
                                set_ui_language(self.language);
                                if let Err(error) =
                                    save_ui_language_db(&self.state.inner.database, self.language)
                                {
                                    self.set_message(format!(
                                        "{}: {error}",
                                        tr("Не удалось сохранить язык интерфейса")
                                    ));
                                }
                            }
                            if style_changed {
                                set_ui_style(selected_style);
                                apply_workspace_visuals(ui.ctx(), self.dark_theme);
                                if let Err(error) =
                                    save_ui_style_db(&self.state.inner.database, selected_style)
                                {
                                    self.set_message(format!(
                                        "{}: {error}",
                                        tr("Не удалось сохранить стиль интерфейса")
                                    ));
                                }
                                self.persist_ui_preferences();
                            }
                        });
                    });
            });
        if backup_requested
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Sticky backup", &["sqlite3"])
                .set_file_name("Sticky-backup.sqlite3")
                .save_file()
        {
            match create_database_backup(&self.state.inner.database, &path) {
                Ok(()) => self.set_message(format!(
                    "{}: {}",
                    tr("Резервная копия сохранена"),
                    path.display()
                )),
                Err(error) => self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось создать резервную копию")
                )),
            }
        }
    }

    pub(crate) fn draw_inspector(&mut self, root_ui: &mut egui::Ui) {
        if self.workspace_view != WorkspaceView::Board || root_ui.available_width() < 740.0 {
            return;
        }
        let mut layer_selection = None;
        let mut open_editor = None;
        let mut start_sticker_drawing = None;
        let mut stop_sticker_drawing = false;
        let mut remove_photo = None;
        let mut delete_id = None;
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let available_rect = root_ui.available_rect_before_wrap();
        let inspector_width = if terminal {
            250.0
        } else {
            self.toolbar_export_separator_x
                .map(|separator_x| (available_rect.right() - separator_x).max(1.0))
                .unwrap_or(250.0)
        };
        egui::Panel::right("board-inspector")
            .default_size(inspector_width)
            .resizable(false)
            .min_size(inspector_width)
            .max_size(inspector_width)
            .frame(
                egui::Frame::new()
                    .fill(ui_surface_container())
                    .inner_margin(egui::Margin::symmetric(10, if terminal { 4 } else { 12 })),
            )
            .show(root_ui, |ui| {
                ui.horizontal(|ui| {
                    if terminal {
                        let tab_width =
                            ((ui.available_width() - ui.spacing().item_spacing.x) * 0.5).max(0.0);
                        if terminal_text_item(
                            ui,
                            tr("Свойства"),
                            !self.inspector_layers,
                            tab_width,
                            28.0,
                        )
                        .clicked()
                        {
                            self.inspector_layers = false;
                        }
                        if terminal_text_item(
                            ui,
                            tr("Слои"),
                            self.inspector_layers,
                            tab_width,
                            28.0,
                        )
                        .clicked()
                        {
                            self.inspector_layers = true;
                        }
                    } else {
                        if ui
                            .selectable_label(!self.inspector_layers, tr("Свойства"))
                            .clicked()
                        {
                            self.inspector_layers = false;
                        }
                        if ui
                            .selectable_label(self.inspector_layers, tr("Слои"))
                            .clicked()
                        {
                            self.inspector_layers = true;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("board-inspector-content")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.inspector_layers {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} · {}",
                                    tr("СЛОИ"),
                                    self.stickers.len()
                                ))
                                .text_style(ui_text_style("LabelSmall"))
                                .color(ui_on_surface_variant()),
                            );
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for sticker in self.stickers.iter().rev() {
                                        let active = self.selected_stickers.contains(&sticker.id);
                                        let title = if sticker.title.trim().is_empty() {
                                            tr("Заметка")
                                        } else {
                                            sticker.title.as_str()
                                        };
                                        let clicked = if terminal {
                                            terminal_text_item(
                                                ui,
                                                title,
                                                active,
                                                ui.available_width(),
                                                30.0,
                                            )
                                            .clicked()
                                        } else {
                                            ui.selectable_label(active, format!("▤  {title}"))
                                                .clicked()
                                        };
                                        if clicked {
                                            layer_selection = Some(sticker.id.clone());
                                        }
                                    }
                                });
                        } else {
                            let selected = self
                                .stickers
                                .iter()
                                .position(|sticker| self.selected_stickers.contains(&sticker.id));
                            if let Some(index) = selected {
                                let mut sticker = self.stickers[index].clone();
                                let mut changed = false;
                                let mut snapshot_before_change = false;
                                let mut commit_change = false;
                                egui::Frame::new()
                                    .fill(ui_surface_container())
                                    .corner_radius(egui::CornerRadius::same(if terminal {
                                        2
                                    } else if minimalist {
                                        8
                                    } else {
                                        18
                                    }))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        if !terminal {
                                            let (swatch, _) = ui.allocate_exact_size(
                                                egui::vec2(ui.available_width(), 58.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().rect_filled(
                                                swatch,
                                                egui::CornerRadius::same(if minimalist {
                                                    6
                                                } else {
                                                    14
                                                }),
                                                sticker_display_color(&sticker.color),
                                            );
                                            ui.add_space(8.0);
                                        }
                                        ui.label(
                                            egui::RichText::new(
                                                if sticker.title.trim().is_empty() {
                                                    tr("Заметка")
                                                } else {
                                                    &sticker.title
                                                },
                                            )
                                            .text_style(ui_text_style("TitleSmall"))
                                            .color(ui_on_surface()),
                                        );
                                    });
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 40.0],
                                        ui_tonal_button(tr("Обсуждение")),
                                    )
                                    .clicked()
                                {
                                    self.open_comment_dialog(
                                        sticker.id.clone(),
                                        if sticker.title.trim().is_empty() {
                                            tr("Заметка").to_owned()
                                        } else {
                                            sticker.title.clone()
                                        },
                                    );
                                }
                                ui.add_space(12.0);
                                ui.label(tr("Цвет"));
                                if let Some(color) =
                                    sticker_color_swatch_row(ui, &sticker.color, 18.0)
                                    && sticker.color != color
                                {
                                    sticker.color = color.to_owned();
                                    changed = true;
                                    snapshot_before_change = true;
                                    commit_change = true;
                                }
                                ui.add_space(10.0);
                                ui.label(tr("Форма"));
                                let expanded_photo = is_photo_expanded(&sticker.shape);
                                let keep_text = photo_keeps_text(&sticker.shape);
                                let mut selected_shape =
                                    photo_base_shape(&sticker.shape).to_owned();
                                egui::ComboBox::from_id_salt((
                                    "inspector-shape",
                                    sticker.id.as_str(),
                                ))
                                .selected_text(match selected_shape.as_str() {
                                    "circle" => tr("Круглая"),
                                    "round" => tr("Мягкая"),
                                    "square" => tr("Квадратная"),
                                    _ => tr("Скруглённая"),
                                })
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for (shape, label) in [
                                        ("square", tr("Квадратная")),
                                        ("rounded", tr("Скруглённая")),
                                        ("round", tr("Мягкая")),
                                        ("circle", tr("Круглая")),
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut selected_shape,
                                                shape.to_owned(),
                                                label,
                                            )
                                            .clicked()
                                        {
                                            sticker.shape = if expanded_photo {
                                                expanded_photo_shape_with_text(
                                                    &selected_shape,
                                                    keep_text,
                                                )
                                            } else {
                                                selected_shape.clone()
                                            };
                                            changed = true;
                                            snapshot_before_change = true;
                                            commit_change = true;
                                        }
                                    }
                                });
                                if terminal {
                                    ui.label(
                                        egui::RichText::new(tr(
                                            "В Terminal стикеры квадратные; сохранённая форма появится в Minimalist.",
                                        ))
                                        .text_style(ui_text_style("BodySmall"))
                                        .color(ui_on_surface_variant()),
                                    );
                                }
                                ui.add_space(12.0);
                                ui.label(tr("Метка заметки"));
                                let marker_label = match sticker.marker.as_str() {
                                    "important" => tr("Важно !"),
                                    "idea" => tr("Идея 💡"),
                                    "question" => tr("Вопрос ?"),
                                    "todo" => tr("Задача ✓"),
                                    "custom" => tr("Своя метка"),
                                    _ => tr("Стандартный"),
                                };
                                egui::ComboBox::from_id_salt((
                                    "inspector-marker",
                                    sticker.id.as_str(),
                                ))
                                .selected_text(marker_label)
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for (marker, label) in [
                                        ("none", tr("Стандартный")),
                                        ("important", tr("Важно !")),
                                        ("idea", tr("Идея 💡")),
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut sticker.marker,
                                                marker.to_owned(),
                                                label,
                                            )
                                            .clicked()
                                        {
                                            changed = true;
                                            snapshot_before_change = true;
                                            commit_change = true;
                                        }
                                    }
                                });
                                if sticker.marker == "custom" {
                                    ui.add_space(6.0);
                                    ui.label(tr("Текст"));
                                    let marker_text = ui.add(
                                        egui::TextEdit::singleline(&mut sticker.marker_text)
                                            .hint_text(tr("Например: обсудить с командой"))
                                            .char_limit(80)
                                            .desired_width(f32::INFINITY),
                                    );
                                    if marker_text.changed() {
                                        changed = true;
                                        if !self.pending_edits.contains(&sticker.id) {
                                            snapshot_before_change = true;
                                        }
                                        self.pending_edits.insert(sticker.id.clone());
                                    }
                                    if marker_text.lost_focus()
                                        && self.pending_edits.remove(&sticker.id)
                                    {
                                        changed = true;
                                        commit_change = true;
                                    }
                                    ui.label(tr("Значок"));
                                    egui::ComboBox::from_id_salt((
                                        "inspector-marker-icon",
                                        sticker.id.as_str(),
                                    ))
                                    .selected_text(sticker.marker_icon.as_str())
                                    .width(ui.available_width())
                                    .show_ui(ui, |ui| {
                                        for icon in ["!", "?", "✓", "★", "●"] {
                                            if ui
                                                .selectable_value(
                                                    &mut sticker.marker_icon,
                                                    icon.to_owned(),
                                                    icon,
                                                )
                                                .clicked()
                                            {
                                                changed = true;
                                                snapshot_before_change = true;
                                                commit_change = true;
                                            }
                                        }
                                    });
                                }
                                ui.add_space(10.0);
                                let active_positioned_block = self
                                    .active_positioned_text
                                    .as_ref()
                                    .filter(|(id, _)| id == &sticker.id)
                                    .and_then(|(id, block_index)| {
                                        self.positioned_text_selections
                                            .get(&(id.clone(), *block_index))
                                            .copied()
                                            .map(|selection| (*block_index, selection))
                                    });
                                let text_selection = active_positioned_block
                                    .map(|(_, selection)| selection)
                                    .or_else(|| self.text_selections.get(&sticker.id).copied());
                                let mut text_style_action = None;
                                ui.menu_button(tr("Стиль текста"), |ui| {
                                    ui.add_enabled_ui(
                                        text_selection.is_some_and(|(start, end)| start < end),
                                        |ui| {
                                            ui_checkbox(
                                                ui,
                                                &mut self.text_move_mode,
                                                tr("Двигать текст"),
                                            )
                                            .on_hover_text(tr(
                                                "Перетащи выделение в карточку, чтобы вынести его отдельным блоком.",
                                            ));
                                        },
                                    );
                                    ui.separator();
                                    if let Some((start, end)) = text_selection
                                        && start < end
                                    {
                                        for (label, kind) in [
                                            (tr("Жирный"), "bold"),
                                            (tr("Подчёркнутый"), "underline"),
                                            (tr("Выделить цветом"), "highlight"),
                                        ] {
                                            let enabled = if let Some((block_index, _)) =
                                                active_positioned_block
                                            {
                                                sticker
                                                    .positioned_text
                                                    .get(block_index)
                                                    .is_some_and(|block| {
                                                        text_style_enabled(
                                                            &block.styles,
                                                            start..end,
                                                            kind,
                                                        )
                                                    })
                                            } else {
                                                text_style_enabled(
                                                    &sticker.text_styles,
                                                    start..end,
                                                    kind,
                                                )
                                            };
                                            let label = if enabled {
                                                format!("{}: {label}", tr("Снять"))
                                            } else {
                                                label.to_owned()
                                            };
                                            let button = if enabled {
                                                ui_tonal_button(label)
                                            } else {
                                                ui_text_button(label)
                                            };
                                            if ui.add(button).clicked()
                                            {
                                                text_style_action =
                                                    Some((
                                                        kind,
                                                        !enabled,
                                                        start,
                                                        end,
                                                        active_positioned_block
                                                            .map(|(block_index, _)| block_index),
                                                    ));
                                            }
                                        }
                                    } else {
                                        ui.label(tr("Сначала выделите фрагмент текста заметки."));
                                    }
                                });
                                if let Some((kind, enabled, start, end, block_index)) =
                                    text_style_action
                                {
                                    if let Some(block_index) = block_index
                                        && let Some(block) =
                                            sticker.positioned_text.get_mut(block_index)
                                        && update_text_style(
                                            &block.text,
                                            &mut block.styles,
                                            start..end,
                                            kind,
                                            enabled,
                                        )
                                    {
                                        changed = true;
                                    } else if block_index.is_none()
                                        && update_text_style(
                                            &sticker.body,
                                            &mut sticker.text_styles,
                                            start..end,
                                            kind,
                                            enabled,
                                        )
                                    {
                                        changed = true;
                                    }
                                    snapshot_before_change = true;
                                    commit_change = true;
                                }
                                ui.horizontal(|ui| {
                                    ui.label(tr("Форма стрелки"));
                                    egui::ComboBox::from_id_salt((
                                        "note-arrow-style",
                                        sticker.id.as_str(),
                                    ))
                                    .selected_text(tr(match self.note_arrow_style {
                                        StickerArrowStyle::Straight => "Прямая",
                                        StickerArrowStyle::Soft => "Мягкая",
                                    }))
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.note_arrow_style,
                                            StickerArrowStyle::Straight,
                                            tr("Прямая"),
                                        );
                                        ui.selectable_value(
                                            &mut self.note_arrow_style,
                                            StickerArrowStyle::Soft,
                                            tr("Мягкая"),
                                        );
                                    });
                                });
                                let drawing_arrow =
                                    self.note_arrow_mode.as_deref() == Some(sticker.id.as_str());
                                let arrow_button = if drawing_arrow {
                                    ui_tonal_button(tr("Завершить стрелку"))
                                } else {
                                    ui_outlined_button(tr("Рисовать стрелку в заметке"))
                                };
                                if ui
                                    .add(arrow_button)
                                    .on_hover_text(tr(
                                        "Нарисовать стрелку поверх выбранной заметки",
                                    ))
                                    .clicked()
                                {
                                    self.note_arrow_mode = if self.note_arrow_mode.as_deref()
                                        == Some(sticker.id.as_str())
                                    {
                                        None
                                    } else {
                                        Some(sticker.id.clone())
                                    };
                                }
                                if !sticker.note_arrows.is_empty()
                                    && ui
                                        .add(ui_text_button(tr("Удалить стрелки заметки")))
                                        .clicked()
                                {
                                    sticker.note_arrows.clear();
                                    changed = true;
                                    snapshot_before_change = true;
                                    commit_change = true;
                                }
                                ui.add_space(10.0);
                                ui.label(
                                    egui::RichText::new(tr("Размер"))
                                        .text_style(ui_text_style("TitleSmall"))
                                        .color(ui_on_surface()),
                                );
                                ui.add_space(4.0);
                                let width = size_slider(
                                    ui,
                                    tr("Ширина"),
                                    &mut sticker.width,
                                    160.0..=900.0,
                                );
                                snapshot_before_change |=
                                    width.drag_started() || (width.changed() && !width.dragged());
                                changed |= width.changed() || width.drag_stopped();
                                commit_change |=
                                    width.drag_stopped() || (width.changed() && !width.dragged());
                                let height = size_slider(
                                    ui,
                                    tr("Высота"),
                                    &mut sticker.height,
                                    150.0..=900.0,
                                );
                                snapshot_before_change |= height.drag_started()
                                    || (height.changed() && !height.dragged());
                                changed |= height.changed() || height.drag_stopped();
                                commit_change |= height.drag_stopped()
                                    || (height.changed() && !height.dragged());
                                let lock =
                                    ui_checkbox(ui, &mut sticker.locked, tr("Закрепить заметку"));
                                if lock.changed() {
                                    changed = true;
                                    snapshot_before_change = true;
                                    commit_change = true;
                                }
                                if sticker.image_data.is_some() {
                                    ui.add_space(6.0);
                                    let mut expanded = is_photo_expanded(&sticker.shape);
                                    let expansion = ui_checkbox(
                                        ui,
                                        &mut expanded,
                                        tr("Расширение фото"),
                                    )
                                        .on_hover_text(tr("Растянуть фото внутри стикера"));
                                    if expansion.changed() {
                                        changed = true;
                                        snapshot_before_change = true;
                                        commit_change = true;
                                        if expanded {
                                            sticker.shape = expanded_photo_shape(&sticker.shape);
                                        } else {
                                            sticker.shape =
                                                photo_base_shape(&sticker.shape).to_owned();
                                        }
                                    }
                                }
                                if is_photo_expanded(&sticker.shape) {
                                    ui.add_space(4.0);
                                    let mut keep_text = photo_keeps_text(&sticker.shape);
                                    if ui_checkbox(ui, &mut keep_text, tr("Оставить текст")).changed()
                                    {
                                        sticker.shape = expanded_photo_shape_with_text(
                                            &sticker.shape,
                                            keep_text,
                                        );
                                        changed = true;
                                        snapshot_before_change = true;
                                        commit_change = true;
                                    }
                                }
                                ui.add_space(12.0);
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 40.0],
                                        ui_outlined_button(
                                            if self.drawing_sticker.as_deref() == Some(&sticker.id)
                                            {
                                                tr("Завершить рисование")
                                            } else {
                                                tr("Рисовать на листке")
                                            },
                                        ),
                                    )
                                    .clicked()
                                {
                                    if self.drawing_sticker.as_deref() == Some(&sticker.id) {
                                        stop_sticker_drawing = true;
                                    } else {
                                        start_sticker_drawing = Some(sticker.id.clone());
                                    }
                                }
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 40.0],
                                        ui_outlined_button(tr("Открыть редактор")),
                                    )
                                    .clicked()
                                {
                                    open_editor = Some(sticker.id.clone());
                                }
                                if sticker.image_data.is_some()
                                    && ui
                                        .add_sized(
                                            [ui.available_width(), 40.0],
                                            ui_outlined_button(tr("Удалить фото")),
                                        )
                                        .clicked()
                                {
                                    remove_photo = Some(sticker.id.clone());
                                }
                                ui.add_space(8.0);
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 38.0],
                                        ui_danger_button(tr("Удалить заметку")),
                                    )
                                    .clicked()
                                {
                                    delete_id = Some(sticker.id.clone());
                                }
                                if changed {
                                    if snapshot_before_change {
                                        self.push_undo_snapshot();
                                    }
                                    sticker.updated_at = now();
                                    self.stickers[index] = sticker.clone();
                                    if commit_change {
                                        self.save_sticker(&sticker);
                                        self.record_history(tr("Изменены свойства заметки"));
                                    }
                                }
                            } else {
                                if minimalist {
                                    ui.add_space((ui.available_height() * 0.24).clamp(24.0, 160.0));
                                    ui.vertical_centered(|ui| {
                                        let (cursor_rect, _) = ui.allocate_exact_size(
                                            egui::vec2(72.0, 72.0),
                                            egui::Sense::hover(),
                                        );
                                        let cursor_color = ui_on_surface_variant();
                                        ui.painter().circle_filled(
                                            cursor_rect.center(),
                                            30.0,
                                            ui_surface_container_low(),
                                        );
                                        let circle_rect = egui::Rect::from_center_size(
                                            cursor_rect.center(),
                                            egui::vec2(60.0, 60.0),
                                        );
                                        paint_button_sheen(
                                            ui.painter(),
                                            circle_rect,
                                            30,
                                            true,
                                        );
                                        paint_ui_icon(
                                            ui.painter(),
                                            cursor_rect.shrink(14.0),
                                            UiIcon::Cursor,
                                            cursor_color,
                                        );
                                        for (start, end) in [
                                            (
                                                cursor_rect.center() + egui::vec2(0.0, -26.0),
                                                cursor_rect.center() + egui::vec2(0.0, -21.0),
                                            ),
                                            (
                                                cursor_rect.center() + egui::vec2(24.0, -18.0),
                                                cursor_rect.center() + egui::vec2(20.0, -14.0),
                                            ),
                                            (
                                                cursor_rect.center() + egui::vec2(26.0, 4.0),
                                                cursor_rect.center() + egui::vec2(21.0, 3.0),
                                            ),
                                        ] {
                                            ui.painter().line_segment(
                                                [start, end],
                                                egui::Stroke::new(
                                                    1.5,
                                                    cursor_color.gamma_multiply(0.75),
                                                ),
                                            );
                                        }
                                        ui.add_space(12.0);
                                        ui.label(
                                            egui::RichText::new(tr("Выбери объект на доске"))
                                                .text_style(ui_text_style("TitleSmall"))
                                                .color(ui_on_surface()),
                                        );
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(tr(
                                                    "Нажми на заметку или слой, чтобы изменить его свойства.",
                                                ))
                                                .text_style(ui_text_style("BodySmall"))
                                                .color(ui_on_surface_variant()),
                                            )
                                            .wrap(),
                                        );
                                    });
                                } else {
                                    ui.add_space(20.0);
                                    ui.label(
                                        egui::RichText::new(tr("Выбери объект на доске"))
                                            .color(ui_on_surface_variant()),
                                    );
                                }
                            }
                        }
                    });
            });
        if let Some(id) = layer_selection {
            self.selected_stickers.clear();
            self.selected_stickers.insert(id);
        }
        if let Some(id) = open_editor {
            self.editing_sticker = Some(id);
        }
        if let Some(id) = remove_photo {
            self.remove_sticker_photo(&id);
        }
        if let Some(id) = start_sticker_drawing {
            self.drawing_sticker = Some(id);
            self.current_sticker_stroke.clear();
            self.drawing_mode = false;
            self.eraser_mode = false;
        }
        if stop_sticker_drawing {
            self.drawing_sticker = None;
            self.current_sticker_stroke.clear();
        }
        if let Some(id) = delete_id {
            self.delete_sticker(&id);
        }
    }
}
