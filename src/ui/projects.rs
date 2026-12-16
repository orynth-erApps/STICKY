use crate::*;

fn terminal_dash_pattern(width: f32) -> String {
    "-".repeat((width / 6.0).floor().max(1.0) as usize)
}

fn terminal_dash_separator(ui: &mut egui::Ui) {
    let width = ui.available_width();
    ui.add_sized(
        [width, 12.0],
        egui::Label::new(
            egui::RichText::new(terminal_dash_pattern(width))
                .font(egui::FontId::new(10.0, ui_font_regular()))
                .color(ui_outline_variant()),
        )
        .truncate()
        .halign(egui::Align::Min),
    );
}

fn dashboard_quick_action(ui: &mut egui::Ui, icon: UiIcon, label: &str, enabled: bool) -> bool {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(8),
                ui_surface_container_high(),
            );
        }
        let icon_rect = egui::Rect::from_min_size(rect.min, egui::vec2(40.0, 40.0));
        paint_ui_icon(
            ui.painter(),
            icon_rect,
            icon,
            if ui.is_enabled() {
                ui_primary()
            } else {
                ui_outline()
            },
        );
        ui.painter().text(
            egui::pos2(rect.left() + 48.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::new(14.0, ui_font_medium()),
            if ui.is_enabled() {
                ui_primary()
            } else {
                ui_on_surface_variant()
            },
        );
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    })
    .inner
}

#[cfg(test)]
mod quick_action_tests {
    use super::*;

    #[test]
    fn dashboard_quick_action_clicks_across_the_label_area() {
        let ctx = egui::Context::default();
        let position = egui::pos2(160.0, 28.0);
        let mut clicked = false;

        let events = [
            vec![egui::Event::PointerMoved(position)],
            vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ];
        for events in events {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(320.0, 100.0),
                )),
                events,
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                clicked = dashboard_quick_action(ui, UiIcon::Folder, "Открыть проект", true);
            });
            output.drop_without_applying_deltas();
        }

        assert!(clicked);
    }
}

pub(crate) struct TerminalProjectColumns {
    pub(crate) compact: bool,
    pub(crate) minimal: bool,
    pub(crate) name_width: f32,
    pub(crate) notes_width: f32,
    pub(crate) updated_width: f32,
    pub(crate) actions_width: f32,
}

pub(crate) fn terminal_project_list_columns(
    width: f32,
    item_spacing: f32,
) -> TerminalProjectColumns {
    let compact = width < 700.0;
    let minimal = width < 420.0;
    let notes_width = if compact { 40.0 } else { 48.0 };
    let updated_width = if compact { 0.0 } else { 92.0 };
    let actions_width = if minimal {
        72.0
    } else if compact {
        112.0
    } else {
        220.0
    };
    let gaps = item_spacing * if compact { 2.0 } else { 3.0 };
    let name_width = (width - notes_width - updated_width - actions_width - gaps).max(32.0);
    TerminalProjectColumns {
        compact,
        minimal,
        name_width,
        notes_width,
        updated_width,
        actions_width,
    }
}

impl StickyApp {
    pub(crate) fn open_dashboard_project(&mut self, project_id: String) {
        if self.remote.is_some() || self.lan_address.is_some() {
            self.select_project(project_id);
        } else {
            self.begin_project_entry(project_id);
        }
    }

    pub(crate) fn refresh_project_summaries(&mut self) {
        if !self.project_summaries_dirty {
            return;
        }
        if self.remote.is_some() {
            let preferences = match load_project_preferences_db(&self.state.inner.database) {
                Ok(preferences) => preferences,
                Err(error) => {
                    self.set_message(format!(
                        "{}: {error}",
                        tr("Не удалось загрузить избранное и недавние доски")
                    ));
                    HashMap::new()
                }
            };
            self.project_summaries = self
                .projects
                .iter()
                .map(|project| {
                    let is_loaded = self.selected_project.as_deref() == Some(&project.id);
                    let preview = if is_loaded {
                        self.stickers
                            .iter()
                            .map(|sticker| ProjectPreviewSticker {
                                title: sticker.title.clone(),
                                color: sticker.color.clone(),
                                shape: sticker.shape.clone(),
                                x: sticker.x as f32,
                                y: sticker.y as f32,
                                width: sticker.width as f32,
                                height: sticker.height as f32,
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let (is_favorite, last_opened_at) =
                        preferences.get(&project.id).copied().unwrap_or((false, 0));
                    ProjectSummary {
                        is_favorite,
                        last_opened_at,
                        project: project.clone(),
                        sticker_count: is_loaded.then_some(preview.len()),
                        preview,
                    }
                })
                .collect();
        } else {
            match load_project_summaries_db(&self.state.inner.database) {
                Ok(summaries) => self.project_summaries = summaries,
                Err(error) => {
                    self.set_message(format!(
                        "{}: {error}",
                        tr("Не удалось обновить обзор проектов")
                    ));
                    self.project_summaries.clear();
                }
            }
        }
        self.project_summaries.sort_by(|left, right| {
            right
                .is_favorite
                .cmp(&left.is_favorite)
                .then(right.last_opened_at.cmp(&left.last_opened_at))
                .then(right.project.created_at.cmp(&left.project.created_at))
        });
        self.project_summaries_dirty = false;
    }

    pub(crate) fn toggle_project_favorite(&mut self, project_id: &str) {
        let Some(summary) = self
            .project_summaries
            .iter()
            .find(|summary| summary.project.id == project_id)
        else {
            return;
        };
        let favorite = !summary.is_favorite;
        match set_project_favorite_db(&self.state.inner.database, project_id, favorite) {
            Ok(()) => {
                if let Some(summary) = self
                    .project_summaries
                    .iter_mut()
                    .find(|summary| summary.project.id == project_id)
                {
                    summary.is_favorite = favorite;
                }
                self.project_summaries_dirty = true;
            }
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось изменить избранное")))
            }
        }
    }

    pub(crate) fn rename_project(&mut self) {
        let Some(project_id) = self.editing_project.clone() else {
            return;
        };
        let name = self.project_name.trim();
        if name.is_empty() || name.len() > 80 {
            self.set_message(tr("Название проекта должно быть от 1 до 80 символов."));
            return;
        }
        let result = if let Some(remote) = self.remote.clone() {
            let project_id = project_id.clone();
            let name = name.to_owned();
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .put(format!("{}/api/projects/{project_id}", remote.base_url))
                    .bearer_auth(remote.token)
                    .json(&ProjectInput {
                        name,
                        description: None,
                    })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Project>()
                    .await
                    .map_err(|error| error.to_string())
            })
        } else {
            rename_project_db(&self.state.inner.database, &project_id, name)
        };
        match result {
            Ok(project) => {
                if let Some(existing) = self
                    .projects
                    .iter_mut()
                    .find(|existing| existing.id == project.id)
                {
                    *existing = project.clone();
                }
                if self.remote.is_none() {
                    self.local_projects = self.projects.clone();
                    broadcast(&self.state, "projects");
                }
                self.project_name.clear();
                self.editing_project = None;
                self.show_project_creator = false;
                self.record_history(&format!("{} «{}»", tr("Переименован проект"), project.name));
            }
            Err(error) => self.set_message(format!(
                "{}: {error}",
                tr("Не удалось переименовать проект")
            )),
        }
    }

    pub(crate) fn update_project_description(
        &mut self,
        project_id: &str,
        description: &str,
    ) -> bool {
        let Some(existing_project) = self
            .projects
            .iter()
            .find(|project| project.id == project_id)
            .cloned()
        else {
            self.set_message(tr("Проект не найден."));
            return false;
        };
        let description = description.trim();
        if description.chars().count() > 2000 {
            self.set_message(tr("Описание проекта не должно превышать 2000 символов."));
            return false;
        }

        let result = if let Some(remote) = self.remote.clone() {
            let project_id = project_id.to_owned();
            let name = existing_project.name;
            let description = description.to_owned();
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .put(format!("{}/api/projects/{project_id}", remote.base_url))
                    .bearer_auth(remote.token)
                    .json(&ProjectInput {
                        name,
                        description: Some(description),
                    })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Project>()
                    .await
                    .map_err(|error| error.to_string())
            })
        } else {
            update_project_description_db(&self.state.inner.database, project_id, description)
        };

        match result {
            Ok(project) => {
                if let Some(existing) = self
                    .projects
                    .iter_mut()
                    .find(|existing| existing.id == project.id)
                {
                    *existing = project.clone();
                }
                if let Some(summary) = self
                    .project_summaries
                    .iter_mut()
                    .find(|summary| summary.project.id == project.id)
                {
                    summary.project = project.clone();
                }
                if self.remote.is_none() {
                    self.local_projects = self.projects.clone();
                    broadcast(&self.state, "projects");
                }
                self.project_summaries_dirty = true;
                true
            }
            Err(error) => {
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось сохранить описание проекта")
                ));
                false
            }
        }
    }

    pub(crate) fn delete_project(&mut self) {
        let Some(project) = self.pending_project_delete.clone() else {
            return;
        };
        if self.lan_address.is_some() {
            let shared_project_id_result = self
                .state
                .inner
                .shared_room
                .read()
                .map(|room| room.as_ref().map(|room| room.project_id.clone()))
                .map_err(|error| error.to_string());
            let shared_project_id = match shared_project_id_result {
                Ok(project_id) => project_id,
                Err(error) => {
                    self.set_message(format!("{}: {error}", tr("Не удалось прочитать комнату")));
                    return;
                }
            };
            if shared_project_id.as_deref() == Some(project.id.as_str()) {
                self.set_message(tr("Остановите общий доступ перед удалением доски."));
                return;
            }
        }
        let result = if let Some(remote) = self.remote.clone() {
            let project_id = project.id.clone();
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .delete(format!("{}/api/projects/{project_id}", remote.base_url))
                    .bearer_auth(remote.token)
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
        } else {
            delete_project_db(&self.state.inner.database, &project.id)
        };
        match result {
            Ok(()) => {
                let was_selected = self.selected_project.as_deref() == Some(&project.id);
                let was_on_board = self.workspace_view == WorkspaceView::Board;
                self.projects.retain(|existing| existing.id != project.id);
                if self.remote.is_none() {
                    self.local_projects = self.projects.clone();
                    broadcast(&self.state, "projects");
                }
                if was_selected {
                    self.undo_stack.clear();
                    self.redo_stack.clear();
                    self.selected_stickers.clear();
                    self.selected_project = self.projects.first().map(|next| next.id.clone());
                    if let Some(project_id) = &self.selected_project
                        && let Err(error) =
                            update_project_opened_db(&self.state.inner.database, project_id, now())
                    {
                        self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось сохранить недавний проект")
                        ));
                    }
                    if self.remote.is_none() {
                        self.local_project_id = self.selected_project.clone();
                        self.stickers.clear();
                        self.strokes.clear();
                        self.connections.clear();
                        self.workspace_view = WorkspaceView::Projects;
                        if was_on_board && let Some(project_id) = self.selected_project.clone() {
                            self.begin_project_entry(project_id);
                        }
                    } else {
                        if let Err(error) = self.load_selected_project() {
                            self.set_message(format!(
                                "{}: {error}",
                                tr("Не удалось открыть другой проект")
                            ));
                        } else {
                            self.workspace_view = WorkspaceView::Board;
                        }
                    }
                }
                self.pending_project_delete = None;
                self.project_summaries_dirty = true;
                self.record_history(&format!("{} «{}»", tr("Удалён проект"), project.name));
            }
            Err(error) => self.set_message(format!("{}: {error}", tr("Не удалось удалить проект"))),
        }
    }

    pub(crate) fn create_project(&mut self) {
        let name = self.project_name.trim();
        if name.is_empty() || name.len() > 80 {
            self.set_message(tr("Название проекта должно быть от 1 до 80 символов."));
            return;
        }
        let project = Project {
            id: Uuid::new_v4().to_string(),
            name: name.to_owned(),
            description: String::new(),
            created_at: now(),
        };
        let result = if let Some(remote) = self.remote.clone() {
            let remote_project = project.clone();
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .post(format!("{}/api/projects", remote.base_url))
                    .bearer_auth(remote.token)
                    .json(&ProjectInput {
                        name: remote_project.name,
                        description: Some(remote_project.description),
                    })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Project>()
                    .await
                    .map_err(|error| error.to_string())
            })
        } else {
            create_project_db(&self.state.inner.database, &project).map(|_| project.clone())
        };
        match result {
            Ok(project) => {
                let share_setup_pending = self.room_project_creation_pending;
                self.project_name.clear();
                self.projects.push(project.clone());
                self.project_summaries_dirty = true;
                if self.remote.is_none() {
                    self.local_projects = self.projects.clone();
                    broadcast(&self.state, "projects");
                }
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.selected_stickers.clear();
                self.selected_project = Some(project.id.clone());
                if let Err(error) =
                    update_project_opened_db(&self.state.inner.database, &project.id, now())
                {
                    self.set_message(format!(
                        "{}: {error}",
                        tr("Не удалось сохранить недавний проект")
                    ));
                }
                if self.remote.is_none() {
                    self.local_project_id = Some(project.id.clone());
                }
                self.show_project_creator = false;
                self.workspace_view = WorkspaceView::Projects;
                self.stickers.clear();
                self.strokes.clear();
                self.connections.clear();
                self.drawing_sticker = None;
                self.current_sticker_stroke.clear();
                self.drawing_mode = false;
                self.view_offset = egui::Vec2::ZERO;
                self.pan_velocity = egui::Vec2::ZERO;
                self.zoom_anchor = None;
                self.eraser_mode = false;
                self.record_history(&format!("{} «{}»", tr("Создан проект"), project.name));
                if self.remote.is_some() {
                    self.workspace_view = WorkspaceView::Board;
                    self.start_remote_websocket();
                } else if share_setup_pending {
                    self.room_project_creation_pending = false;
                    self.open_project_now(project.id.clone());
                    match self.prepare_shared_room_for_project(&project.id) {
                        Ok(()) => self.share_on_lan(),
                        Err(error) => self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось настроить общий доступ")
                        )),
                    }
                } else {
                    self.begin_project_entry(project.id.clone());
                }
            }
            Err(error) => self.set_message(format!("{}: {error}", tr("Не удалось создать проект"))),
        }
    }

    pub(crate) fn draw_dashboard_quick_access(&mut self, root_ui: &mut egui::Ui) {
        if ui_style() == UiStyle::Terminal {
            self.draw_terminal_quick_access(root_ui);
            return;
        }
        let mut create_board = false;
        let mut open_project = None;
        let mut toggle_join = false;
        egui::Panel::right("dashboard-quick-access")
            .default_size(272.0)
            .min_size(248.0)
            .max_size(320.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(ui_app_background())
                    .inner_margin(egui::Margin::symmetric(12, 20)),
            )
            .show(root_ui, |ui| {
                egui::Frame::new()
                    .fill(ui_surface_container())
                    .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        ui.set_min_width(210.0);
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui
                                .allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                            paint_ui_icon(ui.painter(), icon_rect, UiIcon::Plus, ui_primary());
                            ui.label(
                                egui::RichText::new(tr("Быстрый доступ"))
                                    .text_style(ui_text_style("TitleMedium"))
                                    .color(ui_on_surface()),
                            );
                        });
                        ui.add_space(18.0);
                        if dashboard_quick_action(
                            ui,
                            UiIcon::Plus,
                            tr("Создать доску"),
                            self.remote.is_none(),
                        ) {
                            create_board = true;
                        }
                        if dashboard_quick_action(ui, UiIcon::Folder, tr("Открыть проект"), true)
                        {
                            open_project = self
                                .project_summaries
                                .iter()
                                .max_by_key(|summary| summary.last_opened_at)
                                .map(|summary| summary.project.id.clone())
                                .or_else(|| {
                                    self.projects.first().map(|project| project.id.clone())
                                });
                            if open_project.is_none() {
                                create_board = true;
                            }
                        }
                        if dashboard_quick_action(
                            ui,
                            UiIcon::Users,
                            tr("Подключиться к комнате"),
                            self.remote.is_none(),
                        ) {
                            toggle_join = true;
                        }
                        if self.dashboard_join_open {
                            ui.add_space(8.0);
                            ui.separator();
                            ui.label(
                                egui::RichText::new(tr("Найденные комнаты"))
                                    .text_style(ui_text_style("LabelLarge"))
                                    .color(ui_on_surface()),
                            );
                            if self.peers.is_empty() {
                                ui.label(
                                    egui::RichText::new(tr("Ищем устройства в локальной сети…"))
                                        .color(ui_on_surface_variant()),
                                );
                            }
                            for peer in self.peers.clone() {
                                if ui
                                    .add(ui_text_button(
                                        peer.name.trim_end_matches("._sticky._tcp.local."),
                                    ))
                                    .clicked()
                                {
                                    self.joining_peer = Some(peer);
                                    self.dashboard_join_open = false;
                                }
                            }
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(tr("Или укажи адрес комнаты"))
                                    .color(ui_on_surface_variant()),
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut self.manual_peer_address)
                                    .hint_text(tr("IP или http://IP:43651"))
                                    .desired_width(f32::INFINITY),
                            );
                            if ui
                                .add_enabled(
                                    !self.manual_peer_address.trim().is_empty()
                                        && self.loading.is_none(),
                                    ui_tonal_button(tr("Подключиться")),
                                )
                                .clicked()
                                && self.prepare_manual_peer()
                            {
                                self.dashboard_join_open = false;
                            }
                        }
                        ui.add_space(18.0);
                        ui.separator();
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(tr("О Sticky"))
                                .text_style(ui_text_style("TitleSmall"))
                                .color(ui_on_surface()),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(tr("Пространство для идей, заметок и планов."))
                                .color(ui_on_surface_variant()),
                        );
                    });
                ui.add_space(14.0);
                let remote_workspace = self.remote.is_some();
                egui::Frame::new()
                    .fill(ui_surface_container())
                    .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui
                                .allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                            paint_ui_icon(
                                ui.painter(),
                                icon_rect,
                                if remote_workspace {
                                    UiIcon::Users
                                } else {
                                    UiIcon::Lock
                                },
                                ui_primary(),
                            );
                            ui.label(
                                egui::RichText::new(if remote_workspace {
                                    tr("Общее пространство")
                                } else {
                                    tr("Локальное хранение")
                                })
                                .text_style(ui_text_style("LabelLarge"))
                                .color(ui_primary()),
                            );
                            let (check_rect, _) = ui
                                .allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                check_rect.center(),
                                9.0,
                                ui_primary_container(),
                            );
                            paint_ui_icon(
                                ui.painter(),
                                check_rect.shrink(4.0),
                                UiIcon::Check,
                                ui_on_primary_container(),
                            );
                        });
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(if remote_workspace {
                                tr("Содержимое доски синхронизируется с компьютером хоста.")
                            } else {
                                tr("Ваши данные хранятся на этом устройстве.")
                            })
                            .color(ui_on_surface_variant()),
                        );
                    });
            });
        if create_board {
            self.project_name.clear();
            self.editing_project = None;
            self.show_project_creator = true;
        }
        if let Some(project_id) = open_project {
            self.open_dashboard_project(project_id);
        }
        if toggle_join {
            self.dashboard_join_open = !self.dashboard_join_open;
            if self.dashboard_join_open {
                self.discover();
            }
        }
    }

    fn draw_terminal_quick_access(&mut self, root_ui: &mut egui::Ui) {
        let mut create_board = false;
        let mut open_project = None;
        let mut toggle_join = false;
        egui::Panel::right("dashboard-quick-access")
            .default_size(232.0)
            .min_size(196.0)
            .max_size(260.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(ui_surface())
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(12, 14)),
            )
            .show(root_ui, |ui| {
                ui.label(
                    egui::RichText::new(tr("ДЕЙСТВИЯ"))
                        .text_style(ui_text_style("LabelSmall"))
                        .color(ui_on_surface_variant()),
                );
                ui.add_space(6.0);
                if ui
                    .add_enabled(
                        self.remote.is_none(),
                        ui_text_button("[NEW] BOARD")
                            .min_size(egui::vec2(ui.available_width(), 32.0)),
                    )
                    .on_hover_text(tr("Создать доску"))
                    .clicked()
                {
                    create_board = true;
                }
                if ui
                    .add_sized([ui.available_width(), 32.0], ui_text_button("[OPEN] LAST"))
                    .on_hover_text(tr("Открыть проект"))
                    .clicked()
                {
                    open_project = self
                        .project_summaries
                        .iter()
                        .max_by_key(|summary| summary.last_opened_at)
                        .map(|summary| summary.project.id.clone())
                        .or_else(|| self.projects.first().map(|project| project.id.clone()));
                    if open_project.is_none() {
                        create_board = true;
                    }
                }
                if ui
                    .add_enabled(
                        self.remote.is_none(),
                        ui_text_button("[JOIN] ROOM")
                            .min_size(egui::vec2(ui.available_width(), 32.0)),
                    )
                    .on_hover_text(tr("Подключиться к комнате"))
                    .clicked()
                {
                    toggle_join = true;
                }
                if self.dashboard_join_open {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(tr("Найденные комнаты"));
                    if self.peers.is_empty() {
                        ui.label(
                            egui::RichText::new(tr("Ищем устройства в локальной сети…"))
                                .color(ui_on_surface_variant()),
                        );
                    }
                    for peer in self.peers.clone() {
                        let peer_name = peer.name.trim_end_matches("._sticky._tcp.local.");
                        if ui
                            .add(
                                egui::Label::new(
                                    egui::RichText::new(format!("> {peer_name}"))
                                        .color(ui_on_surface()),
                                )
                                .truncate()
                                .sense(egui::Sense::click()),
                            )
                            .clicked()
                        {
                            self.joining_peer = Some(peer);
                            self.dashboard_join_open = false;
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(tr("Или укажи адрес комнаты"))
                            .color(ui_on_surface_variant()),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.manual_peer_address)
                            .hint_text(tr("IP или http://IP:43651"))
                            .desired_width(f32::INFINITY),
                    );
                    if ui
                        .add_enabled(
                            !self.manual_peer_address.trim().is_empty() && self.loading.is_none(),
                            ui_filled_button(tr("Подключиться")),
                        )
                        .clicked()
                        && self.prepare_manual_peer()
                    {
                        self.dashboard_join_open = false;
                    }
                }
                if self.loading.is_some() {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Загрузка…"));
                    });
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(if self.remote.is_some() {
                        "[shared]  LAN"
                    } else {
                        "[local]   ENCRYPTED"
                    });
                    ui.label(
                        egui::RichText::new(if self.remote.is_some() {
                            tr("Общее пространство")
                        } else {
                            tr("Локальное хранение")
                        })
                        .color(ui_on_surface_variant()),
                    );
                });
            });
        if create_board {
            self.project_name.clear();
            self.editing_project = None;
            self.show_project_creator = true;
        }
        if let Some(project_id) = open_project {
            self.open_dashboard_project(project_id);
        }
        if toggle_join {
            self.dashboard_join_open = !self.dashboard_join_open;
            if self.dashboard_join_open {
                self.discover();
            }
        }
    }

    pub(crate) fn draw_project_overview(&mut self, ui: &mut egui::Ui) {
        self.refresh_project_summaries();
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let query = self.search_query.trim().to_lowercase();
        let mut visible_summaries: Vec<_> = self
            .project_summaries
            .iter()
            .filter(|summary| {
                let in_view = match self.workspace_view {
                    WorkspaceView::Favorites => summary.is_favorite,
                    WorkspaceView::RecentProjects => summary.last_opened_at > 0,
                    _ => true,
                };
                let matches_query = !(terminal || minimalist || style == UiStyle::LumaGlass)
                    || query.is_empty()
                    || summary.project.name.to_lowercase().contains(&query)
                    || summary
                        .preview
                        .iter()
                        .any(|sticker| sticker.title.to_lowercase().contains(&query));
                in_view && matches_query
            })
            .cloned()
            .collect();
        if self.workspace_view == WorkspaceView::RecentProjects {
            visible_summaries.sort_by(|left, right| right.last_opened_at.cmp(&left.last_opened_at));
        }
        let title = match self.workspace_view {
            WorkspaceView::Favorites => tr("Избранное"),
            WorkspaceView::RecentProjects => tr("Недавние доски"),
            _ => tr("Все доски"),
        };
        let description = match self.workspace_view {
            WorkspaceView::Favorites => tr("Доски, к которым ты хочешь быстро возвращаться."),
            WorkspaceView::RecentProjects => tr("Недавно открытые пространства и текущие идеи."),
            _ => tr("Собирай мысли на отдельных досках и возвращайся к ним в любой момент."),
        };
        if terminal {
            self.draw_terminal_project_overview(ui, &visible_summaries, title, description);
            return;
        }
        if minimalist || style == UiStyle::LumaGlass {
            self.draw_minimalist_project_overview(ui, &visible_summaries, title, description);
            return;
        }
        let mut open_project = None;
        let mut rename_project = None;
        let mut delete_project = None;
        let mut favorite_project = None;
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .text_style(ui_text_style("HeadlineMedium"))
                            .color(ui_on_surface()),
                    );
                    ui.label(
                        egui::RichText::new(
                            description,
                        )
                        .text_style(ui_text_style("BodyLarge"))
                        .color(ui_on_surface_variant()),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.remote.is_none()
                        && ui
                            .add(
                                ui_filled_button(tr("Новый проект"))
                                    .min_size(egui::vec2(0.0, 52.0)),
                            )
                            .clicked()
                    {
                        self.project_name.clear();
                        self.editing_project = None;
                        self.show_project_creator = true;
                    }
                });
            });
            ui.add_space(24.0);
            if visible_summaries.is_empty() {
                ui.add_space(((ui.available_height() - 460.0) * 0.5).max(0.0));
                egui::Frame::new()
                    .fill(ui_app_background())
                    .inner_margin(egui::Margin::same(20))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            let (illustration_rect, _) = ui.allocate_exact_size(
                                egui::vec2(220.0, 170.0),
                                egui::Sense::hover(),
                            );
                            let card_rect = egui::Rect::from_center_size(
                                illustration_rect.center() + egui::vec2(-4.0, 4.0),
                                egui::vec2(158.0, 112.0),
                            );
                            ui.painter().rect_filled(
                                card_rect.translate(egui::vec2(0.0, 8.0)),
                                egui::CornerRadius::same(22),
                                egui::Color32::from_black_alpha(if dark_theme_enabled() {
                                    42
                                } else {
                                    24
                                }),
                            );
                            ui.painter().rect_filled(
                                card_rect,
                                egui::CornerRadius::same(22),
                                ui_surface_container_high(),
                            );
                            ui.painter().rect_stroke(
                                card_rect,
                                egui::CornerRadius::same(22),
                                egui::Stroke::new(1.0, ui_outline_variant()),
                                egui::StrokeKind::Inside,
                            );
                            let note_rect = card_rect.shrink2(egui::vec2(18.0, 16.0));
                            ui.painter().rect_filled(
                                note_rect,
                                egui::CornerRadius::same(18),
                                ui_primary_container(),
                            );
                            for line in 0..3 {
                                let y = note_rect.top() + 29.0 + line as f32 * 15.0;
                                ui.painter().line_segment(
                                    [
                                        egui::pos2(note_rect.left() + 18.0, y),
                                        egui::pos2(
                                            note_rect.left() + 94.0 - line as f32 * 13.0,
                                            y,
                                        ),
                                    ],
                                    egui::Stroke::new(5.0, ui_on_primary_container()),
                                );
                            }
                            let plus_center = card_rect.right_bottom() + egui::vec2(-8.0, -2.0);
                            ui.painter().circle_filled(
                                plus_center,
                                22.0,
                                ui_primary(),
                            );
                            paint_ui_icon(
                                ui.painter(),
                                egui::Rect::from_center_size(plus_center, egui::vec2(18.0, 18.0)),
                                UiIcon::Plus,
                                ui_on_primary(),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(match self.workspace_view {
                                    WorkspaceView::Favorites => tr("Добавь проект в избранное"),
                                    WorkspaceView::RecentProjects => tr("Пока нет недавних досок"),
                                    _ => tr("Пока что здесь пусто"),
                                })
                                    .text_style(ui_text_style("HeadlineMedium"))
                                    .color(ui_on_surface()),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(match self.workspace_view {
                                    WorkspaceView::Favorites => {
                                        tr("Отметь звёздочкой доску, чтобы она появилась здесь.")
                                    }
                                    WorkspaceView::RecentProjects => {
                                        tr("Открытые проекты появятся здесь автоматически.")
                                    }
                                    _ => tr(
                                        "Создайте свою первую доску, чтобы начать собирать и организовывать идеи.",
                                    ),
                                })
                                    .color(ui_on_surface_variant()),
                            );
                            ui.add_space(16.0);
                            if self.remote.is_none()
                                && ui.add(ui_filled_button(tr("Создать проект"))).clicked()
                            {
                                self.project_name.clear();
                                self.editing_project = None;
                                self.show_project_creator = true;
                            }
                        });
                    });
            } else {
                let columns = if ui.available_width() >= 1050.0 {
                    3
                } else if ui.available_width() >= 650.0 {
                    2
                } else {
                    1
                };
                let gap = 16.0;
                let card_width = ((ui.available_width() - gap * (columns - 1) as f32)
                    / columns as f32)
                    .max(220.0);
                egui::ScrollArea::vertical()
                    .id_salt("project-overview-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for row in visible_summaries.chunks(columns) {
                            ui.horizontal_top(|ui| {
                                for summary in row {
                                    let size = egui::vec2(card_width, 330.0);
                                    let (card_rect, card_response) =
                                        ui.allocate_exact_size(size, egui::Sense::hover());
                                    let hover = ui.ctx().animate_bool_with_time(
                                        card_response.id.with("project-card-hover"),
                                        card_response.hovered(),
                                        0.18,
                                    );
                                    let surface = ui_blend(
                                        ui_surface_container(),
                                        ui_surface_container_high(),
                                        hover,
                                    );
                                    let card_radius = 24;
                                    let shadow_offset = 2.0 + (1.0 - hover) * 2.0;
                                    ui.painter().rect_filled(
                                        card_rect.translate(egui::vec2(0.0, shadow_offset)),
                                        egui::CornerRadius::same(card_radius),
                                        egui::Color32::from_black_alpha(if dark_theme_enabled() {
                                            48
                                        } else {
                                            24
                                        }),
                                    );
                                    ui.scope_builder(
                                        egui::UiBuilder::new().max_rect(card_rect),
                                        |ui| {
                                            egui::Frame::new()
                                                .fill(surface)
                                                .stroke(egui::Stroke::new(
                                                    1.0,
                                                    ui_blend(
                                                        ui_outline_variant(),
                                                        ui_primary(),
                                                        hover * 0.45,
                                                    ),
                                                ))
                                                .corner_radius(egui::CornerRadius::same(card_radius))
                                                .inner_margin(egui::Margin::same(16))
                                                .show(ui, |ui| {
                                                    ui.set_width(card_width - 32.0);
                                                    ui.vertical(|ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.add_sized(
                                                                [ui.available_width() - 82.0, 40.0],
                                                                egui::Label::new(
                                                                    egui::RichText::new(
                                                                        &summary.project.name,
                                                                    )
                                                                    .text_style(ui_text_style(
                                                                        "TitleLarge",
                                                                    ))
                                                                    .color(ui_on_surface()),
                                                                )
                                                                .truncate(),
                                                            );
                                                            if icon_button(
                                                                ui,
                                                                UiIcon::Star,
                                                                false,
                                                                summary.is_favorite,
                                                                egui::vec2(34.0, 34.0),
                                                            )
                                                            .on_hover_text(if summary.is_favorite {
                                                                tr("Убрать из избранного")
                                                            } else {
                                                                tr("Добавить в избранное")
                                                            })
                                                            .clicked()
                                                            {
                                                                favorite_project =
                                                                    Some(summary.project.id.clone());
                                                            }
                                                            ui.menu_button("⋯", |ui| {
                                                                if ui
                                                                    .add(ui_text_button(if summary.is_favorite {
                                                                        tr("Убрать из избранного")
                                                                    } else {
                                                                        tr("В избранное")
                                                                    }))
                                                                    .clicked()
                                                                {
                                                                    favorite_project =
                                                                        Some(summary.project.id.clone());
                                                                    ui.close();
                                                                }
                                                                if ui
                                                                    .add(ui_text_button(
                                                                        tr("Переименовать"),
                                                                    ))
                                                                    .clicked()
                                                                {
                                                                    rename_project = Some(
                                                                        summary.project.clone(),
                                                                    );
                                                                    ui.close();
                                                                }
                                                                if ui
                                                                    .add(ui_text_button(
                                                                        tr("Удалить проект"),
                                                                    ))
                                                                    .clicked()
                                                                {
                                                                    delete_project = Some(
                                                                        summary.project.clone(),
                                                                    );
                                                                    ui.close();
                                                                }
                                                            });
                                                        });
                                                        ui.add_space(8.0);
                                                        let (preview_rect, _) = ui
                                                            .allocate_exact_size(
                                                                egui::vec2(
                                                                    ui.available_width(),
                                                                    148.0,
                                                                ),
                                                                egui::Sense::hover(),
                                                            );
                                                        paint_project_preview(
                                                            ui,
                                                            preview_rect,
                                                            summary,
                                                        );
                                                        ui.add_space(10.0);
                                                        let note_label = summary
                                                        .sticker_count
                                                        .map(|count| {
                                                            format!(
                                                                "{} {}",
                                                                count,
                                                                if count == 1 {
                                                                    tr("заметка")
                                                                } else {
                                                                    tr("заметок")
                                                                }
                                                            )
                                                        })
                                                        .unwrap_or_else(|| {
                                                            tr("Открой доску, чтобы увидеть содержимое")
                                                                .to_owned()
                                                        });
                                                        ui.horizontal(|ui| {
                                                            ui.label(
                                                                egui::RichText::new(note_label)
                                                                    .text_style(ui_text_style(
                                                                        "BodyMedium",
                                                                    ))
                                                                    .color(ui_on_surface_variant()),
                                                            );
                                                            ui.with_layout(
                                                                egui::Layout::right_to_left(
                                                                    egui::Align::Center,
                                                                ),
                                                                |ui| {
                                                                    ui.label(
                                                                        egui::RichText::new(
                                                                            project_age_label(
                                                                                if summary.last_opened_at > 0 {
                                                                                    summary.last_opened_at
                                                                                } else {
                                                                                    summary.project.created_at
                                                                                },
                                                                            ),
                                                                        )
                                                                        .text_style(ui_text_style(
                                                                            "BodySmall",
                                                                        ))
                                                                        .color(ui_outline()),
                                                                    );
                                                                },
                                                            );
                                                        });
                                                        ui.add_space(8.0);
                                                        if ui
                                                            .add_sized(
                                                                [ui.available_width(), 44.0],
                                                                ui_tonal_button(tr("Открыть доску")),
                                                            )
                                                            .clicked()
                                                        {
                                                            open_project =
                                                                Some(summary.project.id.clone());
                                                        }
                                                    });
                                                });
                                        },
                                    );
                                    card_response.context_menu(|ui| {
                                        if ui.button(tr("Открыть доску")).clicked() {
                                            open_project = Some(summary.project.id.clone());
                                            ui.close();
                                        }
                                        if ui
                                            .button(if summary.is_favorite {
                                                tr("Убрать из избранного")
                                            } else {
                                                tr("Добавить в избранное")
                                            })
                                            .clicked()
                                        {
                                            favorite_project =
                                                Some(summary.project.id.clone());
                                            ui.close();
                                        }
                                        if ui.button(tr("Переименовать")).clicked() {
                                            rename_project = Some(summary.project.clone());
                                            ui.close();
                                        }
                                        if ui.button(tr("Удалить проект")).clicked() {
                                            delete_project = Some(summary.project.clone());
                                            ui.close();
                                        }
                                    });
                                }
                                if row.len() < columns {
                                    ui.allocate_space(egui::vec2(
                                        (columns - row.len()) as f32 * (card_width + gap),
                                        1.0,
                                    ));
                                }
                            });
                            ui.add_space(gap);
                        }
                    });
            }
            ui.add_space(12.0);
        });
        if let Some(project_id) = open_project {
            self.select_project(project_id);
        }
        if let Some(project_id) = favorite_project {
            self.toggle_project_favorite(&project_id);
        }
        if let Some(project) = rename_project {
            self.project_name = project.name.clone();
            self.editing_project = Some(project.id);
            self.show_project_creator = true;
        }
        if let Some(project) = delete_project {
            self.pending_project_delete = Some(project);
        }
    }

    fn draw_terminal_project_overview(
        &mut self,
        ui: &mut egui::Ui,
        visible_summaries: &[ProjectSummary],
        title: &str,
        description: &str,
    ) {
        let mut open_project = None;
        let mut rename_project = None;
        let mut delete_project = None;
        let mut favorite_project = None;
        ui.vertical(|ui| {
            let narrow_header = ui.available_width() < 560.0;
            if narrow_header {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .text_style(ui_text_style("DisplaySmall"))
                            .color(ui_on_surface()),
                    );
                    if self.remote.is_none()
                        && ui
                            .add_sized(
                                [ui.available_width(), 32.0],
                                ui_filled_button(format!("[+] {}", tr("Новый проект"))),
                            )
                            .clicked()
                    {
                        self.project_name.clear();
                        self.editing_project = None;
                        self.show_project_creator = true;
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .text_style(ui_text_style("DisplaySmall"))
                            .color(ui_on_surface()),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.remote.is_none()
                            && ui
                                .add(ui_filled_button(format!("[+] {}", tr("Новый проект"))))
                                .clicked()
                        {
                            self.project_name.clear();
                            self.editing_project = None;
                            self.show_project_creator = true;
                        }
                    });
                });
            }
            ui.label(
                egui::RichText::new(description)
                    .text_style(ui_text_style("BodyMedium"))
                    .color(ui_on_surface_variant()),
            );
            ui.add_space(14.0);
            terminal_dash_separator(ui);
            if visible_summaries.is_empty() {
                ui.add_space(22.0);
                let empty_title = if !self.search_query.trim().is_empty() {
                    tr("Совпадений не найдено")
                } else {
                    match self.workspace_view {
                        WorkspaceView::Favorites => tr("Избранных проектов пока нет"),
                        WorkspaceView::RecentProjects => tr("Недавних проектов пока нет"),
                        _ => tr("Пока что здесь пусто"),
                    }
                };
                ui.label(
                    egui::RichText::new(format!("> {empty_title}"))
                        .text_style(ui_text_style("TitleMedium"))
                        .color(ui_on_surface()),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(if self.search_query.trim().is_empty() {
                        tr("Создайте проект или откройте доску, чтобы начать.")
                    } else {
                        tr("Измените поисковый запрос и попробуйте ещё раз.")
                    })
                    .text_style(ui_text_style("BodyMedium"))
                    .color(ui_on_surface_variant()),
                );
                if self.project_summaries.is_empty()
                    && self.remote.is_none()
                    && ui
                        .add(ui_filled_button(format!("[+] {}", tr("Создать проект"))))
                        .clicked()
                {
                    self.project_name.clear();
                    self.editing_project = None;
                    self.show_project_creator = true;
                }
            } else {
                ui.horizontal(|ui| {
                    let columns = terminal_project_list_columns(
                        ui.available_width(),
                        ui.spacing().item_spacing.x,
                    );
                    ui.add_sized(
                        [columns.name_width, 20.0],
                        egui::Label::new(
                            egui::RichText::new(tr("ПРОЕКТ"))
                                .text_style(ui_text_style("LabelSmall"))
                                .color(ui_on_surface_variant()),
                        )
                        .halign(egui::Align::Min)
                        .truncate(),
                    );
                    ui.add_sized(
                        [columns.notes_width, 20.0],
                        egui::Label::new(
                            egui::RichText::new(if columns.compact {
                                "#"
                            } else {
                                tr("ЗАМЕТКИ")
                            })
                            .text_style(ui_text_style("LabelSmall"))
                            .color(ui_on_surface_variant()),
                        )
                        .halign(egui::Align::Center)
                        .truncate(),
                    );
                    if columns.updated_width > 0.0 {
                        ui.add_sized(
                            [columns.updated_width, 20.0],
                            egui::Label::new(
                                egui::RichText::new(tr("ОБНОВЛЁН"))
                                    .text_style(ui_text_style("LabelSmall"))
                                    .color(ui_on_surface_variant()),
                            )
                            .halign(egui::Align::Min)
                            .truncate(),
                        );
                    }
                });
                terminal_dash_separator(ui);
                egui::ScrollArea::vertical()
                    .id_salt("terminal-project-list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for summary in visible_summaries {
                            let (row_rect, row_response) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 48.0),
                                egui::Sense::hover(),
                            );
                            if row_response.hovered() {
                                ui.painter().rect_filled(
                                    row_rect,
                                    egui::CornerRadius::same(2),
                                    ui_secondary_container(),
                                );
                            }
                            ui.painter().text(
                                egui::pos2(row_rect.left(), row_rect.bottom() - 5.0),
                                egui::Align2::LEFT_CENTER,
                                terminal_dash_pattern(row_rect.width()),
                                egui::FontId::new(10.0, ui_font_regular()),
                                ui_outline_variant(),
                            );
                            ui.scope_builder(egui::UiBuilder::new().max_rect(row_rect), |ui| {
                                ui.set_width(row_rect.width());
                                let columns = terminal_project_list_columns(
                                    row_rect.width(),
                                    ui.spacing().item_spacing.x,
                                );
                                ui.horizontal(|ui| {
                                    ui.add_sized(
                                        [columns.name_width, 34.0],
                                        egui::Label::new(
                                            egui::RichText::new(&summary.project.name)
                                                .text_style(ui_text_style("TitleSmall"))
                                                .color(ui_on_surface()),
                                        )
                                        .halign(egui::Align::Min)
                                        .truncate(),
                                    );
                                    let note_count = summary
                                        .sticker_count
                                        .map(|count| count.to_string())
                                        .unwrap_or_else(|| "—".to_owned());
                                    ui.add_sized(
                                        [columns.notes_width, 30.0],
                                        egui::Label::new(
                                            egui::RichText::new(note_count)
                                                .text_style(ui_text_style("BodySmall"))
                                                .color(ui_on_surface_variant()),
                                        )
                                        .halign(egui::Align::Center),
                                    );
                                    if columns.updated_width > 0.0 {
                                        ui.add_sized(
                                            [columns.updated_width, 30.0],
                                            egui::Label::new(
                                                egui::RichText::new(project_age_label(
                                                    if summary.last_opened_at > 0 {
                                                        summary.last_opened_at
                                                    } else {
                                                        summary.project.created_at
                                                    },
                                                ))
                                                .text_style(ui_text_style("BodySmall"))
                                                .color(ui_on_surface_variant()),
                                            )
                                            .halign(egui::Align::Min)
                                            .truncate(),
                                        );
                                    }
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(columns.actions_width, 34.0),
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.menu_button("...", |ui| {
                                                if ui.button(tr("Открыть доску")).clicked()
                                                {
                                                    open_project = Some(summary.project.id.clone());
                                                    ui.close();
                                                }
                                                if ui
                                                    .button(if summary.is_favorite {
                                                        tr("Убрать из избранного")
                                                    } else {
                                                        tr("Добавить в избранное")
                                                    })
                                                    .clicked()
                                                {
                                                    favorite_project =
                                                        Some(summary.project.id.clone());
                                                    ui.close();
                                                }
                                                if ui.button(tr("Переименовать")).clicked()
                                                {
                                                    rename_project = Some(summary.project.clone());
                                                    ui.close();
                                                }
                                                if ui.button(tr("Удалить проект")).clicked()
                                                {
                                                    delete_project = Some(summary.project.clone());
                                                    ui.close();
                                                }
                                            });
                                            if !columns.minimal
                                                && icon_button(
                                                    ui,
                                                    UiIcon::Star,
                                                    false,
                                                    summary.is_favorite,
                                                    egui::vec2(26.0, 26.0),
                                                )
                                                .on_hover_text(if summary.is_favorite {
                                                    tr("Убрать из избранного")
                                                } else {
                                                    tr("Добавить в избранное")
                                                })
                                                .clicked()
                                            {
                                                favorite_project = Some(summary.project.id.clone());
                                            }
                                            let open_label = if columns.compact {
                                                ">"
                                            } else {
                                                tr("Открыть доску")
                                            };
                                            if ui
                                                .add(ui_text_button(if columns.compact {
                                                    open_label.to_owned()
                                                } else {
                                                    format!("{open_label} →")
                                                }))
                                                .on_hover_text(tr("Открыть доску"))
                                                .clicked()
                                            {
                                                open_project = Some(summary.project.id.clone());
                                            }
                                        },
                                    );
                                });
                            });
                        }
                    });
            }
        });
        if let Some(project_id) = open_project {
            self.open_dashboard_project(project_id);
        }
        if let Some(project_id) = favorite_project {
            self.toggle_project_favorite(&project_id);
        }
        if let Some(project) = rename_project {
            self.project_name = project.name.clone();
            self.editing_project = Some(project.id);
            self.show_project_creator = true;
        }
        if let Some(project) = delete_project {
            self.pending_project_delete = Some(project);
        }
    }

    fn draw_minimalist_project_overview(
        &mut self,
        ui: &mut egui::Ui,
        visible_summaries: &[ProjectSummary],
        title: &str,
        description: &str,
    ) {
        let glass = is_luma_glass();
        let mut open_project = None;
        let mut rename_project = None;
        let mut delete_project = None;
        let mut favorite_project = None;
        let mut project_details = None;
        let mut create_project = false;
        let mut toggle_join = false;

        let available_rect = ui.available_rect_before_wrap();
        let content_width = available_rect.width().min(800.0);
        let content_rect = egui::Rect::from_center_size(
            egui::pos2(
                available_rect.center().x,
                available_rect.top() + available_rect.height() * 0.5,
            ),
            egui::vec2(content_width, available_rect.height()),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if self.workspace_view == WorkspaceView::Projects {
                        tr("С возвращением")
                    } else {
                        title
                    })
                    .font(egui::FontId::new(
                        if self.workspace_view == WorkspaceView::Projects {
                            30.0
                        } else {
                            26.0
                        },
                        ui_font_regular(),
                    ))
                    .color(ui_on_surface()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.remote.is_none() {
                        if ui
                            .add(
                                ui_filled_button(format!("+  {}", tr("Новая доска")))
                                    .min_size(egui::vec2(96.0, 26.0)),
                            )
                            .clicked()
                        {
                            create_project = true;
                        }
                        if ui
                            .add(
                                ui_text_button(tr("Подключиться к комнате"))
                                    .min_size(egui::vec2(0.0, 26.0)),
                            )
                            .clicked()
                        {
                            toggle_join = true;
                        }
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(if self.workspace_view == WorkspaceView::Projects {
                    tr("Продолжайте с того места, где остановились.")
                } else {
                    description
                })
                .size(16.0)
                .color(ui_on_surface_variant()),
            );
            ui.add_space(18.0);

            let board_count = if self.workspace_view == WorkspaceView::Projects {
                self.project_summaries.len()
            } else {
                visible_summaries.len()
            };
            let board_word = if board_count % 100 / 10 == 1 {
                tr("досок")
            } else {
                match board_count % 10 {
                    1 => tr("доска"),
                    2..=4 => tr("доски"),
                    _ => tr("досок"),
                }
            };
            ui.horizontal(|ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                paint_ui_icon(ui.painter(), icon_rect, UiIcon::Grid, ui_on_surface());
                ui.label(
                    egui::RichText::new(if self.workspace_view == WorkspaceView::Projects {
                        tr("Ваши доски")
                    } else {
                        title
                    })
                    .size(14.0)
                    .color(ui_on_surface()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{board_count} {board_word}"))
                            .size(12.0)
                            .color(ui_on_surface_variant()),
                    );
                });
            });
            ui.add_space(10.0);

            if visible_summaries.is_empty() {
                ui.label(
                    egui::RichText::new(if self.search_query.trim().is_empty() {
                        match self.workspace_view {
                        WorkspaceView::Favorites => tr("Избранных проектов пока нет"),
                        WorkspaceView::RecentProjects => tr("Недавних проектов пока нет"),
                        _ => tr("Пока что здесь пусто"),
                        }
                    } else {
                        tr("Совпадений не найдено")
                    })
                    .text_style(ui_text_style("TitleLarge"))
                    .color(ui_on_surface()),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(if self.search_query.trim().is_empty() {
                        tr("Создайте свою первую доску, чтобы начать собирать и организовывать идеи.")
                    } else {
                        tr("Измените поисковый запрос и попробуйте ещё раз.")
                    })
                    .color(ui_on_surface_variant()),
                );
                if self.remote.is_none()
                    && ui.add(ui_filled_button(tr("Создать доску"))).clicked()
                {
                    create_project = true;
                }
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("minimalist-project-list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for summary in visible_summaries {
                            let row_width = ui.available_width();
                            let row_height = 100.0;
                            let (row_rect, row_response) = ui.allocate_exact_size(
                                egui::vec2(row_width, row_height),
                                egui::Sense::hover(),
                            );
                            let card_fill = if row_response.hovered() {
                                ui_surface_container_low()
                            } else {
                                ui_surface()
                            };
                            let card_border = if dark_theme_enabled() {
                                if row_response.hovered() {
                                    egui::Color32::from_rgb(58, 58, 58)
                                } else {
                                    ui_outline_variant()
                                }
                            } else if row_response.hovered() {
                                egui::Color32::from_rgb(218, 218, 218)
                            } else {
                                egui::Color32::from_rgb(234, 234, 234)
                            };
                            if glass {
                                paint_glass_surface(
                                    ui.painter(),
                                    row_rect,
                                    18,
                                    row_response.hovered(),
                                    true,
                                );
                            } else {
                                ui.painter().rect_filled(
                                    row_rect,
                                    egui::CornerRadius::same(16),
                                    card_fill,
                                );
                                ui.painter().rect_stroke(
                                    row_rect,
                                    egui::CornerRadius::same(16),
                                    egui::Stroke::new(1.0, card_border),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let content_rect = row_rect.shrink2(egui::vec2(10.0, 10.0));
                            ui.scope_builder(
                                egui::UiBuilder::new().max_rect(content_rect),
                                |ui| {
                                    ui.set_width(content_rect.width());
                                    ui.set_height(content_rect.height());
                                    ui.horizontal(|ui| {
                                        let compact = row_width < 720.0;
                                        let narrow = row_width < 480.0;
                                        let tile_size = 40.0;
                                        let (tile_rect, _) = ui.allocate_exact_size(
                                            egui::vec2(tile_size, tile_size),
                                            egui::Sense::hover(),
                                        );
                                        let tile_radius = 10;
                                        if glass {
                                            paint_glass_surface(
                                                ui.painter(),
                                                tile_rect,
                                                tile_radius,
                                                false,
                                                false,
                                            );
                                        } else {
                                            ui.painter().rect_filled(
                                                tile_rect,
                                                egui::CornerRadius::same(tile_radius),
                                                ui_surface_container_low(),
                                            );
                                            ui.painter().rect_stroke(
                                                tile_rect,
                                                egui::CornerRadius::same(tile_radius),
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
                                        }
                                        paint_button_sheen(
                                            ui.painter(),
                                            tile_rect,
                                            tile_radius,
                                            false,
                                        );
                                        paint_ui_icon(
                                            ui.painter(),
                                            tile_rect.shrink(tile_size * 0.28),
                                            UiIcon::Folder,
                                            ui_on_surface_variant(),
                                        );
                                        ui.add_space(if narrow { 8.0 } else { 12.0 });

                                        let details_width = (ui.available_width()
                                            - 24.0
                                            - ui.spacing().item_spacing.x)
                                            .max(120.0);
                                        let last_activity = if summary.last_opened_at > 0 {
                                            format!(
                                                "{} {}",
                                                tr("Открыта"),
                                                project_age_label(summary.last_opened_at)
                                            )
                                        } else {
                                            format!(
                                                "{} {}",
                                                tr("Создана"),
                                                project_age_label(summary.project.created_at)
                                            )
                                        };
                                        let metadata = if let Some(count) = summary.sticker_count {
                                            let note_word = if count == 1 {
                                                tr("заметка")
                                            } else {
                                                tr("заметок")
                                            };
                                            format!("{count} {note_word}  ·  {last_activity}")
                                        } else {
                                            last_activity
                                        };
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(details_width, content_rect.height()),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                ui.set_width(details_width);
                                                ui.spacing_mut().item_spacing.y = 0.0;
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(&summary.project.name)
                                                            .size(14.0)
                                                            .color(ui_on_surface()),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.add_space(2.0);
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(metadata)
                                                            .size(11.0)
                                                            .color(ui_on_surface_variant()),
                                                    )
                                                    .truncate(),
                                                );
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    let open_width =
                                                        if narrow { 76.0 } else { 84.0 };
                                                    let open_label = if compact {
                                                        tr("Открыть")
                                                    } else {
                                                        tr("Открыть доску")
                                                    };
                                                    if ui
                                                        .add(
                                                            ui_tonal_button(format!(
                                                                "↗  {open_label}"
                                                            ))
                                                            .min_size(egui::vec2(
                                                                open_width,
                                                                26.0,
                                                            )),
                                                        )
                                                        .clicked()
                                                    {
                                                        open_project =
                                                            Some(summary.project.id.clone());
                                                    }

                                                    let favorite_size = 24.0;
                                                    let (favorite_rect, favorite_response) =
                                                        ui.allocate_exact_size(
                                                            egui::vec2(
                                                                favorite_size,
                                                                favorite_size,
                                                            ),
                                                            egui::Sense::click(),
                                                        );
                                                    ui.painter().circle_filled(
                                                        favorite_rect.center(),
                                                        favorite_size * 0.5,
                                                        if summary.is_favorite {
                                                            ui_primary_container()
                                                        } else {
                                                            ui_surface_container_low()
                                                        },
                                                    );
                                                    if glass {
                                                        ui.painter().circle_stroke(
                                                            favorite_rect.center(),
                                                            favorite_size * 0.5,
                                                            egui::Stroke::new(
                                                                1.0,
                                                                ui_outline_variant(),
                                                            ),
                                                        );
                                                    }
                                                    paint_button_sheen(
                                                        ui.painter(),
                                                        favorite_rect,
                                                        (favorite_size * 0.5) as u8,
                                                        true,
                                                    );
                                                    paint_ui_icon(
                                                        ui.painter(),
                                                        favorite_rect
                                                            .shrink(favorite_size * 0.29),
                                                        UiIcon::Star,
                                                        if summary.is_favorite {
                                                            ui_on_primary_container()
                                                        } else {
                                                            ui_on_surface_variant()
                                                        },
                                                    );
                                                    if favorite_response
                                                        .on_hover_text(if summary.is_favorite {
                                                            tr("Убрать из избранного")
                                                        } else {
                                                            tr("Добавить в избранное")
                                                        })
                                                        .on_hover_cursor(
                                                            egui::CursorIcon::PointingHand,
                                                        )
                                                        .clicked()
                                                    {
                                                        favorite_project =
                                                            Some(summary.project.id.clone());
                                                    }

                                                    let (more_rect, more_response) =
                                                        ui.allocate_exact_size(
                                                            egui::vec2(24.0, 24.0),
                                                            egui::Sense::click(),
                                                        );
                                                    let more_radius = more_rect.width() * 0.5;
                                                    ui.painter().circle_filled(
                                                        more_rect.center(),
                                                        more_radius,
                                                        ui_surface_container_low(),
                                                    );
                                                    paint_button_sheen(
                                                        ui.painter(),
                                                        more_rect,
                                                        more_radius as u8,
                                                        true,
                                                    );
                                                    for offset in [-3.0, 0.0, 3.0] {
                                                        ui.painter().circle_filled(
                                                            egui::pos2(
                                                                more_rect.center().x,
                                                                more_rect.center().y + offset,
                                                            ),
                                                            1.1,
                                                            ui_on_surface_variant(),
                                                        );
                                                    }
                                                    let more_response = more_response
                                                        .on_hover_text(tr("Подробнее"))
                                                        .on_hover_cursor(
                                                            egui::CursorIcon::PointingHand,
                                                        );
                                                    let _ =
                                                        egui::Popup::menu(&more_response).show(
                                                            |ui| {
                                                                if ui
                                                                    .button(tr("Переименовать"))
                                                                    .clicked()
                                                                {
                                                                    rename_project = Some(
                                                                        summary.project.clone(),
                                                                    );
                                                                    ui.close();
                                                                }
                                                                if ui
                                                                    .button(tr("Удалить проект"))
                                                                    .clicked()
                                                                {
                                                                    delete_project = Some(
                                                                        summary.project.clone(),
                                                                    );
                                                                    ui.close();
                                                                }
                                                            },
                                                        );
                                                });
                                            },
                                        );
                                        if ui
                                            .add(
                                                ui_text_button(">")
                                                    .min_size(egui::vec2(24.0, 28.0)),
                                            )
                                            .on_hover_text(tr("Сведения о проекте"))
                                            .clicked()
                                        {
                                            project_details = Some(summary.project.clone());
                                        }
                                    });
                                },
                            );
                            ui.add_space(12.0);
                        }
                    });
            }

            if self.dashboard_join_open {
                ui.add_space(14.0);
                egui::Frame::new()
                    .fill(ui_surface_container_low())
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::same(16))
                    .show(ui, |ui| {
                        ui.label(
                        egui::RichText::new(tr("Подключиться к комнате"))
                            .text_style(ui_text_style("TitleSmall"))
                            .color(ui_on_surface()),
                        );
                        if self.peers.is_empty() {
                        ui.label(
                            egui::RichText::new(tr("Ищем устройства в локальной сети…"))
                                .color(ui_on_surface_variant()),
                        );
                        }
                        for peer in self.peers.clone() {
                        if ui
                            .add(ui_text_button(
                                peer.name.trim_end_matches("._sticky._tcp.local."),
                            ))
                            .clicked()
                        {
                            self.joining_peer = Some(peer);
                            self.dashboard_join_open = false;
                        }
                        }
                        ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.manual_peer_address)
                                .hint_text(tr("IP или http://IP:43651"))
                                .desired_width(260.0),
                        );
                        if ui
                            .add_enabled(
                                !self.manual_peer_address.trim().is_empty()
                                    && self.loading.is_none(),
                                ui_tonal_button(tr("Подключиться")),
                            )
                            .clicked()
                            && self.prepare_manual_peer()
                        {
                            self.dashboard_join_open = false;
                        }
                        });
                    });
            }
        });
        });

        if let Some(project) = project_details {
            self.project_description_draft = project.description.clone();
            self.project_details_id = Some(project.id);
        }
        if create_project {
            self.project_name.clear();
            self.editing_project = None;
            self.show_project_creator = true;
        }
        if toggle_join {
            self.dashboard_join_open = !self.dashboard_join_open;
            if self.dashboard_join_open {
                self.discover();
            }
        }
        if let Some(project_id) = open_project {
            self.open_dashboard_project(project_id);
        }
        if let Some(project_id) = favorite_project {
            self.toggle_project_favorite(&project_id);
        }
        if let Some(project) = rename_project {
            self.project_name = project.name.clone();
            self.editing_project = Some(project.id);
            self.show_project_creator = true;
        }
        if let Some(project) = delete_project {
            self.pending_project_delete = Some(project);
        }
    }

    pub(crate) fn draw_history_view(&mut self, ui: &mut egui::Ui) {
        let terminal = ui_style() == UiStyle::Terminal;
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(if terminal {
                    "HISTORY / SESSION"
                } else {
                    tr("История этого запуска")
                })
                .text_style(ui_text_style("DisplaySmall"))
                .color(ui_on_surface()),
            );
            ui.label(
                egui::RichText::new(if terminal {
                    "Recent workspace actions"
                } else {
                    tr("Действия появятся здесь, пока Sticky открыт.")
                })
                .text_style(ui_text_style("BodyMedium"))
                .color(ui_on_surface_variant()),
            );
            ui.add_space(16.0);
            if self.history.is_empty() {
                ui.label(
                    egui::RichText::new(if terminal {
                        "[ EMPTY ] no activity yet"
                    } else {
                        tr("Пока ничего не происходило")
                    })
                    .text_style(ui_text_style("TitleMedium"))
                    .color(ui_on_surface()),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(if terminal {
                        "Actions will appear here while Sticky is open."
                    } else {
                        tr("Создание и перемещение заметок будут отражаться в истории.")
                    })
                    .text_style(ui_text_style("BodySmall"))
                    .color(ui_on_surface_variant()),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("session-history-scroll")
                    .show(ui, |ui| {
                        for (index, action) in self.history.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(if terminal {
                                        format!("[{:02}]", index + 1)
                                    } else {
                                        format!("{:02}", index + 1)
                                    })
                                    .text_style(ui_text_style("LabelSmall"))
                                    .color(ui_on_surface_variant()),
                                );
                                if terminal {
                                    ui.label(
                                        egui::RichText::new(">")
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface()),
                                    );
                                }
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(action)
                                            .text_style(ui_text_style("BodyMedium"))
                                            .color(ui_on_surface()),
                                    )
                                    .wrap(),
                                );
                            });
                            ui.separator();
                        }
                    });
            }
        });
    }

    pub(crate) fn draw_project_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_project_creator {
            return;
        }
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let terminal = ui_style() == UiStyle::Terminal;
        let title = if self.editing_project.is_some() {
            tr("Переименовать проект")
        } else {
            tr("Новый проект")
        };
        egui::Window::new(ui_window_title(title))
            .id(egui::Id::unique("project-editor-dialog"))
            .open(&mut open)
            .default_size([440.0, 240.0])
            .resizable(false)
            .frame(ui_dialog_frame(
                ui_surface_container_high(),
                if terminal { 16 } else { 20 },
            ))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(if self.editing_project.is_some() {
                        tr("Дай пространству новое имя")
                    } else {
                        tr("Как назовём новую доску?")
                    })
                    .text_style(ui_text_style("TitleLarge"))
                    .color(ui_on_surface()),
                );
                ui.add_space(12.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.project_name)
                        .hint_text(tr("Например, «Идеи для дома»"))
                        .align(egui::Align2::LEFT_CENTER)
                        .desired_width(f32::INFINITY),
                );
                if response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                    save = true;
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(ui_filled_button(if self.editing_project.is_some() {
                            tr("Сохранить")
                        } else {
                            tr("Создать проект")
                        }))
                        .clicked()
                    {
                        save = true;
                    }
                    if ui.add(ui_outlined_button(tr("Отмена"))).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if save {
            if self.editing_project.is_some() {
                self.rename_project();
            } else {
                self.create_project();
            }
        }
        if !open {
            self.show_project_creator = false;
            self.editing_project = None;
            self.project_name.clear();
            self.room_project_creation_pending = false;
        }
    }

    pub(crate) fn draw_project_details_dialog(&mut self, ctx: &egui::Context) {
        let Some(project_id) = self.project_details_id.clone() else {
            return;
        };
        let Some(project) = self
            .projects
            .iter()
            .find(|project| project.id == project_id)
            .cloned()
        else {
            self.project_details_id = None;
            self.set_message(tr("Проект не найден."));
            return;
        };

        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        egui::Window::new(ui_window_title(tr("Сведения о проекте")))
            .id(egui::Id::unique("project-details-dialog"))
            .open(&mut open)
            .default_size([460.0, 340.0])
            .resizable(false)
            .frame(ui_dialog_frame(ui_surface_container_high(), 20))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(&project.name)
                        .text_style(ui_text_style("TitleLarge"))
                        .color(ui_on_surface()),
                );
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(tr("Основная идея или задача"))
                        .text_style(ui_text_style("LabelMedium"))
                        .color(ui_on_surface_variant()),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::multiline(&mut self.project_description_draft)
                        .desired_rows(6)
                        .desired_width(f32::INFINITY)
                        .char_limit(2000)
                        .hint_text(tr("Опишите основную идею или задачу проекта")),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui.add(ui_filled_button(tr("Сохранить"))).clicked() {
                        save = true;
                    }
                    if ui.add(ui_outlined_button(tr("Отмена"))).clicked() {
                        cancel = true;
                    }
                });
            });

        if save {
            let description = self.project_description_draft.clone();
            if self.update_project_description(&project_id, &description) {
                self.project_details_id = None;
            }
        }
        if cancel || !open {
            self.project_details_id = None;
        }
    }

    pub(crate) fn draw_delete_project_dialog(&mut self, ctx: &egui::Context) {
        let Some(project) = self.pending_project_delete.clone() else {
            return;
        };
        let mut open = true;
        let mut confirm = false;
        let mut cancel = false;
        let terminal = ui_style() == UiStyle::Terminal;
        egui::Window::new(ui_window_title(tr("Удалить проект?")))
            .id(egui::Id::unique("project-delete-confirmation"))
            .open(&mut open)
            .default_size([440.0, 220.0])
            .resizable(false)
            .frame(ui_dialog_frame(
                ui_surface_container_high(),
                if terminal { 16 } else { 20 },
            ))
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(format!("{} «{}»?", tr("Удалить"), project.name))
                        .text_style(ui_text_style("TitleLarge"))
                        .color(ui_on_surface()),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(
                        tr("Вместе с проектом будут удалены его стикеры и рисунки. Это действие нельзя отменить."),
                    )
                    .color(ui_on_surface_variant()),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(ui_danger_button(tr("Удалить")).min_size(egui::vec2(88.0, 40.0)))
                        .clicked()
                    {
                        confirm = true;
                    }
                    if ui.add(ui_outlined_button(tr("Отмена"))).clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            open = false;
        }
        if confirm {
            self.delete_project();
        } else if !open {
            self.pending_project_delete = None;
        }
    }

    pub(crate) fn draw_toast(&mut self, ctx: &egui::Context) {
        if let Some((message, started)) = &self.message {
            if started.elapsed() < std::time::Duration::from_secs(5) {
                let toast_radius = if ui_style() == UiStyle::Terminal {
                    2
                } else {
                    ui_corner_radius()
                };
                egui::Area::new(egui::Id::unique("toast"))
                    .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0))
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(ui_surface_container_high())
                            .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                            .corner_radius(egui::CornerRadius::same(toast_radius))
                            .inner_margin(egui::Margin::symmetric(20, 14))
                            .show(ui, |ui| {
                                ui.label(message);
                            });
                    });
            } else {
                self.message = None;
            }
        }
    }
}
