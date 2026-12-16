use crate::*;

fn paint_password_shimmer(painter: &egui::Painter, rect: egui::Rect, progress: f32) {
    let accent = ui_primary();
    let color_with_alpha =
        |alpha| egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha);
    painter.rect_filled(rect, egui::CornerRadius::same(16), color_with_alpha(20));

    let fill_right = rect.left() + rect.width() * progress;
    let fill_rect = egui::Rect::from_min_max(rect.min, egui::pos2(fill_right, rect.bottom()));
    if !fill_rect.is_negative() {
        painter.rect_filled(
            fill_rect,
            egui::CornerRadius::same(16),
            color_with_alpha(84),
        );
    }

    let shine_width = (rect.width() * 0.18).max(28.0);
    let shine_left = fill_right - shine_width * 0.5;
    for segment in 0..9 {
        let segment_width = shine_width / 9.0;
        let x = shine_left + segment as f32 * segment_width;
        let distance = (segment as f32 - 4.0).abs();
        let alpha = (90.0 * (1.0 - distance / 5.0)).max(8.0) as u8;
        let band = egui::Rect::from_min_max(
            egui::pos2(x, rect.top()),
            egui::pos2(x + segment_width, rect.bottom()),
        )
        .intersect(rect);
        if !band.is_negative() {
            painter.rect_filled(band, egui::CornerRadius::same(3), color_with_alpha(alpha));
        }
    }

    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(16),
        egui::Stroke::new(1.5, color_with_alpha(190)),
        egui::StrokeKind::Inside,
    );
}

fn password_dot_progress(index: usize, count: usize, elapsed: f32) -> f32 {
    let fill_duration = 0.18;
    let maximum_stagger = 0.42_f32.min(PASSWORD_DOTS_DURATION - fill_duration);
    let delay = if count > 1 {
        index as f32 / (count - 1) as f32 * maximum_stagger
    } else {
        0.0
    };
    ((elapsed - delay) / fill_duration).clamp(0.0, 1.0)
}

fn password_dot_color(progress: f32) -> egui::Color32 {
    let from = ui_outline_variant();
    let to = ui_primary();
    let channel = |start: u8, end: u8| {
        (f32::from(start) + (f32::from(end) - f32::from(start)) * progress).round() as u8
    };
    egui::Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

fn paint_login_password_dots(
    painter: &egui::Painter,
    rect: egui::Rect,
    count: usize,
    elapsed: f32,
) {
    let visible_count = count.min(((rect.width() - 24.0) / 9.5).max(1.0) as usize);
    if ui_style() == UiStyle::Terminal {
        let with_alpha = |color: egui::Color32, opacity: f32| {
            egui::Color32::from_rgba_unmultiplied(
                color.r(),
                color.g(),
                color.b(),
                (f32::from(color.a()) * opacity.clamp(0.0, 1.0)).round() as u8,
            )
        };
        for index in 0..visible_count {
            let progress = password_dot_progress(index, visible_count, elapsed);
            let x = rect.left() + 13.0 + index as f32 * 9.5;
            let color = password_dot_color(progress);
            painter.circle_filled(
                egui::pos2(x, rect.center().y),
                3.0,
                with_alpha(color, 1.0 - progress),
            );
            painter.text(
                egui::pos2(x, rect.center().y),
                egui::Align2::CENTER_CENTER,
                "=",
                egui::FontId::new(14.0, ui_font_regular()),
                with_alpha(color, progress),
            );
        }
        return;
    }

    if ui_style() == UiStyle::Minimalist {
        let bounce_duration = 0.24;
        let maximum_stagger = 0.38_f32.min(PASSWORD_DOTS_DURATION - bounce_duration);
        for index in 0..visible_count {
            let delay = if visible_count > 1 {
                index as f32 / (visible_count - 1) as f32 * maximum_stagger
            } else {
                0.0
            };
            let bounce_progress = ((elapsed - delay) / bounce_duration).clamp(0.0, 1.0);
            let lift = (bounce_progress * std::f32::consts::PI).sin();
            let x = rect.left() + 13.0 + index as f32 * 9.5;
            painter.circle_filled(
                egui::pos2(x, rect.center().y - lift * 7.0),
                3.0 + lift * 0.35,
                password_dot_color(lift),
            );
        }
        return;
    }

    for index in 0..visible_count {
        let progress = password_dot_progress(index, visible_count, elapsed);
        let eased = 1.0 - (1.0 - progress).powi(3);
        let x = rect.left() + 13.0 + index as f32 * 9.5;
        painter.circle_filled(
            egui::pos2(x, rect.center().y),
            3.0 + 0.3 * eased,
            password_dot_color(eased),
        );
    }
}

impl StickyApp {
    pub(crate) fn draw_startup(&mut self, root_ui: &mut egui::Ui, ctx: &egui::Context) {
        let progress = (self.startup_at.elapsed().as_secs_f32() / 0.9).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - progress).powi(3);
        let terminal = ui_style() == UiStyle::Terminal;
        let storage_status = if self.database_exists {
            "[ WAIT ] unlock local storage"
        } else {
            "[ WAIT ] configure local storage"
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui_app_background()))
            .show(root_ui, |ui| {
                let area = ui.available_rect_before_wrap();
                if terminal {
                    let panel_size =
                        egui::vec2(620.0, 254.0).min(area.size() - egui::vec2(48.0, 48.0));
                    let panel = egui::Rect::from_center_size(area.center(), panel_size);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(panel), |ui| {
                        egui::Frame::new()
                            .fill(ui_surface())
                            .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                            .corner_radius(egui::CornerRadius::same(2))
                            .inner_margin(egui::Margin::symmetric(24, 20))
                            .show(ui, |ui| {
                                ui.set_width((panel_size.x - 48.0).max(240.0));
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("STICKY // WORKSPACE")
                                            .text_style(ui_text_style("TitleMedium"))
                                            .color(ui_on_surface()),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new("[ LOCAL ]")
                                                    .text_style(ui_text_style("LabelSmall"))
                                                    .color(ui_on_surface_variant()),
                                            );
                                        },
                                    );
                                });
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("$")
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface_variant()),
                                    );
                                    ui.label(
                                        egui::RichText::new("sticky --workspace")
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface()),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new("[ OK   ] interface ready")
                                        .text_style(ui_text_style("BodySmall"))
                                        .color(ui_on_surface()),
                                );
                                ui.label(
                                    egui::RichText::new(storage_status)
                                        .text_style(ui_text_style("BodySmall"))
                                        .color(ui_on_surface_variant()),
                                );
                                ui.add_space(14.0);
                                let active_step = ((self.startup_at.elapsed().as_secs_f32() * 10.0)
                                    as usize)
                                    .min(8);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    ui.label(
                                        egui::RichText::new("[")
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface_variant()),
                                    );
                                    for step in 0..9 {
                                        let symbol = egui::RichText::new("=")
                                            .text_style(ui_text_style("BodyMedium"));
                                        ui.label(if step == active_step {
                                            symbol.strong().color(ui_primary())
                                        } else {
                                            symbol.color(ui_on_surface_variant())
                                        });
                                    }
                                    ui.label(
                                        egui::RichText::new("]")
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface_variant()),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("INITIALIZING")
                                            .text_style(ui_text_style("LabelSmall"))
                                            .color(ui_on_surface_variant()),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{:03}%",
                                                    (progress * 100.0).round() as u32
                                                ))
                                                .text_style(ui_text_style("LabelSmall"))
                                                .color(ui_on_surface()),
                                            );
                                        },
                                    );
                                });
                            });
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.add_space((area.height() * 0.34).max(80.0));
                        let (logo, _) =
                            ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
                        paint_app_logo(ui.painter(), logo, &self.app_logo_texture);
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new("Sticky")
                                .text_style(ui_text_style("HeadlineMedium"))
                                .color(ui_on_surface()),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(tr("Готовим пространство для твоих идей"))
                                .text_style(ui_text_style("BodyMedium"))
                                .color(ui_on_surface_variant()),
                        );
                        ui.add_space(22.0);
                        let (track, _) =
                            ui.allocate_exact_size(egui::vec2(180.0, 2.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            track,
                            egui::CornerRadius::ZERO,
                            ui_outline_variant(),
                        );
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(
                                track.min,
                                egui::vec2(track.width() * eased, track.height()),
                            ),
                            egui::CornerRadius::ZERO,
                            ui_primary(),
                        );
                        ui.painter().circle_filled(
                            egui::pos2(track.left() + track.width() * eased, track.center().y),
                            3.0,
                            ui_primary(),
                        );
                    });
                }
            });
        if progress < 1.0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    fn draw_entry_screen(
        &mut self,
        root_ui: &mut egui::Ui,
        ctx: &egui::Context,
        screen: EntryScreen,
    ) {
        let style = ui_style();
        if style == UiStyle::Terminal {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(ui_app_background())
                        .inner_margin(egui::Margin::symmetric(20, 18)),
                )
                .show(root_ui, |ui| self.draw_terminal_entry_content(ui, screen));
            self.draw_toast(ctx);
            return;
        }
        if style == UiStyle::Minimalist {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(ui_app_background())
                        .inner_margin(egui::Margin::symmetric(28, 24)),
                )
                .show(root_ui, |ui| self.draw_minimalist_entry_content(ui, screen));
            self.draw_toast(ctx);
            return;
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui_app_background())
                    .inner_margin(egui::Margin::symmetric(32, 24)),
            )
            .show(root_ui, |ui| {
                let draw_content = |this: &mut Self, ui: &mut egui::Ui| match screen {
                    EntryScreen::Welcome => this.draw_welcome_actions(ui),
                    EntryScreen::Join => this.draw_join_panel(ui),
                    EntryScreen::Projects => {}
                };
                if ui.available_width() >= 960.0 && ui.available_height() >= 620.0 {
                    ui.horizontal(|ui| {
                        let hero_width = (ui.available_width() * 0.53).clamp(400.0, 620.0);
                        let (hero_rect, _) = ui.allocate_exact_size(
                            egui::vec2(hero_width, ui.available_height()),
                            egui::Sense::hover(),
                        );
                        ui.scope_builder(egui::UiBuilder::new().max_rect(hero_rect), |ui| {
                            draw_auth_hero(
                                ui,
                                &self.app_logo_texture,
                                &mut self.auth_preview_tab,
                                &mut self.auth_preview_changed_at,
                                &mut self.dark_theme,
                            )
                        });
                        ui.add_space(24.0);
                        draw_content(self, ui);
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            draw_auth_hero(
                                ui,
                                &self.app_logo_texture,
                                &mut self.auth_preview_tab,
                                &mut self.auth_preview_changed_at,
                                &mut self.dark_theme,
                            );
                            ui.add_space(20.0);
                            draw_content(self, ui);
                        });
                }
            });
        self.draw_toast(ctx);
    }

    fn draw_minimalist_entry_content(&mut self, ui: &mut egui::Ui, screen: EntryScreen) {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(tr("Sticky"))
                    .text_style(ui_text_style("TitleMedium"))
                    .color(ui_on_surface()),
            );
            match screen {
                EntryScreen::Welcome => {
                    ui.add_space(64.0);
                    ui.label(
                        egui::RichText::new(tr("Твои проекты"))
                            .text_style(ui_text_style("HeadlineLarge"))
                            .color(ui_on_surface()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr(
                            "Локальные доски для заметок, рисунков и совместной работы.",
                        ))
                        .text_style(ui_text_style("BodyLarge"))
                        .color(ui_on_surface_variant()),
                    );
                    ui.add_space(24.0);
                    if ui
                        .add_sized(
                            [ui.available_width().min(360.0), 42.0],
                            ui_filled_button(tr("Открыть проекты")),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Projects;
                        self.password.clear();
                        self.auth_error = None;
                    }
                    ui.add_space(8.0);
                    if ui
                        .add_sized(
                            [ui.available_width().min(360.0), 38.0],
                            ui_outlined_button(tr("Подключиться к комнате")),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Join;
                        self.peers.clear();
                        self.joining_peer = None;
                        self.peer_password.clear();
                        self.auth_error = None;
                        self.discover();
                    }
                    ui.add_space(24.0);
                    ui.label(
                        egui::RichText::new(tr("Личные проекты хранятся на этом устройстве."))
                            .text_style(ui_text_style("BodySmall"))
                            .color(ui_on_surface_variant()),
                    );
                }
                EntryScreen::Join => self.draw_join_panel(ui),
                EntryScreen::Projects => {}
            }
        });
    }

    fn draw_terminal_entry_content(&mut self, ui: &mut egui::Ui, screen: EntryScreen) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("STICKY")
                        .text_style(ui_text_style("TitleMedium"))
                        .color(ui_on_surface()),
                );
                ui.label(
                    egui::RichText::new("/ WORKSPACE")
                        .text_style(ui_text_style("BodySmall"))
                        .color(ui_on_surface_variant()),
                );
            });
            ui.add_space(10.0);
            ui.separator();
            match screen {
                EntryScreen::Welcome => {
                    ui.add_space(28.0);
                    ui.label(
                        egui::RichText::new(format!("> {}", tr("Твои проекты")))
                            .text_style(ui_text_style("HeadlineMedium"))
                            .color(ui_on_surface()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr(
                            "Локальные доски для заметок, рисунков и совместной работы.",
                        ))
                        .text_style(ui_text_style("BodyMedium"))
                        .color(ui_on_surface_variant()),
                    );
                    ui.add_space(22.0);
                    if ui
                        .add_sized(
                            [ui.available_width().min(360.0), 36.0],
                            ui_filled_button(format!("[*] {}", tr("Открыть проекты"))),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Projects;
                        self.password.clear();
                        self.auth_error = None;
                    }
                    ui.add_space(6.0);
                    if ui
                        .add_sized(
                            [ui.available_width().min(360.0), 36.0],
                            ui_outlined_button(format!("→ {}", tr("Подключиться к комнате"))),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Join;
                        self.peers.clear();
                        self.joining_peer = None;
                        self.peer_password.clear();
                        self.auth_error = None;
                        self.discover();
                    }
                    ui.add_space(20.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("[local]  ENCRYPTED STORAGE")
                            .text_style(ui_text_style("LabelSmall"))
                            .color(ui_on_surface_variant()),
                    );
                }
                EntryScreen::Join => self.draw_join_panel(ui),
                EntryScreen::Projects => {}
            }
        });
    }

    fn draw_welcome_actions(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(ui_surface_container())
            .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
            .corner_radius(egui::CornerRadius::same(30))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_min_width(340.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let (icon, _) =
                            ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                        paint_ui_icon(ui.painter(), icon, UiIcon::Grid, ui_primary());
                        ui.label(
                            egui::RichText::new(tr("ДОБРО ПОЖАЛОВАТЬ"))
                                .text_style(ui_text_style("LabelLarge"))
                                .color(ui_primary()),
                        );
                    });
                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new(tr("Идеям нужно пространство"))
                            .text_style(ui_text_style("HeadlineLarge"))
                            .color(ui_on_surface()),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(
                            tr("Создавай доски, собирай заметки и возвращайся к проектам в любой момент."),
                        )
                        .text_style(ui_text_style("BodyLarge"))
                        .color(ui_on_surface_variant()),
                    );
                    ui.add_space(28.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 54.0],
                            ui_filled_button(tr("Перейти к проектам")),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Projects;
                        self.password.clear();
                        self.auth_error = None;
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr("Создай пароль сессии или открой свои проекты."))
                            .text_style(ui_text_style("BodySmall"))
                            .color(ui_on_surface_variant()),
                    );
                    ui.add_space(20.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 50.0],
                            ui_outlined_button(tr("Присоединиться")),
                        )
                        .clicked()
                    {
                        self.entry_screen = EntryScreen::Join;
                        self.peers.clear();
                        self.joining_peer = None;
                        self.peer_password.clear();
                        self.auth_error = None;
                        self.discover();
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr("Выбери комнату в локальной сети и введи её пароль."))
                            .text_style(ui_text_style("BodySmall"))
                            .color(ui_on_surface_variant()),
                    );
                    ui.add_space(26.0);
                    ui.separator();
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let (icon, _) =
                            ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        paint_ui_icon(ui.painter(), icon, UiIcon::Lock, ui_secondary());
                        ui.label(
                            egui::RichText::new(tr("Личные проекты хранятся на этом устройстве."))
                                .text_style(ui_text_style("BodySmall"))
                                .color(ui_on_surface_variant()),
                        );
                    });
                });
            });
    }

    fn draw_join_panel(&mut self, ui: &mut egui::Ui) {
        let mut connect = false;
        let terminal = ui_style() == UiStyle::Terminal;
        egui::Frame::new()
            .fill(ui_surface_container())
            .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
            .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
            .inner_margin(egui::Margin::same(if terminal {
                14
            } else if ui_style() == UiStyle::Minimalist {
                18
            } else {
                24
            }))
            .show(ui, |ui| {
                ui.set_min_width(340.0);
                ui.vertical(|ui| {
                    if ui.add(ui_text_button(tr("← На главную"))).clicked() {
                        self.entry_screen = EntryScreen::Welcome;
                        self.joining_peer = None;
                        self.peer_password.clear();
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let (icon, _) =
                            ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                        paint_ui_icon(ui.painter(), icon, UiIcon::Users, ui_primary());
                        ui.label(
                            egui::RichText::new(tr("Присоединиться"))
                                .text_style(ui_text_style("HeadlineMedium"))
                                .color(ui_on_surface()),
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(tr(
                            "Подключись к общей комнате в локальной сети Sticky.",
                        ))
                        .text_style(ui_text_style("BodyMedium"))
                        .color(ui_on_surface_variant()),
                    );
                    ui.add_space(20.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(tr("КОМНАТЫ РЯДОМ"))
                                .text_style(ui_text_style("LabelLarge"))
                                .color(ui_on_surface_variant()),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let refresh = ui
                                .add_enabled(self.loading.is_none(), ui_text_button(tr("Обновить")))
                                .on_hover_text(tr("Повторить поиск устройств"));
                            if refresh.clicked() {
                                self.peers.clear();
                                self.joining_peer = None;
                                self.peer_password.clear();
                                self.discover();
                            }
                        });
                    });
                    ui.add_space(8.0);
                    if let Some(status) = self.loading.as_deref() {
                        egui::Frame::new()
                            .fill(ui_surface_container_low())
                            .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                            .inner_margin(egui::Margin::same(18))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        egui::RichText::new(status).color(ui_on_surface_variant()),
                                    );
                                });
                            });
                    } else if self.peers.is_empty() {
                        egui::Frame::new()
                            .fill(ui_surface_container_low())
                            .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                            .inner_margin(egui::Margin::same(18))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(tr("Пока комнат не видно"))
                                        .text_style(ui_text_style("TitleMedium"))
                                        .color(ui_on_surface()),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(tr(
                                        "На другом устройстве открой Sticky и включи общий доступ.",
                                    ))
                                    .text_style(ui_text_style("BodySmall"))
                                    .color(ui_on_surface_variant()),
                                );
                            });
                    } else {
                        egui::ScrollArea::vertical()
                            .max_height(160.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for peer in self.peers.clone() {
                                    let selected =
                                        self.joining_peer.as_ref().is_some_and(|current| {
                                            current.address == peer.address
                                                && current.port == peer.port
                                        });
                                    let label = peer
                                        .name
                                        .trim_end_matches("._sticky._tcp.local.")
                                        .to_owned();
                                    let button = egui::Button::new(
                                        egui::RichText::new(format!(
                                            "{label}  ·  {}",
                                            peer.address
                                        ))
                                        .color(
                                            if selected {
                                                ui_on_primary_container()
                                            } else {
                                                ui_on_surface()
                                            },
                                        ),
                                    )
                                    .fill(if selected {
                                        ui_primary_container()
                                    } else {
                                        ui_surface_container_low()
                                    })
                                    .stroke(egui::Stroke::new(
                                        1.0,
                                        if selected {
                                            ui_primary()
                                        } else {
                                            ui_outline_variant()
                                        },
                                    ))
                                    .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                                    .min_size(egui::vec2(ui.available_width(), 48.0));
                                    if ui.add(button).clicked() {
                                        self.joining_peer = Some(peer);
                                        self.peer_password.clear();
                                    }
                                    ui.add_space(6.0);
                                }
                            });
                    }

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(tr("Или подключиться по IP-адресу"))
                            .text_style(ui_text_style("LabelLarge"))
                            .color(ui_on_surface()),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let address_width = (ui.available_width() - 96.0).max(140.0);
                        ui.add_sized(
                            [address_width, 44.0],
                            egui::TextEdit::singleline(&mut self.manual_peer_address)
                                .hint_text(tr("IP или http://IP:43651")),
                        );
                        let can_connect =
                            self.loading.is_none() && !self.manual_peer_address.trim().is_empty();
                        if ui
                            .add_enabled(
                                can_connect,
                                ui_tonal_button(tr("Подключить")).min_size(egui::vec2(88.0, 44.0)),
                            )
                            .clicked()
                        {
                            self.prepare_manual_peer();
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(tr(
                            "Для Radmin VPN введи IPv4-адрес хоста из виртуальной сети.",
                        ))
                        .text_style(ui_text_style("BodySmall"))
                        .color(ui_on_surface_variant()),
                    );

                    if self.joining_peer.is_some() {
                        ui.add_space(16.0);
                        ui.label(
                            egui::RichText::new(tr("Пароль комнаты"))
                                .text_style(ui_text_style("LabelLarge"))
                                .color(ui_on_surface()),
                        );
                        ui.add_space(6.0);
                        let password = ui.add_sized(
                            [ui.available_width(), 46.0],
                            egui::TextEdit::singleline(&mut self.peer_password)
                                .password(true)
                                .hint_text(tr("Введи пароль с другого устройства"))
                                .id_salt("welcome-join-password"),
                        );
                        connect = password.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        ui.add_space(12.0);
                        if ui
                            .add_enabled(
                                self.loading.is_none() && !self.peer_password.is_empty(),
                                ui_filled_button(tr("Подключиться к комнате"))
                                    .min_size(egui::vec2(ui.available_width(), 50.0)),
                            )
                            .clicked()
                        {
                            connect = true;
                        }
                    }
                });
            });
        if connect && self.loading.is_none() {
            self.connect_to_peer();
        }
    }

    fn draw_project_password_dialog(&mut self, ctx: &egui::Context) {
        let screen_rect = ctx.content_rect();
        let terminal = ui_style() == UiStyle::Terminal;
        let minimalist = ui_style() == UiStyle::Minimalist;
        let exit_duration = if terminal {
            0.12
        } else if minimalist {
            PASSWORD_DIALOG_EXIT_DURATION
        } else {
            PASSWORD_DIALOG_ANIMATION_DURATION
        };
        let login_elapsed = self
            .login_transition_started_at
            .map(|started_at| started_at.elapsed().as_secs_f32());
        let target_open = !self.authenticated
            || login_elapsed.is_some_and(|elapsed| elapsed < PASSWORD_DOTS_DURATION);
        let animation_duration = if target_open {
            PASSWORD_DIALOG_ANIMATION_DURATION
        } else {
            exit_duration
        };
        let reveal = ctx.animate_bool_with_time(
            egui::Id::unique("project-password-dialog-reveal"),
            target_open,
            animation_duration,
        );
        if target_open && reveal < 1.0 || !target_open && reveal > 0.0 {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        if !target_open && reveal <= 0.001 {
            return;
        }

        egui::Area::new(egui::Id::unique("project-password-dialog-backdrop"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen_rect.min)
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_min_size(screen_rect.size());
                let (rect, _) = ui.allocate_exact_size(screen_rect.size(), egui::Sense::click());
                ui.painter().rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_black_alpha((150.0 * reveal).round() as u8),
                );
            });

        let configured = self
            .state
            .inner
            .password_hash
            .read()
            .map(|hash| hash.is_some())
            .unwrap_or(false);
        let project_name = self
            .pending_project_id
            .as_ref()
            .and_then(|id| self.projects.iter().find(|project| &project.id == id))
            .map(|project| project.name.clone())
            .unwrap_or_default();
        let width = (screen_rect.width() - 32.0).min(440.0).max(320.0);
        let ease_out = |progress: f32| 1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3);
        let terminal_field_only = terminal
            && self.authenticated
            && login_elapsed
                .is_some_and(|elapsed| elapsed < PASSWORD_DOTS_DURATION + exit_duration);
        let terminal_content_exit_duration = 0.16;
        let terminal_content_fading = terminal_field_only
            && login_elapsed.is_some_and(|elapsed| elapsed < terminal_content_exit_duration);
        let terminal_content_opacity = login_elapsed.map_or(1.0, |elapsed| {
            1.0 - ease_out(elapsed / terminal_content_exit_duration)
        });
        let minimalist_shrinking = minimalist
            && self.authenticated
            && login_elapsed.is_some_and(|elapsed| {
                elapsed >= PASSWORD_DOTS_DURATION
                    && elapsed < PASSWORD_DOTS_DURATION + exit_duration
            });
        let submit_progress = ease_out((reveal - 0.72) / 0.28);
        let cancel_progress = ease_out((reveal - 0.86) / 0.14);
        let mut submit = false;
        let mut cancel = false;
        egui::Area::new(egui::Id::unique("project-password-dialog"))
            .order(egui::Order::Foreground)
            .anchor(
                egui::Align2::CENTER_CENTER,
                egui::vec2(0.0, 18.0 * (1.0 - reveal)),
            )
            .show(ctx, |ui| {
                let growth = 0.86 + reveal * 0.14;
                let compact_width = width.min(300.0).max(240.0);
                let terminal_width = login_elapsed
                    .map(|elapsed| {
                        let progress = (elapsed - terminal_content_exit_duration)
                            / (PASSWORD_DOTS_DURATION - terminal_content_exit_duration);
                        width + (compact_width - width) * ease_out(progress)
                    })
                    .unwrap_or(width);
                ui.set_width(if terminal_field_only {
                    terminal_width
                } else if minimalist_shrinking {
                    width
                } else {
                    width * growth
                });
                ui.set_opacity(reveal);
                egui::Frame::new()
                    .fill(ui_surface_container_high())
                    .stroke(egui::Stroke::new(
                        if terminal { 1.0 } else { 0.6 },
                        ui_outline_variant(),
                    ))
                    .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                    .inner_margin(egui::Margin::same(
                        ((if terminal { 16.0 } else { 18.0 }) + reveal * 8.0) as i8,
                    ))
                    .show(ui, |ui| {
                        if !terminal_field_only || terminal_content_fading {
                            ui.scope(|ui| {
                                if terminal_field_only {
                                    ui.set_opacity(terminal_content_opacity);
                                }
                                ui.horizontal(|ui| {
                                if terminal {
                                    ui.label(
                                        egui::RichText::new("[ LOCKED ]")
                                            .text_style(ui_text_style("LabelSmall"))
                                            .color(ui_on_surface_variant()),
                                    );
                                } else {
                                    let (icon, _) = ui.allocate_exact_size(
                                        egui::vec2(32.0, 32.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        icon,
                                        egui::CornerRadius::same(ui_corner_radius()),
                                        ui_primary_container(),
                                    );
                                    paint_ui_icon(
                                        ui.painter(),
                                        icon.shrink(8.0),
                                        UiIcon::Lock,
                                        ui_primary(),
                                    );
                                }
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(if configured {
                                            tr("Вход в проект")
                                        } else {
                                            tr("Защити свои проекты")
                                        })
                                        .text_style(ui_text_style("HeadlineSmall"))
                                        .color(ui_on_surface()),
                                    );
                                    if !project_name.is_empty() {
                                        ui.label(
                                            egui::RichText::new(project_name)
                                                .text_style(ui_text_style("BodyMedium"))
                                                .color(ui_on_surface_variant()),
                                        );
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(
                                                !self.authenticated,
                                                ui_text_button(if terminal { "[X]" } else { "×" })
                                                    .min_size(egui::vec2(36.0, 36.0)),
                                            )
                                            .on_hover_text(tr("Отмена"))
                                            .clicked()
                                        {
                                            cancel = true;
                                        }
                                    },
                                );
                                });
                                ui.add_space(22.0);
                                ui.label(
                                    egui::RichText::new(if configured {
                                        tr("Введи пароль, чтобы открыть эту доску.")
                                    } else {
                                        tr("Создай пароль для всех локальных досок.")
                                    })
                                    .text_style(ui_text_style("BodyMedium"))
                                    .color(ui_on_surface_variant()),
                                );
                                ui.add_space(18.0);
                                ui.label(
                                    egui::RichText::new(if terminal {
                                        "[PASSWORD]"
                                    } else {
                                        tr("Пароль проектов")
                                    })
                                    .text_style(ui_text_style("LabelLarge"))
                                    .color(ui_on_surface()),
                                );
                                ui.add_space(6.0);
                            });
                        }
                        let mut password_response = None;
                        let password_field = egui::Frame::new()
                            .fill(ui_surface_container_highest())
                            .stroke(egui::Stroke::new(
                                1.0,
                                if self.auth_error.is_some() {
                                    ui_error()
                                } else {
                                    ui_outline_variant()
                                },
                            ))
                            .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                            .inner_margin(egui::Margin::symmetric(12, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let eye_size = if terminal_field_only {
                                        egui::Vec2::ZERO
                                    } else {
                                        egui::vec2(if terminal { 58.0 } else { 36.0 }, 36.0)
                                    };
                                    let text_width = (ui.available_width()
                                        - eye_size.x
                                        - if terminal_field_only {
                                            0.0
                                        } else {
                                            ui.spacing().item_spacing.x
                                        })
                                        .max(80.0);
                                    let response = ui.add_sized(
                                        [text_width, 42.0],
                                        egui::TextEdit::singleline(&mut self.password)
                                            .password(!self.show_password)
                                            .hint_text(if self.authenticated {
                                                ""
                                            } else if terminal {
                                                "[PASSWORD]"
                                            } else {
                                                tr("Пароль проектов")
                                            })
                                            .desired_width(f32::INFINITY)
                                            .align(egui::Align2::LEFT_CENTER)
                                            .frame(egui::Frame::NONE)
                                            .interactive(!self.authenticated)
                                            .id_salt("project-password"),
                                    );
                                    if response.changed() {
                                        self.auth_error = None;
                                    }
                                    password_response = Some(response);
                                    if !terminal_field_only {
                                        let eye =
                                        if terminal {
                                            ui.add_sized(
                                                [eye_size.x, eye_size.y],
                                                ui_text_button(if self.show_password {
                                                    "[HIDE]"
                                                } else {
                                                    "[SHOW]"
                                                }),
                                            )
                                            .on_hover_text(if self.show_password {
                                                tr("Скрыть пароль")
                                            } else {
                                                tr("Показать пароль")
                                            })
                                        } else {
                                            icon_button(
                                                ui,
                                                if self.show_password {
                                                    UiIcon::Eye
                                                } else {
                                                    UiIcon::EyeOff
                                                },
                                                false,
                                                self.show_password,
                                                eye_size,
                                            )
                                            .on_hover_text(if self.show_password {
                                                tr("Скрыть пароль")
                                            } else {
                                                tr("Показать пароль")
                                            })
                                        };
                                        if eye.clicked() && !self.authenticated {
                                            self.show_password = !self.show_password;
                                        }
                                    }
                                });
                            });
                        if let Some(password) = password_response.as_ref()
                            && password.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            && !self.authenticated
                        {
                            submit = true;
                        }
                        if let Some(elapsed) = login_elapsed
                            && elapsed < PASSWORD_DOTS_DURATION + exit_duration
                        {
                            let password_rect = password_response
                                .as_ref()
                                .map_or(password_field.response.rect, |response| response.rect);
                            paint_login_password_dots(
                                ui.painter(),
                                password_rect,
                                self.login_password_dot_count,
                                elapsed,
                            );
                        }
                        if !terminal_field_only || terminal_content_fading {
                            ui.scope(|ui| {
                                if terminal_field_only {
                                    ui.set_opacity(terminal_content_opacity);
                                }
                                ui.add_space(8.0);
                                let feedback_text =
                                    self.auth_error.as_deref().unwrap_or(if configured {
                                        tr("Этот пароль защищает все локальные доски.")
                                    } else {
                                        tr("Пароль понадобится при каждом входе в доску.")
                                    });
                                ui.label(
                                    egui::RichText::new(feedback_text)
                                        .text_style(ui_text_style("BodySmall"))
                                        .color(if self.auth_error.is_some() {
                                            ui_error()
                                        } else {
                                            ui_outline()
                                        }),
                                );
                                ui.add_space(18.0);
                                let button_width = ui.available_width();
                                ui.vertical_centered(|ui| {
                                ui.set_opacity(submit_progress);
                                if ui
                                    .add_enabled(
                                        !self.authenticated && submit_progress > 0.98,
                                        ui_filled_button(if configured {
                                            if terminal {
                                                "[OPEN]"
                                            } else {
                                                tr("Открыть доску")
                                            }
                                        } else if terminal {
                                            "[CREATE]"
                                        } else {
                                            tr("Создать пароль")
                                        })
                                        .min_size(egui::vec2(
                                            button_width * (0.9 + submit_progress * 0.1),
                                            if terminal {
                                                38.0
                                            } else {
                                                40.0 + submit_progress * 8.0
                                            },
                                        )),
                                    )
                                    .clicked()
                                {
                                    submit = true;
                                }
                                });
                                ui.horizontal(|ui| {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.set_opacity(cancel_progress);
                                        if ui
                                            .add_enabled(
                                                !self.authenticated && cancel_progress > 0.98,
                                                ui_text_button(if terminal {
                                                    "[CANCEL]"
                                                } else {
                                                    tr("Отмена")
                                                })
                                                .min_size(egui::vec2(
                                                    0.0,
                                                    32.0 + cancel_progress * 8.0,
                                                )),
                                            )
                                            .clicked()
                                        {
                                            cancel = true;
                                        }
                                        },
                                    );
                                });
                                ui.add_space(10.0);
                                ui.label(
                                    egui::RichText::new(tr(
                                        "Пароль хранится в виде защищённого хэша на этом компьютере.",
                                    ))
                                    .text_style(ui_text_style("BodySmall"))
                                    .color(ui_on_surface_variant()),
                                );
                            });
                        }
                    });
                let transform = if minimalist_shrinking {
                    let elapsed = login_elapsed.unwrap_or(PASSWORD_DOTS_DURATION);
                    let progress = ease_out(
                        (elapsed - PASSWORD_DOTS_DURATION) / exit_duration,
                    );
                    let scale = 1.0 - progress * 0.94;
                    let center = ui.min_rect().center().to_vec2();
                    egui::emath::TSTransform::from_translation(center)
                        * egui::emath::TSTransform::from_scaling(scale)
                        * egui::emath::TSTransform::from_translation(-center)
                } else {
                    egui::emath::TSTransform::IDENTITY
                };
                ui.ctx().set_transform_layer(ui.layer_id(), transform);
            });

        if submit && !self.authenticated {
            self.authenticate();
        }
        if cancel && !self.authenticated {
            self.pending_project_id = None;
            self.authenticated = true;
            self.password.clear();
            self.auth_error = None;
        }
    }

    pub(crate) fn draw_auth(&mut self, root_ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.entry_screen == EntryScreen::Projects {
            self.draw_project_password_dialog(ctx);
            return;
        }
        if !self.auth_preview_initialized {
            self.auth_preview_changed_at = std::time::Instant::now();
            self.auth_preview_initialized = true;
        }
        match self.entry_screen {
            EntryScreen::Welcome => {
                self.draw_entry_screen(root_ui, ctx, EntryScreen::Welcome);
                return;
            }
            EntryScreen::Join => {
                self.draw_entry_screen(root_ui, ctx, EntryScreen::Join);
                return;
            }
            EntryScreen::Projects => {}
        }
        let configured = self
            .state
            .inner
            .password_hash
            .read()
            .map(|hash| hash.is_some())
            .unwrap_or(false);
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let login_elapsed = self
            .login_transition_started_at
            .map(|started_at| started_at.elapsed().as_secs_f32());
        let shimmer_progress = if terminal || minimalist {
            None
        } else {
            login_elapsed
                .filter(|elapsed| {
                    *elapsed < PASSWORD_DOTS_DURATION + PASSWORD_DIALOG_ANIMATION_DURATION
                })
                .map(|elapsed| (elapsed / PASSWORD_DOTS_DURATION).clamp(0.0, 1.0))
        };
        let card_exit_progress = if terminal || minimalist {
            login_elapsed
                .filter(|elapsed| {
                    *elapsed >= PASSWORD_DOTS_DURATION && *elapsed < PASSWORD_DOTS_DURATION + 0.12
                })
                .map(|elapsed| ((elapsed - PASSWORD_DOTS_DURATION) / 0.12).clamp(0.0, 1.0))
        } else {
            login_elapsed
                .map(|elapsed| {
                    ((elapsed - PASSWORD_DOTS_DURATION) / PASSWORD_DIALOG_ANIMATION_DURATION)
                        .clamp(0.0, 1.0)
                })
                .filter(|_| {
                    login_elapsed.is_some_and(|elapsed| {
                        elapsed >= PASSWORD_DOTS_DURATION
                            && elapsed < PASSWORD_DOTS_DURATION + PASSWORD_DIALOG_ANIMATION_DURATION
                    })
                })
        };
        if login_elapsed.is_some_and(|elapsed| {
            elapsed < PASSWORD_DOTS_DURATION + PASSWORD_DIALOG_ANIMATION_DURATION
        }) {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        let margin_x = if terminal {
            20
        } else if minimalist {
            28
        } else if root_ui.available_width() >= 960.0 {
            40
        } else {
            16
        };
        let margin_y = if terminal {
            18
        } else if minimalist {
            24
        } else if root_ui.available_height() >= 680.0 {
            28
        } else {
            12
        };
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui_app_background())
                    .inner_margin(egui::Margin::symmetric(margin_x, margin_y)),
            )
            .show(root_ui, |ui| {
                let wide_layout = !terminal && !minimalist && ui.available_width() >= 960.0;
                ui.horizontal(|ui| {
                    if wide_layout {
                        let hero_width = (ui.available_width() * 0.48).clamp(340.0, 620.0);
                        let (hero_rect, _) = ui.allocate_exact_size(
                            egui::vec2(hero_width, ui.available_height()),
                            egui::Sense::hover(),
                        );
                        ui.scope_builder(egui::UiBuilder::new().max_rect(hero_rect), |ui| {
                            draw_auth_hero(
                                ui,
                                &self.app_logo_texture,
                                &mut self.auth_preview_tab,
                                &mut self.auth_preview_changed_at,
                                &mut self.dark_theme,
                            )
                        });
                        ui.add_space(48.0);
                    }
                    let exit_progress = card_exit_progress.unwrap_or(0.0);
                    let exit_eased = 1.0 - (1.0 - exit_progress).powi(3);
                    let card_area = ui.available_rect_before_wrap();
                    let card_width = card_area.width().min(440.0);
                    let card_left = card_area.center().x - card_width * 0.5;
                    let exit_offset = if card_exit_progress.is_some() {
                        (ui.clip_rect().right() - card_left + 24.0) * exit_eased
                    } else {
                        0.0
                    };
                    let card_transform =
                        if (terminal || minimalist) && card_exit_progress.is_some() {
                        let center = card_area.center().to_vec2();
                        egui::emath::TSTransform::from_translation(center)
                            * egui::emath::TSTransform::from_scaling(1.0 - 0.025 * exit_eased)
                            * egui::emath::TSTransform::from_translation(-center)
                    } else {
                        egui::emath::TSTransform::from_translation(egui::vec2(exit_offset, 0.0))
                    };
                    ui.with_visual_transform(card_transform, |ui| {
                            ui.vertical_centered(|ui| {
                                let card_width = ui.available_width().min(440.0);
                                let compact = ui.available_height() < 680.0;
                                let card_height = if terminal {
                                    440.0
                                } else if minimalist {
                                    480.0
                                } else if compact {
                                    530.0
                                } else {
                                    600.0
                                };
                                ui.add_space(
                                    ((ui.available_height() - card_height).max(0.0)) * 0.5,
                                );
                                egui::Frame::new()
                                    .fill(ui_surface())
                                    .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                                    .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                                    .inner_margin(egui::Margin::same(if terminal {
                                        18
                                    } else if minimalist || compact {
                                        20
                                    } else {
                                        32
                                    }))
                                    .show(ui, |ui| {
                                        ui.set_width(
                                            (card_width - if compact { 40.0 } else { 64.0 })
                                                .max(280.0),
                                        );
                                        ui.set_min_height(if compact { 0.0 } else { 408.0 });
                                        let back = ui.add(ui_text_button(tr("← На главную")));
                                        if back.clicked()
                                            && self.login_transition_started_at.is_none()
                                        {
                                            self.pending_project_id = None;
                                            self.authenticated = true;
                                            self.entry_screen = EntryScreen::Projects;
                                            self.password.clear();
                                            self.auth_error = None;
                                        }
                                        ui.vertical_centered(|ui| {
                                            if terminal {
                                                ui.label(
                                                    egui::RichText::new("STICKY / AUTH")
                                                        .text_style(ui_text_style("LabelSmall"))
                                                        .color(ui_on_surface_variant()),
                                                );
                                            } else {
                                                let (logo, _) = ui.allocate_exact_size(
                                                    egui::vec2(48.0, 48.0),
                                                    egui::Sense::hover(),
                                                );
                                                paint_app_logo(
                                                    ui.painter(),
                                                    logo,
                                                    &self.app_logo_texture,
                                                );
                                            }
                                            ui.add_space(if compact { 12.0 } else { 20.0 });
                                            ui.label(
                                                egui::RichText::new(if configured {
                                                    tr("Вход в проект")
                                                } else {
                                                    tr("Защити свои проекты")
                                                })
                                                .text_style(ui_text_style(if configured {
                                                    "HeadlineMedium"
                                                } else {
                                                    "HeadlineSmall"
                                                }))
                                                .color(ui_on_surface()),
                                            );
                                            ui.add_space(6.0);
                                            ui.label(
                                                egui::RichText::new(if configured {
                                                    tr("Введи пароль, чтобы открыть эту доску.")
                                                } else {
                                                    tr("Создай пароль для всех локальных досок.")
                                                })
                                                .text_style(ui_text_style("BodyMedium"))
                                                .color(ui_outline()),
                                            );
                                        });
                                        ui.add_space(if compact { 16.0 } else { 26.0 });
                                        ui.label(
                                            egui::RichText::new(tr("Пароль проектов"))
                                                .text_style(ui_text_style("LabelLarge"))
                                                .color(ui_on_surface()),
                                        );
                                        ui.add_space(5.0);
                                        ui.label(
                                            egui::RichText::new(if configured {
                                                tr("Введи пароль, чтобы продолжить.")
                                            } else {
                                                tr("Не менее 8 символов")
                                            })
                                            .text_style(ui_text_style("BodySmall"))
                                            .color(ui_outline()),
                                        );
                                        ui.add_space(5.0);
                                        let mut password_response = None;
                                        let password_field = egui::Frame::new()
                                            .fill(ui_surface_container_highest())
                                            .stroke(egui::Stroke::new(
                                                1.0,
                                                if self.auth_error.is_some() {
                                                    ui_error()
                                                } else {
                                                    ui_outline_variant()
                                                },
                                            ))
                                            .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                                            .inner_margin(egui::Margin::symmetric(12, 4))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    let eye_size = egui::vec2(36.0, 36.0);
                                                    let text_width = (ui.available_width()
                                                        - eye_size.x
                                                        - ui.spacing().item_spacing.x)
                                                        .max(80.0);
                                                    let response = ui.add_sized(
                                                        [text_width, 42.0],
                                                        egui::TextEdit::singleline(
                                                            &mut self.password,
                                                        )
                                                        .password(!self.show_password)
                                                        .hint_text(
                                                            if self
                                                                .login_transition_started_at
                                                                .is_some()
                                                            {
                                                                ""
                                                            } else {
                                                                tr("Пароль проектов")
                                                            },
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .align(egui::Align2::LEFT_CENTER)
                                                        .frame(egui::Frame::NONE)
                                                        .interactive(
                                                            self.login_transition_started_at
                                                                .is_none(),
                                                        )
                                                        .id_salt("session-password"),
                                                    );
                                                    if response.changed() {
                                                        self.auth_error = None;
                                                    }
                                                    password_response = Some(response);
                                                    let eye = icon_button(
                                                        ui,
                                                        if self.show_password {
                                                            UiIcon::Eye
                                                        } else {
                                                            UiIcon::EyeOff
                                                        },
                                                        false,
                                                        self.show_password,
                                                        eye_size,
                                                    )
                                                    .on_hover_text(if self.show_password {
                                                        tr("Скрыть пароль")
                                                    } else {
                                                        tr("Показать пароль")
                                                    });
                                                    if eye.clicked()
                                                        && self
                                                            .login_transition_started_at
                                                            .is_none()
                                                    {
                                                        self.show_password = !self.show_password;
                                                    }
                                                });
                                            });
                                        ui.add_space(5.0);
                                        if let Some(password) = password_response.as_ref()
                                            && password.lost_focus()
                                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                                            && self.login_transition_started_at.is_none()
                                        {
                                            self.authenticate();
                                        }
                                        if let Some(progress) = shimmer_progress {
                                            paint_password_shimmer(
                                                ui.painter(),
                                                password_field.response.rect,
                                                progress,
                                            );
                                        }
                                        if let Some(elapsed) = login_elapsed.filter(|elapsed| {
                                            *elapsed >= PASSWORD_DOTS_DURATION
                                                && *elapsed
                                                    < PASSWORD_DOTS_DURATION
                                                        + PASSWORD_DIALOG_ANIMATION_DURATION
                                        }) {
                                            let password_rect = password_response
                                                .as_ref()
                                                .map_or(password_field.response.rect, |response| {
                                                    response.rect
                                                });
                                            paint_login_password_dots(
                                                ui.painter(),
                                                password_rect,
                                                self.login_password_dot_count,
                                                elapsed,
                                            );
                                        }
                                        let feedback_text =
                                            self.auth_error.as_deref().unwrap_or(if configured {
                                                tr("Этот пароль защищает все локальные доски.")
                                            } else {
                                                tr("Пароль понадобится при каждом входе в доску.")
                                            });
                                        let feedback_color = if self.auth_error.is_some() {
                                            ui_error()
                                        } else {
                                            ui_outline()
                                        };
                                        let (feedback_rect, _) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 36.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.scope_builder(
                                            egui::UiBuilder::new().max_rect(feedback_rect),
                                            |ui| {
                                                ui.label(
                                                    egui::RichText::new(feedback_text)
                                                        .text_style(ui_text_style("BodySmall"))
                                                        .color(feedback_color),
                                                );
                                            },
                                        );
                                        ui.add_space(if compact { 10.0 } else { 18.0 });
                                        let label = if configured {
                                            tr("Открыть доску")
                                        } else {
                                            tr("Создать пароль")
                                        };
                                        let submit = ui.add_sized(
                                            [
                                                ui.available_width(),
                                                if terminal {
                                                    36.0
                                                } else if ui_style() == UiStyle::Minimalist {
                                                    40.0
                                                } else {
                                                    48.0
                                                },
                                            ],
                                            ui_filled_button(label),
                                        );
                                        if submit.clicked()
                                            && self.login_transition_started_at.is_none()
                                        {
                                            self.authenticate();
                                        }
                                        ui.add_space(if compact { 8.0 } else { 14.0 });
                                        ui.label(
                                            egui::RichText::new(
                                                tr("Пароль хранится в виде защищённого хэша на этом компьютере."),
                                            )
                                            .text_style(ui_text_style("BodySmall"))
                                            .color(ui_on_surface_variant()),
                                        );
                                    });
                            });
                        },
                    );
                });
            });
        self.draw_toast(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::password_dot_progress;

    #[test]
    fn password_dots_fill_from_left_to_right() {
        assert!(password_dot_progress(0, 4, 0.2) > 0.0);
        assert_eq!(password_dot_progress(3, 4, 0.2), 0.0);
        assert_eq!(password_dot_progress(3, 4, 0.62), 1.0);
    }
}
