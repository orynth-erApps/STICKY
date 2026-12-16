use crate::*;

fn unlock_button_pop_scale(elapsed: f32, delay: f32) -> f32 {
    let progress = ((elapsed - delay) / 0.48).clamp(0.0, 1.0);
    let eased = 1.0 + 2.70158 * (progress - 1.0).powi(3) + 1.70158 * (progress - 1.0).powi(2);
    1.22 - 0.22 * eased
}

pub(crate) fn format_project_text_export(
    project_name: &str,
    stickers: &[Sticker],
    connections: &[BoardConnection],
) -> String {
    let mut ordered_stickers: Vec<_> = stickers.iter().collect();
    ordered_stickers.sort_by(|left, right| {
        left.y
            .total_cmp(&right.y)
            .then_with(|| left.x.total_cmp(&right.x))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut output = format!("{}: {project_name}\n", tr("Проект"));
    let mut sticker_titles = HashMap::new();
    for (index, sticker) in ordered_stickers.iter().enumerate() {
        let title = if sticker.title.trim().is_empty() {
            format!("{} {}", tr("Заметка без названия"), index + 1)
        } else {
            sticker.title.trim().to_owned()
        };
        sticker_titles.insert(sticker.id.as_str(), title.clone());
    }

    let mut groups = std::collections::BTreeMap::<String, Vec<&Sticker>>::new();
    for sticker in ordered_stickers {
        groups
            .entry(sticker.group_name.trim().to_owned())
            .or_default()
            .push(sticker);
    }

    let mut groups = groups.into_iter().collect::<Vec<_>>();
    groups.sort_by(|(left_name, left_stickers), (right_name, right_stickers)| {
        let left_first = left_stickers.first().expect("group is non-empty");
        let right_first = right_stickers.first().expect("group is non-empty");
        left_first
            .y
            .total_cmp(&right_first.y)
            .then_with(|| left_first.x.total_cmp(&right_first.x))
            .then_with(|| left_first.id.cmp(&right_first.id))
            .then_with(|| left_name.cmp(right_name))
    });
    for (group_name, grouped_stickers) in groups {
        let group_title = if group_name.is_empty() {
            tr("Без группы")
        } else {
            &group_name
        };
        output.push_str(&format!("\n\n===== {group_title} =====\n"));
        for sticker in grouped_stickers {
            let title = sticker_titles
                .get(sticker.id.as_str())
                .expect("sticker title was prepared");
            output.push_str(&format!("\n---\n{}: {title}\n", tr("Заметка")));

            if let Some(marker) = sticker_marker_label(&sticker.marker, &sticker.marker_text) {
                let marker = match marker.as_str() {
                    "Важно" => tr("Важно"),
                    "Идея" => tr("Идея"),
                    "Вопрос" => tr("Вопрос"),
                    "Задача" => tr("Задача"),
                    _ => marker.as_str(),
                };
                output.push_str(&format!("{}: {marker}\n", tr("Маркер")));
            }
            if !group_name.is_empty() {
                output.push_str(&format!("{}: {group_name}\n", tr("Группа")));
            }
            if !sticker.body.trim().is_empty() {
                output.push_str(&format!("\n{}\n{}\n", tr("Текст"), sticker.body.trim()));
            }
            for text_block in &sticker.positioned_text {
                if !text_block.text.trim().is_empty() {
                    output.push_str(&format!(
                        "\n{}:\n{}\n",
                        tr("Дополнительный текст"),
                        text_block.text.trim()
                    ));
                }
            }
            if sticker.image_data.is_some() {
                output.push_str(&format!("{}\n", tr("Есть прикреплённое изображение")));
            }
        }
    }

    let mut exported_connections = connections
        .iter()
        .filter_map(|connection| {
            let from = sticker_titles.get(connection.from_sticker.as_str())?;
            let to = sticker_titles.get(connection.to_sticker.as_str())?;
            Some((from, to))
        })
        .collect::<Vec<_>>();
    exported_connections.sort();
    if !exported_connections.is_empty() {
        output.push_str(&format!("\n---\n{}:\n", tr("Связи")));
        for (from, to) in exported_connections {
            output.push_str(&format!("- {from} -> {to}\n"));
        }
    }
    output
}

impl StickyApp {
    pub(crate) fn new(
        state: AppState,
        runtime: Handle,
        app_logo_texture: egui::TextureHandle,
        undo_icon_texture: egui::TextureHandle,
        redo_icon_texture: egui::TextureHandle,
        marker_bulb_texture: egui::TextureHandle,
        locked_badge_texture: egui::TextureHandle,
        minimalist_style_texture: egui::TextureHandle,
        terminal_style_texture: egui::TextureHandle,
    ) -> Self {
        let language = UiLanguage::English;
        set_ui_language(language);
        let comment_author = String::new();
        let comment_author_id = Uuid::new_v4().to_string();
        let database_exists = state
            .inner
            .database
            .metadata()
            .map(|metadata| metadata.len() > 0)
            .unwrap_or(false);
        let (remote_updates_tx, remote_updates_rx) = std::sync::mpsc::channel();
        let (ui_events_tx, ui_events_rx) = std::sync::mpsc::channel();
        let app = Self {
            state,
            runtime,
            app_logo_texture,
            undo_icon_texture,
            redo_icon_texture,
            marker_bulb_texture,
            locked_badge_texture,
            minimalist_style_texture,
            terminal_style_texture,
            toolbar_export_separator_x: None,
            comment_author: comment_author.clone(),
            saved_comment_author: comment_author,
            comment_author_id,
            comment_dialog_sticker: None,
            note_comments: Vec::new(),
            comment_preview_cache: HashMap::new(),
            comment_preview_errors: HashMap::new(),
            comment_preview_loading: HashSet::new(),
            comment_preview_refreshed_at: HashMap::new(),
            comment_read_cache: HashMap::new(),
            comment_read_errors: HashMap::new(),
            comment_draft: String::new(),
            comments_loading: false,
            comment_submit_pending: false,
            comment_refreshed_at: None,
            comment_watch: std::sync::Arc::new(std::sync::Mutex::new(None)),
            authenticated: true,
            password: String::new(),
            session_project_password: None,
            pending_project_id: None,
            project_name: String::new(),
            project_details_id: None,
            project_description_draft: String::new(),
            show_project_creator: false,
            show_room_creator: false,
            room_name: String::new(),
            room_password: String::new(),
            room_project_id: None,
            room_project_creation_pending: false,
            share_after_room_setup: false,
            dashboard_join_open: false,
            editing_project: None,
            pending_project_delete: None,
            projects: Vec::new(),
            project_summaries: Vec::new(),
            project_summaries_dirty: true,
            selected_project: None,
            stickers: Vec::new(),
            selected_stickers: HashSet::new(),
            text_selections: HashMap::new(),
            positioned_text_selections: HashMap::new(),
            active_positioned_text: None,
            positioned_text_drag: None,
            active_positioned_text_drag: None,
            active_text_drag: None,
            text_move_mode: false,
            pending_edits: HashSet::new(),
            search_query: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: BoardClipboard::default(),
            export_path: None,
            export_restore_view: None,
            export_selection_only: false,
            export_screenshot_requested: false,
            inspector_layers: false,
            history: Vec::new(),
            workspace_view: WorkspaceView::Projects,
            drawing_mode: false,
            drawing_sticker: None,
            strokes: Vec::new(),
            connections: Vec::new(),
            current_arrow: None,
            current_stroke: Vec::new(),
            current_sticker_stroke: Vec::new(),
            dark_theme: dark_theme_enabled(),
            language,
            auth_preview_tab: 0,
            auth_preview_changed_at: std::time::Instant::now(),
            auth_preview_initialized: false,
            show_grid: true,
            show_minimap: true,
            eraser_mode: false,
            eraser_gesture_changed: false,
            note_arrow_mode: None,
            pending_note_arrow: None,
            connector_mode: false,
            connecting_from: None,
            view_offset: egui::Vec2::ZERO,
            pan_active: false,
            pan_velocity: egui::Vec2::ZERO,
            zoom: 1.0,
            render_zoom: 1.0,
            zoom_animation: None,
            note_arrow_style: StickerArrowStyle::Straight,
            zoom_anchor: None,
            show_password: false,
            auth_error: None,
            database_unlocked: false,
            database_exists,
            database_unlock_error: None,
            changing_database_password: false,
            new_database_password: String::new(),
            confirm_database_password: String::new(),
            database_unlock_task: None,
            database_unlock_started_at: None,
            database_unlock_screen_started_at: None,
            database_unlock_transition_started_at: None,
            create_new_password_clicked_at: None,
            login_transition_started_at: None,
            login_password_dot_count: 0,
            startup_at: std::time::Instant::now(),
            loading: None,
            loading_project: false,
            message: None,
            lan_address: None,
            peers: Vec::new(),
            joining_peer: None,
            manual_peer_address: String::new(),
            peer_password: String::new(),
            entry_screen: EntryScreen::Projects,
            editing_sticker: None,
            active_drag: None,
            active_resize: None,
            drag_velocity: egui::Vec2::ZERO,
            drag_wobble_phase: 0.0,
            settle_effect: None,
            sticker_appear_effect: None,
            remote: None,
            local_projects: Vec::new(),
            local_project_id: None,
            local_stickers: Vec::new(),
            remote_updates_tx,
            remote_updates_rx,
            ui_events_tx,
            ui_events_rx,
            websocket_task: None,
            egui_ctx: None,
            sticker_textures: HashMap::new(),
        };
        app
    }

    fn load_unlocked_storage(&mut self, password_hash: String) -> Result<(), String> {
        *self
            .state
            .inner
            .password_hash
            .write()
            .map_err(|error| error.to_string())? = Some(password_hash);
        let database_style = load_ui_style_db(&self.state.inner.database)?;
        let preferences = load_ui_preferences_file(&self.state.inner.database)?;
        let style = preferences
            .map(|preferences| preferences.style)
            .unwrap_or(database_style);
        if let Some(preferences) = preferences {
            self.dark_theme = preferences.dark_theme;
            set_luma_glass_effects_enabled(preferences.luma_glass_effects_enabled);
        }
        self.language = load_ui_language_db(&self.state.inner.database)?;
        set_ui_language(self.language);
        set_ui_style(style);
        self.comment_author = load_comment_author_db(&self.state.inner.database)?;
        self.saved_comment_author = self.comment_author.clone();
        self.comment_author_id = load_or_create_comment_author_id_db(&self.state.inner.database)?;
        let projects = load_projects_db(&self.state.inner.database)?;
        self.selected_project = projects.first().map(|project| project.id.clone());
        self.local_project_id = self.selected_project.clone();
        self.local_projects = projects.clone();
        self.projects = projects;
        Ok(())
    }

    pub(crate) fn unlock_local_storage(&mut self) {
        if self.database_unlock_task.is_some() {
            return;
        }
        if self.password.trim().len() < 8 {
            self.database_unlock_error =
                Some(tr("Пароль должен содержать не менее 8 символов.").to_owned());
            return;
        }
        if self.changing_database_password {
            if self.new_database_password.trim().len() < 8 {
                self.database_unlock_error =
                    Some(tr("Новый пароль должен содержать не менее 8 символов.").to_owned());
                return;
            }
            if self.new_database_password != self.confirm_database_password {
                self.database_unlock_error = Some(tr("Новые пароли не совпадают.").to_owned());
                return;
            }
        }
        let password = self.password.clone();
        let new_password = self.new_database_password.clone();
        let changing_password = self.changing_database_password;
        let database = self.state.inner.database.clone();
        let (sender, receiver) = std::sync::mpsc::channel();
        let spawn_result = std::thread::Builder::new()
            .name("sticky-storage-unlock".to_owned())
            .spawn(move || {
                let result = if changing_password {
                    change_local_database_password(&database, &password, &new_password)
                } else {
                    unlock_database(&database, &password)
                };
                let _ = sender.send(result);
            });
        self.password.clear();
        match spawn_result {
            Ok(_) => {
                self.database_unlock_task = Some(receiver);
                self.database_unlock_started_at = Some(std::time::Instant::now());
                self.database_unlock_error = None;
            }
            Err(error) => {
                self.database_unlock_error =
                    Some(format!("{}: {error}", tr("Не удалось открыть хранилище")));
            }
        }
    }

    pub(crate) fn poll_database_unlock_task(&mut self) {
        let result =
            self.database_unlock_task
                .as_ref()
                .and_then(|receiver| match receiver.try_recv() {
                    Ok(result) => Some(result),
                    Err(std::sync::mpsc::TryRecvError::Empty) => None,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        Some(Err(tr("Не удалось открыть хранилище").to_owned()))
                    }
                });
        let Some(result) = result else {
            return;
        };
        self.database_unlock_task = None;
        self.database_unlock_started_at = None;
        self.complete_database_unlock(result);
    }

    fn complete_database_unlock(&mut self, result: Result<String, String>) {
        let result = result.and_then(|hash| self.load_unlocked_storage(hash));
        match result {
            Ok(()) => {
                self.database_unlocked = true;
                self.database_exists = true;
                self.database_unlock_error = None;
                self.changing_database_password = false;
                self.new_database_password.clear();
                self.confirm_database_password.clear();
                self.database_unlock_transition_started_at =
                    self.egui_ctx.as_ref().map(|_| std::time::Instant::now());
                self.persist_ui_preferences();
                if let Some(ctx) = self.egui_ctx.as_ref() {
                    apply_workspace_visuals(ctx, self.dark_theme);
                }
                self.state
                    .inner
                    .database_ready
                    .store(true, Ordering::Relaxed);
            }
            Err(error) => {
                self.database_unlock_error =
                    Some(format!("{}: {error}", tr("Не удалось открыть хранилище")));
            }
        }
    }

    pub(crate) fn persist_ui_preferences(&mut self) {
        if let Err(error) = save_ui_preferences_file(
            &self.state.inner.database,
            ui_style(),
            self.dark_theme,
            luma_glass_effects_enabled(),
        ) {
            self.set_message(format!(
                "{}: {error}",
                tr("Не удалось сохранить настройки темы")
            ));
        }
    }

    fn draw_database_unlock(&mut self, root_ui: &mut egui::Ui) {
        self.poll_database_unlock_task();
        if let Some(started_at) = self.database_unlock_transition_started_at {
            let elapsed = started_at.elapsed().as_secs_f32();
            if elapsed >= 0.88 {
                self.database_unlock_transition_started_at = None;
                root_ui.ctx().request_repaint();
            } else {
                self.draw_database_unlock_transition(root_ui, elapsed);
            }
            return;
        }
        if self.database_unlocked {
            return;
        }
        let screen_started_at = self
            .database_unlock_screen_started_at
            .get_or_insert_with(std::time::Instant::now);
        let mut screen_elapsed = screen_started_at.elapsed().as_secs_f32();
        if let Some(clicked_at) = self.create_new_password_clicked_at {
            let elapsed = clicked_at.elapsed();
            if elapsed >= std::time::Duration::from_millis(320) {
                self.changing_database_password = true;
                self.create_new_password_clicked_at = None;
                self.database_unlock_error = None;
                let now = std::time::Instant::now();
                self.database_unlock_screen_started_at = Some(now);
                screen_elapsed = 0.0;
            } else {
                root_ui
                    .ctx()
                    .request_repaint_after(std::time::Duration::from_millis(16));
            }
        }
        let mut submit = false;
        let terminal = ui_style() == UiStyle::Terminal;
        let mut central_layer = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui_app_background()))
            .show(root_ui, |ui| {
                central_layer = Some(ui.layer_id());
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.18).max(64.0));
                    egui::Frame::new()
                        .fill(ui_surface())
                        .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                        .corner_radius(egui::CornerRadius::same(if terminal { 2 } else { 12 }))
                        .inner_margin(egui::Margin::same(32))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().min(420.0));
                            ui.vertical_centered(|ui| {
                                let (logo, _) = ui.allocate_exact_size(
                                    egui::vec2(48.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                paint_app_logo(ui.painter(), logo, &self.app_logo_texture);
                                ui.add_space(16.0);
                                ui.label(
                                    egui::RichText::new(tr("Зашифрованное хранилище Sticky"))
                                        .text_style(ui_text_style("HeadlineSmall"))
                                        .color(ui_on_surface()),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(if self.database_exists {
                                        if self.changing_database_password {
                                            tr(
                                                "Введите текущий пароль и новый. Проекты сохранятся.",
                                            )
                                        } else {
                                            tr("Введите пароль, чтобы разблокировать проекты.")
                                        }
                                    } else {
                                        tr("Создайте пароль для шифрования локальных данных.")
                                    })
                                    .text_style(ui_text_style("BodyMedium"))
                                    .color(ui_outline()),
                                );
                            });
                            ui.add_space(20.0);
                            if self.changing_database_password {
                                ui.label(tr("Текущий пароль"));
                            } else {
                                ui.label(tr("Пароль проектов"));
                            }
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.password)
                                    .password(!self.show_password)
                                    .hint_text(tr("Не менее 8 символов"))
                                    .desired_width(f32::INFINITY)
                                    .id_salt("database-unlock-password"),
                            );
                            if response.changed() {
                                self.database_unlock_error = None;
                            }
                            if response.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            {
                                submit = true;
                            }
                            if self.changing_database_password {
                                ui.add_space(12.0);
                                ui.label(tr("Новый пароль"));
                                let new_password_response = ui.add(
                                    egui::TextEdit::singleline(&mut self.new_database_password)
                                        .password(true)
                                        .hint_text(tr("Не менее 8 символов"))
                                        .desired_width(f32::INFINITY)
                                        .id_salt("database-new-password"),
                                );
                                if new_password_response.changed() {
                                    self.database_unlock_error = None;
                                }
                                if new_password_response.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                                {
                                    submit = true;
                                }
                                ui.add_space(12.0);
                                ui.label(tr("Повтори новый пароль"));
                                let confirm_response = ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.confirm_database_password,
                                    )
                                    .password(true)
                                    .hint_text(tr("Повтори новый пароль"))
                                    .desired_width(f32::INFINITY)
                                    .id_salt("database-confirm-password"),
                                );
                                if confirm_response.changed() {
                                    self.database_unlock_error = None;
                                }
                                if confirm_response.lost_focus()
                                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                                {
                                    submit = true;
                                }
                            }
                            if let Some(error) = &self.database_unlock_error {
                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new(error)
                                        .text_style(ui_text_style("BodySmall"))
                                        .color(ui_error()),
                                );
                            }
                            ui.add_space(16.0);
                            let primary_height = if terminal { 38.0 } else { 48.0 };
                            let primary_rect = egui::Rect::from_min_size(
                                ui.cursor().min,
                                egui::vec2(ui.available_width(), primary_height),
                            );
                            let primary_scale = unlock_button_pop_scale(screen_elapsed, 0.0);
                            let primary_center = primary_rect.center().to_vec2();
                            let primary_transform =
                                egui::emath::TSTransform::from_translation(primary_center)
                                    * egui::emath::TSTransform::from_scaling(primary_scale)
                                    * egui::emath::TSTransform::from_translation(-primary_center);
                            let primary_clicked = ui
                                .with_visual_transform(primary_transform, |ui| {
                                    ui.add_sized(
                                        [ui.available_width(), primary_height],
                                        ui_filled_button(if self.changing_database_password {
                                            if terminal {
                                                "[CHANGE PASSWORD]"
                                            } else {
                                                tr("Сменить пароль")
                                            }
                                        } else if self.database_exists {
                                            if terminal {
                                                "[UNLOCK]"
                                            } else {
                                                tr("Разблокировать")
                                            }
                                        } else if terminal {
                                            "[CREATE STORAGE]"
                                        } else {
                                            tr("Создать защищённое хранилище")
                                        }),
                                    )
                                })
                                .inner
                                .clicked();
                            submit |= primary_clicked;
                            if screen_elapsed < 0.48 {
                                ui.ctx()
                                    .request_repaint_after(std::time::Duration::from_millis(16));
                            }
                            if self.database_exists && !self.changing_database_password {
                                ui.add_space(6.0);
                                let button_elapsed = self
                                    .create_new_password_clicked_at
                                    .map(|started_at| started_at.elapsed().as_secs_f32());
                                let bounce_scale = button_elapsed
                                    .map(|elapsed| {
                                        1.0 - 0.075
                                            * (-16.0 * elapsed).exp()
                                            * (24.0 * elapsed).cos()
                                    })
                                    .unwrap_or(1.0);
                                let entry_scale = unlock_button_pop_scale(screen_elapsed, 0.12);
                                let button_rect = egui::Rect::from_min_size(
                                    ui.cursor().min,
                                    egui::vec2(ui.available_width(), 34.0),
                                );
                                let center = button_rect.center().to_vec2();
                                let transform = egui::emath::TSTransform::from_translation(center)
                                    * egui::emath::TSTransform::from_scaling(
                                        bounce_scale * entry_scale,
                                    )
                                    * egui::emath::TSTransform::from_translation(-center);
                                let response = ui
                                    .with_visual_transform(transform, |ui| {
                                        ui.add_sized(
                                            [ui.available_width(), 34.0],
                                            ui_outlined_button(if terminal {
                                                "[CREATE NEW PASSWORD >]"
                                            } else {
                                                tr("Создать новый пароль >")
                                            }),
                                        )
                                    })
                                    .inner;
                                if response.clicked() {
                                    self.create_new_password_clicked_at =
                                        Some(std::time::Instant::now());
                                }
                                if screen_elapsed < 0.60 {
                                    ui.ctx().request_repaint_after(
                                        std::time::Duration::from_millis(16),
                                    );
                                }
                            } else if self.changing_database_password {
                                ui.add_space(4.0);
                                if ui
                                    .add_sized(
                                        [ui.available_width(), 32.0],
                                        ui_text_button(if terminal {
                                            "[< BACK]"
                                        } else {
                                            tr("Назад")
                                        }),
                                    )
                                    .clicked()
                                {
                                    self.changing_database_password = false;
                                    self.new_database_password.clear();
                                    self.confirm_database_password.clear();
                                    self.database_unlock_error = None;
                                }
                            }
                        });
                });
            });
        let ctx = root_ui.ctx();
        let reveal = ctx.animate_bool_with_time(
            egui::Id::unique("database-unlock-screen-reveal"),
            true,
            0.46,
        );
        if reveal < 0.999 {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        let t = reveal.clamp(0.0, 1.0);
        let eased = 1.0 + 2.70158 * (t - 1.0).powi(3) + 1.70158 * (t - 1.0).powi(2);
        let mut scale = 1.035 - 0.035 * eased;
        let pending_elapsed = self
            .database_unlock_started_at
            .map(|started_at| started_at.elapsed().as_secs_f32());
        if let Some(elapsed) = pending_elapsed {
            scale += 0.012 * (elapsed * 2.0).sin().abs();
        }
        if let Some(layer) = central_layer {
            let center = root_ui.available_rect_before_wrap().center().to_vec2();
            let transform = egui::emath::TSTransform::from_translation(center)
                * egui::emath::TSTransform::from_scaling(scale)
                * egui::emath::TSTransform::from_translation(-center);
            ctx.set_transform_layer(layer, transform);
        }
        if self.database_unlock_task.is_some() {
            self.draw_database_unlock_progress(ctx);
        }
        if submit {
            self.unlock_local_storage();
        }
    }

    fn draw_database_unlock_progress(&self, ctx: &egui::Context) {
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
        let screen_rect = ctx.content_rect();
        egui::Area::new(egui::Id::unique("database-unlock-progress"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen_rect.min)
            .interactable(true)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen_rect.size(), egui::Sense::click());
                let painter = ui.painter_at(rect);
                painter.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_black_alpha(30),
                );
                let center = rect.center();
                painter.circle_filled(center, 34.0, ui_surface());
                painter.circle_stroke(center, 34.0, egui::Stroke::new(1.0, ui_outline_variant()));
                let time = ctx.input(|input| input.time) as f32;
                let start_angle = time * 4.8;
                let points = (0..20)
                    .map(|index| {
                        let angle =
                            start_angle + index as f32 / 19.0 * std::f32::consts::TAU * 0.72;
                        center + egui::vec2(angle.cos(), angle.sin()) * 19.0
                    })
                    .collect::<Vec<_>>();
                painter.add(egui::Shape::line(
                    points,
                    egui::Stroke::new(3.0, ui_primary()),
                ));
                painter.text(
                    center + egui::vec2(0.0, 48.0),
                    egui::Align2::CENTER_TOP,
                    tr("Загрузка…"),
                    egui::FontId::new(13.0, ui_font_regular()),
                    ui_on_surface_variant(),
                );
            });
    }

    fn draw_database_unlock_transition(&self, root_ui: &mut egui::Ui, elapsed: f32) {
        root_ui
            .ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
        let terminal = ui_style() == UiStyle::Terminal;
        let duration = 0.42;
        let collapse = ((elapsed - 0.18) / duration).clamp(0.0, 1.0);
        let collapse = 1.0 - (1.0 - collapse).powi(3);
        let checkmark_visible = elapsed >= 0.60;
        let arrow_dashes = ((1.0 - collapse) * 6.0).ceil() as usize;
        let arrow = format!("<{}>", "-".repeat(arrow_dashes));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui_app_background()))
            .show(root_ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() * 0.18).max(64.0));
                    egui::Frame::new()
                        .fill(ui_surface())
                        .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                        .corner_radius(egui::CornerRadius::same(if terminal { 2 } else { 12 }))
                        .inner_margin(egui::Margin::same(32))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width().min(420.0));
                            ui.vertical_centered(|ui| {
                                let (logo, _) = ui.allocate_exact_size(
                                    egui::vec2(48.0, 48.0),
                                    egui::Sense::hover(),
                                );
                                paint_app_logo(ui.painter(), logo, &self.app_logo_texture);
                                ui.add_space(16.0);
                                ui.label(
                                    egui::RichText::new(if self.changing_database_password {
                                        "[ PASSWORD UPDATED ]"
                                    } else {
                                        "[ ACCESS GRANTED ]"
                                    })
                                    .text_style(ui_text_style("LabelLarge"))
                                    .color(ui_on_surface()),
                                );
                                ui.add_space(24.0);
                                let full_width = ui.available_width();
                                let button_width = if checkmark_visible {
                                    44.0
                                } else {
                                    full_width - (full_width - 44.0) * collapse
                                };
                                let (button_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(button_width, 38.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    button_rect,
                                    egui::CornerRadius::same(ui_corner_radius()),
                                    ui_primary(),
                                );
                                if checkmark_visible {
                                    paint_ui_icon(
                                        ui.painter(),
                                        button_rect.shrink(10.0),
                                        UiIcon::Check,
                                        ui_on_primary(),
                                    );
                                } else {
                                    ui.painter().text(
                                        button_rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        arrow,
                                        egui::FontId::new(15.0, ui_font_medium()),
                                        ui_on_primary(),
                                    );
                                }
                            });
                        });
                });
            });
    }

    pub(crate) fn set_message(&mut self, message: impl Into<String>) {
        self.message = Some((message.into(), std::time::Instant::now()));
    }

    pub(crate) fn set_auth_error(&mut self, message: impl Into<String>) {
        self.auth_error = Some(message.into());
    }

    pub(crate) fn save_comment_author_setting(&mut self) {
        let author = self.comment_author.trim().to_owned();
        if !author.is_empty() {
            match self.comment_author_available(&author) {
                Ok(true) => {}
                Ok(false) => {
                    self.set_message(tr(DUPLICATE_COMMENT_AUTHOR_ERROR));
                    return;
                }
                Err(error) => {
                    self.set_message(format!(
                        "{}: {error}",
                        tr("Не удалось проверить имя автора")
                    ));
                    return;
                }
            }
        }
        match save_comment_author_db(&self.state.inner.database, &self.comment_author) {
            Ok(()) => {
                self.comment_author = self.comment_author.trim().to_owned();
                self.saved_comment_author = self.comment_author.clone();
            }
            Err(error) => self.set_message(format!(
                "{}: {error}",
                tr("Не удалось сохранить имя автора")
            )),
        }
    }

    fn comment_author_available(&self, author: &str) -> Result<bool, String> {
        let Some(project_id) = self.selected_project.as_deref() else {
            return Ok(true);
        };
        let authors = if let Some(remote) = self.remote.clone() {
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .get(format!(
                        "{}/api/projects/{project_id}/comment-authors",
                        remote.base_url
                    ))
                    .bearer_auth(remote.token)
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Vec<CommentAuthor>>()
                    .await
                    .map_err(|error| error.to_string())
            })?
        } else {
            load_project_comment_authors_db(&self.state.inner.database, project_id)?
        };
        let normalized_author = normalize_comment_author(author);
        Ok(authors.iter().all(|existing| {
            existing.author_id == self.comment_author_id
                || normalize_comment_author(&existing.name) != normalized_author
        }))
    }

    pub(crate) fn open_comment_dialog(&mut self, sticker_id: String, title: String) {
        self.comment_draft.clear();
        self.comment_dialog_sticker = Some((sticker_id.clone(), title));
        self.comment_read_errors.remove(&sticker_id);
        let cached_comments = self.comment_preview_cache.get(&sticker_id).cloned();
        if let Some(comments) = cached_comments.as_ref() {
            self.note_comments = comments.clone();
            self.comments_loading = false;
        } else {
            self.note_comments.clear();
            self.comments_loading = true;
        }
        self.comment_refreshed_at = Some(std::time::Instant::now());
        let watch_result = self
            .comment_watch
            .lock()
            .map(|mut watched| *watched = Some(sticker_id.clone()))
            .map_err(|error| error.to_string());
        if let Err(error) = watch_result {
            self.comments_loading = false;
            self.set_message(format!("{}: {error}", tr("Не удалось открыть обсуждение")));
            return;
        }

        if let Some(comments) = cached_comments {
            self.mark_note_comments_read(&sticker_id, &comments);
        }
        if self.comments_loading {
            self.comment_preview_errors.remove(&sticker_id);
            self.comment_preview_refreshed_at.remove(&sticker_id);
            self.load_comment_preview(sticker_id);
        }
    }

    pub(crate) fn unread_comment_count(&mut self, sticker_id: &str) -> Option<usize> {
        let comments = self.comment_preview_cache.get(sticker_id)?.clone();
        let read_comment_ids = self.load_comment_read_ids(sticker_id)?;
        Some(unread_note_comment_count(
            &comments,
            &self.comment_author_id,
            &read_comment_ids,
        ))
    }

    fn load_comment_read_ids(&mut self, sticker_id: &str) -> Option<HashSet<String>> {
        if let Some(read_ids) = self.comment_read_cache.get(sticker_id) {
            return Some(read_ids.clone());
        }
        if self.comment_read_errors.contains_key(sticker_id) {
            return None;
        }
        match load_comment_read_ids_db(
            &self.state.inner.database,
            &self.comment_author_id,
            sticker_id,
        ) {
            Ok(read_ids) => {
                self.comment_read_cache
                    .insert(sticker_id.to_owned(), read_ids.clone());
                Some(read_ids)
            }
            Err(error) => {
                self.comment_read_errors
                    .insert(sticker_id.to_owned(), error.clone());
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось загрузить состояние комментариев")
                ));
                None
            }
        }
    }

    fn mark_note_comments_read(&mut self, sticker_id: &str, comments: &[NoteComment]) {
        let comment_ids = comments
            .iter()
            .map(|comment| comment.id.clone())
            .collect::<Vec<_>>();
        if comment_ids.is_empty() {
            return;
        }
        match mark_note_comments_read_db(
            &self.state.inner.database,
            &self.comment_author_id,
            sticker_id,
            &comment_ids,
        ) {
            Ok(()) => {
                if let Some(read_ids) = self.comment_read_cache.get_mut(sticker_id) {
                    read_ids.extend(comment_ids);
                }
                self.comment_read_errors.remove(sticker_id);
            }
            Err(error) => {
                self.comment_read_errors
                    .insert(sticker_id.to_owned(), error.clone());
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось сохранить состояние комментариев")
                ));
            }
        }
    }

    pub(crate) fn load_comment_preview(&mut self, sticker_id: String) {
        let fresh = self
            .comment_preview_refreshed_at
            .get(&sticker_id)
            .is_some_and(|refreshed| refreshed.elapsed() < std::time::Duration::from_secs(2));
        if self.comment_preview_loading.contains(&sticker_id)
            || fresh
            || (self.comment_preview_errors.contains_key(&sticker_id)
                && !self.comment_preview_cache.contains_key(&sticker_id))
        {
            return;
        }
        self.comment_preview_loading.insert(sticker_id.clone());
        if let Some(remote) = self.remote.clone() {
            let tx = self.ui_events_tx.clone();
            let ctx = self.egui_ctx.clone().unwrap_or_default();
            self.runtime.spawn(async move {
                let result = match reqwest::Client::new()
                    .get(format!(
                        "{}/api/stickers/{sticker_id}/comments",
                        remote.base_url
                    ))
                    .bearer_auth(remote.token)
                    .send()
                    .await
                {
                    Ok(response) => match response.error_for_status() {
                        Ok(response) => response
                            .json::<Vec<NoteComment>>()
                            .await
                            .map_err(|error| error.to_string()),
                        Err(error) => Err(error.to_string()),
                    },
                    Err(error) => Err(error.to_string()),
                };
                let _ = tx.send(UiEvent::CommentsLoaded { sticker_id, result });
                ctx.request_repaint();
            });
        } else {
            match load_note_comments_db(&self.state.inner.database, &sticker_id) {
                Ok(comments) => {
                    let discussion_open = self
                        .comment_dialog_sticker
                        .as_ref()
                        .is_some_and(|(active_id, _)| active_id == &sticker_id);
                    if discussion_open {
                        self.note_comments = comments.clone();
                        self.comments_loading = false;
                    }
                    self.comment_preview_cache
                        .insert(sticker_id.clone(), comments.clone());
                    self.comment_preview_refreshed_at
                        .insert(sticker_id.clone(), std::time::Instant::now());
                    self.comment_preview_loading.remove(&sticker_id);
                    if discussion_open {
                        self.mark_note_comments_read(&sticker_id, &comments);
                    }
                }
                Err(error) => {
                    self.comment_preview_loading.remove(&sticker_id);
                    self.comment_preview_refreshed_at
                        .insert(sticker_id.clone(), std::time::Instant::now());
                    self.comment_preview_errors
                        .insert(sticker_id.clone(), error.clone());
                    if self
                        .comment_dialog_sticker
                        .as_ref()
                        .is_some_and(|(active_id, _)| active_id == &sticker_id)
                    {
                        self.comments_loading = false;
                    }
                    self.set_message(format!(
                        "{}: {error}",
                        tr("Не удалось загрузить обсуждение")
                    ));
                }
            }
        }
    }

    pub(crate) fn close_comment_dialog(&mut self) {
        self.comment_dialog_sticker = None;
        self.note_comments.clear();
        self.comments_loading = false;
        self.comment_submit_pending = false;
        self.comment_refreshed_at = None;
        let watch_error = self
            .comment_watch
            .lock()
            .map(|mut watched| *watched = None)
            .err()
            .map(|error| error.to_string());
        if let Some(error) = watch_error {
            self.set_message(format!("{}: {error}", tr("Не удалось закрыть обсуждение")));
        }
    }

    fn submit_note_comment(&mut self) {
        let Some((sticker_id, _)) = self.comment_dialog_sticker.clone() else {
            return;
        };
        let author = self.comment_author.trim().to_owned();
        let body = self.comment_draft.trim().to_owned();
        if author.is_empty() {
            self.set_message(tr("Укажи имя автора в настройках."));
            return;
        }
        if body.is_empty() || body.chars().count() > 4_000 {
            self.set_message(tr(
                "Комментарий не должен быть пустым или длиннее 4000 символов.",
            ));
            return;
        }
        match self.comment_author_available(&author) {
            Ok(true) => {}
            Ok(false) => {
                self.set_message(tr(DUPLICATE_COMMENT_AUTHOR_ERROR));
                return;
            }
            Err(error) => {
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось проверить имя автора")
                ));
                return;
            }
        }
        if let Some(remote) = self.remote.clone() {
            self.comment_submit_pending = true;
            let tx = self.ui_events_tx.clone();
            let ctx = self.egui_ctx.clone().unwrap_or_default();
            let author_id = self.comment_author_id.clone();
            self.runtime.spawn(async move {
                let result = match reqwest::Client::new()
                    .post(format!(
                        "{}/api/stickers/{sticker_id}/comments",
                        remote.base_url
                    ))
                    .bearer_auth(remote.token)
                    .json(&NoteCommentInput {
                        author_id,
                        author,
                        body,
                    })
                    .send()
                    .await
                {
                    Ok(response) if response.status().is_success() => response
                        .json::<NoteComment>()
                        .await
                        .map_err(|error| error.to_string()),
                    Ok(response) => {
                        let status = response.status();
                        match response.text().await {
                            Ok(message) if !message.trim().is_empty() => Err(message),
                            Ok(_) => Err(status.to_string()),
                            Err(error) => Err(format!("{status}: {error}")),
                        }
                    }
                    Err(error) => Err(error.to_string()),
                };
                let _ = tx.send(UiEvent::CommentAdded { sticker_id, result });
                ctx.request_repaint();
            });
        } else {
            match add_note_comment_db(
                &self.state.inner.database,
                &sticker_id,
                &self.comment_author_id,
                &author,
                &body,
            ) {
                Ok(comment) => {
                    self.note_comments.push(comment.clone());
                    let preview = self
                        .comment_preview_cache
                        .entry(sticker_id.clone())
                        .or_default();
                    if !preview.iter().any(|existing| existing.id == comment.id) {
                        preview.push(comment);
                    }
                    self.comment_preview_refreshed_at
                        .insert(sticker_id.clone(), std::time::Instant::now());
                    self.comment_draft.clear();
                    self.comment_refreshed_at = Some(std::time::Instant::now());
                }
                Err(error) => self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось отправить комментарий")
                )),
            }
        }
    }

    fn draw_comment_dialog(&mut self, ctx: &egui::Context) {
        let Some((sticker_id, title)) = self.comment_dialog_sticker.clone() else {
            return;
        };
        if self.remote.is_none()
            && self
                .comment_refreshed_at
                .is_some_and(|last| last.elapsed() >= std::time::Duration::from_secs(2))
        {
            match load_note_comments_db(&self.state.inner.database, &sticker_id) {
                Ok(comments) => {
                    self.note_comments = comments.clone();
                    self.comment_preview_cache
                        .insert(sticker_id.clone(), comments);
                    self.comment_preview_refreshed_at
                        .insert(sticker_id.clone(), std::time::Instant::now());
                }
                Err(error) => {
                    self.set_message(format!("{}: {error}", tr("Не удалось обновить обсуждение")))
                }
            }
            self.comment_refreshed_at = Some(std::time::Instant::now());
        }
        if self.remote.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        let mut open = true;
        let mut submit = false;
        let terminal = ui_style() == UiStyle::Terminal;
        let window_title = format!("{} · {title}", tr("Обсуждение"));
        egui::Window::new(ui_window_title(&window_title))
            .default_width(420.0)
            .resizable(true)
            .open(&mut open)
            .frame(ui_dialog_frame(
                ui_surface(),
                if terminal { 12 } else { 18 },
            ))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(300.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.comments_loading {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(tr("Загружаем обсуждение…"));
                            });
                        } else if self.note_comments.is_empty() {
                            ui.label(tr("Пока нет комментариев."));
                        } else {
                            for comment in &self.note_comments {
                                let terminal = ui_style() == UiStyle::Terminal;
                                egui::Frame::new()
                                    .fill(if terminal {
                                        ui_surface()
                                    } else {
                                        ui_surface_container()
                                    })
                                    .stroke(if terminal {
                                        egui::Stroke::new(1.0, ui_outline_variant())
                                    } else {
                                        egui::Stroke::NONE
                                    })
                                    .corner_radius(egui::CornerRadius::same(if terminal {
                                        0
                                    } else {
                                        ui_corner_radius()
                                    }))
                                    .inner_margin(egui::Margin::same(10))
                                    .show(ui, |ui| {
                                        let elapsed = now().saturating_sub(comment.created_at);
                                        let timestamp = if elapsed < 60 {
                                            tr("Только что").to_owned()
                                        } else if elapsed < 3_600 {
                                            format!("{} {}", elapsed / 60, tr("мин. назад"))
                                        } else if elapsed < 86_400 {
                                            format!("{} {}", elapsed / 3_600, tr("ч. назад"))
                                        } else {
                                            format!("{} {}", elapsed / 86_400, tr("дн. назад"))
                                        };
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new(&comment.author)
                                                    .text_style(ui_text_style("TitleSmall"))
                                                    .color(ui_on_surface()),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        egui::RichText::new(timestamp)
                                                            .small()
                                                            .color(ui_on_surface_variant()),
                                                    );
                                                },
                                            );
                                        });
                                        ui.label(
                                            egui::RichText::new(&comment.body)
                                                .color(ui_on_surface()),
                                        );
                                    });
                                ui.add_space(6.0);
                            }
                        }
                    });
                ui.separator();
                ui.add_sized(
                    [ui.available_width(), 88.0],
                    egui::TextEdit::multiline(&mut self.comment_draft)
                        .hint_text(tr("Написать комментарий…"))
                        .desired_rows(3)
                        .char_limit(4_000),
                );
                if self.comment_author.trim().is_empty() {
                    ui.label(
                        egui::RichText::new(tr("Укажи имя автора в настройках."))
                            .small()
                            .color(ui_error()),
                    );
                }
                ui.horizontal(|ui| {
                    ui.label(format!("{}: {}", tr("Автор"), self.comment_author));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        submit = ui
                            .add_enabled(
                                !self.comment_submit_pending
                                    && !self.comments_loading
                                    && !self.comment_author.trim().is_empty(),
                                ui_filled_button(tr("Комментировать")),
                            )
                            .clicked();
                    });
                });
            });
        if submit {
            self.submit_note_comment();
        }
        if !open {
            self.close_comment_dialog();
        }
    }

    pub(crate) fn authenticate(&mut self) {
        let Some(project_id) = self.pending_project_id.clone() else {
            self.set_auth_error(tr("Сначала выбери проект."));
            return;
        };
        if !self.projects.iter().any(|project| project.id == project_id) {
            self.pending_project_id = None;
            self.authenticated = true;
            self.set_message(tr("Выбранный проект больше недоступен."));
            return;
        }
        if self.password.trim().len() < 8 {
            self.set_auth_error(tr("Пароль должен содержать не менее 8 символов."));
            return;
        }
        let hash_result = self
            .state
            .inner
            .password_hash
            .read()
            .map(|hash| hash.clone())
            .map_err(|_| ());
        let existing_hash = match hash_result {
            Ok(hash) => hash,
            Err(_) => {
                self.set_auth_error(tr("Не удалось проверить пароль проектов."));
                return;
            }
        };
        let is_new_password = existing_hash.is_none();
        let password_hash = if let Some(hash) = existing_hash {
            let parsed = match PasswordHash::new(&hash) {
                Ok(hash) => hash,
                Err(_) => {
                    self.set_auth_error(tr("Не удалось проверить пароль проектов."));
                    return;
                }
            };
            if Argon2::default()
                .verify_password(self.password.as_bytes(), &parsed)
                .is_err()
            {
                self.set_auth_error(tr("Неверный пароль."));
                return;
            }
            hash
        } else {
            let salt = SaltString::generate(&mut OsRng);
            match Argon2::default().hash_password(self.password.as_bytes(), &salt) {
                Ok(hash) => hash.to_string(),
                Err(_) => {
                    self.set_auth_error(tr("Не удалось создать защищённый пароль."));
                    return;
                }
            }
        };
        if is_new_password
            && let Err(error) =
                save_local_password_hash_db(&self.state.inner.database, &password_hash)
        {
            self.set_auth_error(format!(
                "{}: {error}",
                tr("Не удалось сохранить пароль локальных проектов")
            ));
            return;
        }
        let write_result = self
            .state
            .inner
            .password_hash
            .write()
            .map(|mut hash| *hash = Some(password_hash))
            .map_err(|_| ());
        if write_result.is_err() {
            self.set_auth_error(tr("Не удалось открыть проект."));
            return;
        }
        let password_dot_count = self.password.chars().count();
        self.session_project_password = Some(self.password.clone());
        self.password.clear();
        self.auth_error = None;
        self.authenticated = true;
        self.pending_project_id = None;
        self.login_password_dot_count = password_dot_count;
        self.login_transition_started_at = Some(std::time::Instant::now());
        self.open_project_now(project_id);
    }

    pub(crate) fn load_selected_project(&mut self) -> Result<(), String> {
        self.sticker_textures.clear();
        let Some(project_id) = self.selected_project.clone() else {
            self.stickers.clear();
            self.strokes.clear();
            self.connections.clear();
            if self.loading_project {
                self.loading = None;
            }
            self.loading_project = false;
            return Ok(());
        };
        if self.remote.is_some() {
            self.load_remote_project(project_id);
        } else {
            self.load_local_project_async(project_id);
        }
        Ok(())
    }

    pub(crate) fn select_project(&mut self, project_id: String) {
        if self.remote.is_some() {
            self.open_project_now(project_id);
            return;
        }
        if self.selected_project.as_deref() == Some(project_id.as_str())
            && self.workspace_view == WorkspaceView::Board
        {
            return;
        }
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
            if shared_project_id.as_deref() == Some(project_id.as_str()) {
                self.begin_project_entry(project_id);
            } else {
                self.set_message(tr(
                    "Остановите общий доступ, прежде чем открывать другую доску.",
                ));
            }
            return;
        }
        self.begin_project_entry(project_id);
    }

    pub(crate) fn begin_project_entry(&mut self, project_id: String) {
        if !self.projects.iter().any(|project| project.id == project_id) {
            self.set_message(tr("Выбранный проект больше недоступен."));
            return;
        }
        self.pending_project_id = Some(project_id);
        self.password = self.session_project_password.clone().unwrap_or_default();
        self.auth_error = None;
        self.login_transition_started_at = None;
        self.authenticated = false;
        self.entry_screen = EntryScreen::Projects;
    }

    pub(crate) fn open_project_now(&mut self, project_id: String) {
        let project_changed = self.selected_project.as_deref() != Some(project_id.as_str());
        let project_needs_loading = project_changed || self.workspace_view != WorkspaceView::Board;
        self.close_comment_dialog();
        if project_changed {
            self.undo_stack.clear();
            self.redo_stack.clear();
            self.selected_stickers.clear();
            if self.remote.is_none()
                && let Err(error) =
                    update_project_opened_db(&self.state.inner.database, &project_id, now())
            {
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось сохранить время открытия доски")
                ));
            }
        }
        self.selected_project = Some(project_id.clone());
        self.workspace_view = WorkspaceView::Board;
        self.view_offset = egui::Vec2::ZERO;
        self.pan_velocity = egui::Vec2::ZERO;
        self.zoom_anchor = None;
        self.eraser_mode = false;
        self.drawing_mode = false;
        self.drawing_sticker = None;
        if self.remote.is_none() {
            self.local_project_id = self.selected_project.clone();
        }
        if project_needs_loading && let Err(error) = self.load_selected_project() {
            self.set_message(format!("{}: {error}", tr("Не удалось открыть проект")));
        }
        if project_needs_loading && self.remote.is_some() {
            self.start_remote_websocket();
        }
        self.project_summaries_dirty = true;
    }

    pub(crate) fn open_room_creator_for_project(
        &mut self,
        project_id: Option<String>,
        share_after_setup: bool,
    ) {
        if self.remote.is_some() || self.lan_address.is_some() {
            return;
        }
        self.room_project_id = project_id.clone();
        self.room_name = project_id
            .as_ref()
            .and_then(|id| self.projects.iter().find(|project| &project.id == id))
            .map(|project| project.name.clone())
            .unwrap_or_default();
        self.room_password.clear();
        self.share_after_room_setup = share_after_setup;
        self.show_room_creator = true;
    }

    pub(crate) fn load_remote_project(&mut self, project_id: String) {
        let Some(remote) = self.remote.clone() else {
            return;
        };
        self.loading_project = false;
        self.loading = Some(tr("Загружаем проект…").to_owned());
        self.stickers.clear();
        self.strokes.clear();
        self.connections.clear();
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.runtime.spawn(async move {
            let result = fetch_remote_project(remote, project_id.clone()).await;
            let _ = tx.send(UiEvent::ProjectLoaded { project_id, result });
            ctx.request_repaint();
        });
    }

    fn load_local_project_async(&mut self, project_id: String) {
        self.loading_project = true;
        self.loading = Some(tr("Загружаем проект…").to_owned());
        self.sticker_textures.clear();
        self.stickers.clear();
        self.strokes.clear();
        self.connections.clear();
        self.local_stickers.clear();
        let database = self.state.inner.database.clone();
        let load_project_id = project_id.clone();
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(move || {
                let stickers = load_stickers_db(&database, &load_project_id)?;
                let drawing = load_drawing_data_db(&database, &load_project_id)?;
                Ok::<_, String>((stickers, drawing))
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result);
            let _ = tx.send(UiEvent::LocalProjectLoaded { project_id, result });
            ctx.request_repaint();
        });
    }

    pub(crate) fn save_sticker(&mut self, sticker: &Sticker) {
        let result = if let Some(remote) = self.remote.clone() {
            let sticker = sticker.clone();
            self.runtime.block_on(async move {
                let client = reqwest::Client::new();
                client
                    .put(format!("{}/api/stickers/{}", remote.base_url, sticker.id))
                    .bearer_auth(remote.token)
                    .json(&StickerInput::from(&sticker))
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
        } else {
            let saved = save_sticker_db(&self.state.inner.database, sticker);
            if saved.is_ok() {
                broadcast(&self.state, &sticker.project_id);
            }
            saved
        };
        match result {
            Ok(()) => {}
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось сохранить стикер")))
            }
        }
    }

    pub(crate) fn move_text_between_stickers(
        &mut self,
        source_id: &str,
        start: usize,
        end: usize,
        target_id: &str,
        position: [f32; 2],
    ) {
        let Some(source_index) = self
            .stickers
            .iter()
            .position(|sticker| sticker.id == source_id)
        else {
            return;
        };
        let Some(target_index) = self
            .stickers
            .iter()
            .position(|sticker| sticker.id == target_id)
        else {
            return;
        };

        let mut source = self.stickers[source_index].clone();
        let Some((text, styles)) =
            extract_text_range(&mut source.body, &mut source.text_styles, start, end)
        else {
            return;
        };
        let mut target_sticker = if source_index == target_index {
            source.clone()
        } else {
            self.stickers[target_index].clone()
        };
        target_sticker.positioned_text.push(StickerTextBlock {
            text,
            styles,
            x: position[0].clamp(0.0, 1.0),
            y: position[1].clamp(0.0, 1.0),
        });

        self.push_undo_snapshot();
        source.updated_at = now();
        target_sticker.updated_at = now();
        if source_index == target_index {
            self.stickers[source_index] = target_sticker.clone();
        } else {
            self.stickers[source_index] = source.clone();
            self.stickers[target_index] = target_sticker.clone();
        }
        self.pending_edits.remove(source_id);
        self.pending_edits.remove(target_id);
        self.text_selections.insert(source_id.to_owned(), (0, 0));
        if source_index != target_index {
            self.save_sticker(&source);
        }
        self.save_sticker(&target_sticker);
        self.record_history(if source_index == target_index {
            tr("Перемещён фрагмент текста")
        } else {
            tr("Перемещён текст между заметками")
        });
    }

    pub(crate) fn board_snapshot(&self) -> Option<BoardSnapshot> {
        Some(BoardSnapshot {
            project_id: self.selected_project.clone()?,
            stickers: self.stickers.clone(),
            drawing: DrawingData {
                strokes: self.strokes.clone(),
                connections: self.connections.clone(),
            },
        })
    }

    pub(crate) fn push_undo_snapshot(&mut self) {
        const MAX_UNDO_BYTES: usize = 64 * 1024 * 1024;
        self.redo_stack.clear();
        let snapshot_size = self.estimated_snapshot_bytes();
        if snapshot_size > MAX_UNDO_BYTES {
            self.undo_stack.clear();
            self.set_message(tr("Доска слишком велика для безопасной истории отмены."));
            return;
        }
        if let Some(snapshot) = self.board_snapshot() {
            self.undo_stack.push(snapshot);
            trim_snapshot_stack(&mut self.undo_stack);
        }
    }

    pub(crate) fn estimated_snapshot_bytes(&self) -> usize {
        self.stickers
            .iter()
            .map(|sticker| {
                sticker.title.len()
                    + sticker.body.len()
                    + sticker.group_name.len()
                    + sticker.image_data.as_ref().map_or(0, String::len)
                    + sticker
                        .strokes
                        .iter()
                        .map(|stroke| stroke.len() * std::mem::size_of::<[f32; 2]>())
                        .sum::<usize>()
            })
            .sum::<usize>()
            + self
                .strokes
                .iter()
                .map(|stroke| stroke.len() * std::mem::size_of::<[f32; 2]>())
                .sum::<usize>()
            + self.connections.len() * std::mem::size_of::<BoardConnection>()
    }

    pub(crate) fn restore_board_snapshot(&mut self, snapshot: BoardSnapshot) -> Result<(), String> {
        if self.selected_project.as_deref() != Some(&snapshot.project_id) {
            return Err(tr("История относится к другому проекту.").to_owned());
        }
        let current_stickers = self.stickers.clone();
        let drawing = snapshot.drawing.clone();
        if let Some(remote) = self.remote.clone() {
            let project_id = snapshot.project_id.clone();
            let target_stickers = snapshot.stickers.clone();
            self.runtime.block_on(async move {
                let client = reqwest::Client::new();
                for current in &current_stickers {
                    if !target_stickers.iter().any(|target| target.id == current.id) {
                        client
                            .delete(format!("{}/api/stickers/{}", remote.base_url, current.id))
                            .bearer_auth(&remote.token)
                            .send()
                            .await
                            .map_err(|error| error.to_string())?
                            .error_for_status()
                            .map_err(|error| error.to_string())?;
                    }
                }
                for target in &target_stickers {
                    let exists = current_stickers
                        .iter()
                        .any(|current| current.id == target.id);
                    let request = if exists {
                        client
                            .put(format!("{}/api/stickers/{}", remote.base_url, target.id))
                            .json(&StickerInput::from(target))
                    } else {
                        client
                            .post(format!("{}/api/stickers", remote.base_url))
                            .json(&StickerInput::from(target))
                    };
                    request
                        .bearer_auth(&remote.token)
                        .send()
                        .await
                        .map_err(|error| error.to_string())?
                        .error_for_status()
                        .map_err(|error| error.to_string())?;
                }
                let image_data =
                    serde_json::to_string(&drawing).map_err(|error| error.to_string())?;
                client
                    .put(format!(
                        "{}/api/projects/{project_id}/drawing",
                        remote.base_url
                    ))
                    .bearer_auth(&remote.token)
                    .json(&DrawingInput { image_data })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?;
                Ok::<(), String>(())
            })?;
        } else {
            restore_board_db(
                &self.state.inner.database,
                &snapshot.project_id,
                &snapshot.stickers,
                &snapshot.drawing,
            )?;
            broadcast(&self.state, &snapshot.project_id);
        }
        self.stickers = snapshot.stickers;
        self.strokes = snapshot.drawing.strokes;
        self.connections = snapshot.drawing.connections;
        if self.remote.is_none() {
            self.local_stickers = self.stickers.clone();
        }
        self.selected_stickers.clear();
        self.sticker_textures.clear();
        self.project_summaries_dirty = true;
        Ok(())
    }

    pub(crate) fn undo(&mut self) {
        let Some(snapshot) = self.undo_stack.pop() else {
            self.set_message(tr("Нет действий для отмены."));
            return;
        };
        let Some(current) = self.board_snapshot() else {
            self.undo_stack.push(snapshot);
            return;
        };
        match self.restore_board_snapshot(snapshot.clone()) {
            Ok(()) => {
                self.redo_stack.push(current);
                trim_snapshot_stack(&mut self.redo_stack);
                self.record_history(tr("Отменено действие"));
            }
            Err(error) => {
                self.undo_stack.push(snapshot);
                self.set_message(format!("{}: {error}", tr("Не удалось отменить действие")));
            }
        }
    }

    pub(crate) fn redo(&mut self) {
        let Some(snapshot) = self.redo_stack.pop() else {
            self.set_message(tr("Нет действий для повтора."));
            return;
        };
        let Some(current) = self.board_snapshot() else {
            self.redo_stack.push(snapshot);
            return;
        };
        match self.restore_board_snapshot(snapshot.clone()) {
            Ok(()) => {
                self.undo_stack.push(current);
                trim_snapshot_stack(&mut self.undo_stack);
                self.record_history(tr("Повторено действие"));
            }
            Err(error) => {
                self.redo_stack.push(snapshot);
                self.set_message(format!("{}: {error}", tr("Не удалось повторить действие")));
            }
        }
    }

    pub(crate) fn copy_selected_stickers(&mut self) {
        let stickers: Vec<_> = self
            .stickers
            .iter()
            .filter(|sticker| self.selected_stickers.contains(&sticker.id))
            .cloned()
            .collect();
        if stickers.is_empty() {
            self.set_message(tr("Сначала выбери заметки для копирования."));
            return;
        }
        let ids: HashSet<_> = stickers.iter().map(|sticker| sticker.id.clone()).collect();
        self.clipboard = BoardClipboard {
            stickers,
            connections: self
                .connections
                .iter()
                .filter(|connection| {
                    ids.contains(connection.from_sticker.as_str())
                        && ids.contains(connection.to_sticker.as_str())
                })
                .cloned()
                .collect(),
        };
        self.set_message(format!(
            "{}: {}",
            tr("Скопировано заметок"),
            self.clipboard.stickers.len()
        ));
    }

    pub(crate) fn toggle_selected_lock(&mut self) {
        let selected: Vec<_> = self
            .stickers
            .iter()
            .filter(|sticker| self.selected_stickers.contains(&sticker.id))
            .cloned()
            .collect();
        if selected.is_empty() {
            self.set_message(tr("Сначала выбери заметки для закрепления."));
            return;
        }
        let lock = selected.iter().any(|sticker| !sticker.locked);
        self.push_undo_snapshot();
        for mut sticker in selected {
            sticker.locked = lock;
            sticker.updated_at = now();
            if let Some(current) = self
                .stickers
                .iter_mut()
                .find(|current| current.id == sticker.id)
            {
                *current = sticker.clone();
            }
            self.save_sticker(&sticker);
        }
        self.record_history(if lock {
            tr("Закреплены заметки")
        } else {
            tr("Откреплены заметки")
        });
    }

    pub(crate) fn paste_stickers(&mut self) {
        if self.clipboard.stickers.is_empty() {
            self.set_message(tr("Буфер обмена заметок пуст."));
            return;
        }
        let Some(project_id) = self.selected_project.clone() else {
            return;
        };
        self.push_undo_snapshot();
        let id_map: HashMap<_, _> = self
            .clipboard
            .stickers
            .iter()
            .map(|sticker| (sticker.id.clone(), Uuid::new_v4().to_string()))
            .collect();
        let pasted: Vec<_> = self
            .clipboard
            .stickers
            .iter()
            .filter_map(|sticker| {
                let mut copy = sticker.clone();
                copy.id = id_map.get(&sticker.id)?.clone();
                copy.project_id = project_id.clone();
                copy.x += 28.0;
                copy.y += 28.0;
                copy.updated_at = now();
                Some(copy)
            })
            .collect();
        let mut connections = self.connections.clone();
        for connection in &self.clipboard.connections {
            if let (Some(from_sticker), Some(to_sticker)) = (
                id_map.get(&connection.from_sticker),
                id_map.get(&connection.to_sticker),
            ) {
                connections.push(BoardConnection {
                    from_sticker: from_sticker.clone(),
                    to_sticker: to_sticker.clone(),
                });
            }
        }
        let mut target_stickers = self.stickers.clone();
        target_stickers.extend(pasted.clone());
        let drawing = DrawingData {
            strokes: self.strokes.clone(),
            connections,
        };
        let result = if let Some(remote) = self.remote.clone() {
            let pasted_stickers = pasted.clone();
            let project_id = project_id.clone();
            let remote_drawing = drawing.clone();
            self.runtime.block_on(async move {
                let client = reqwest::Client::new();
                let mut inserted = Vec::new();
                let mut failure = None;
                for sticker in &pasted_stickers {
                    let result = client
                        .post(format!("{}/api/stickers", remote.base_url))
                        .bearer_auth(&remote.token)
                        .json(&StickerInput::from(sticker))
                        .send()
                        .await
                        .map_err(|error| error.to_string())
                        .and_then(|response| {
                            response
                                .error_for_status()
                                .map(|_| ())
                                .map_err(|error| error.to_string())
                        });
                    match result {
                        Ok(()) => inserted.push(sticker.id.clone()),
                        Err(error) => {
                            failure = Some(error);
                            break;
                        }
                    }
                }
                if failure.is_none() {
                    let image_data = serde_json::to_string(&remote_drawing)
                        .map_err(|error| error.to_string())?;
                    if let Err(error) = client
                        .put(format!(
                            "{}/api/projects/{project_id}/drawing",
                            remote.base_url
                        ))
                        .bearer_auth(&remote.token)
                        .json(&DrawingInput { image_data })
                        .send()
                        .await
                        .map_err(|error| error.to_string())
                        .and_then(|response| {
                            response
                                .error_for_status()
                                .map(|_| ())
                                .map_err(|error| error.to_string())
                        })
                    {
                        failure = Some(error);
                    }
                }
                if let Some(error) = failure {
                    let mut rollback_error = None;
                    for id in inserted {
                        if let Err(rollback) = client
                            .delete(format!("{}/api/stickers/{id}", remote.base_url))
                            .bearer_auth(&remote.token)
                            .send()
                            .await
                            .map_err(|error| error.to_string())
                            .and_then(|response| {
                                response
                                    .error_for_status()
                                    .map(|_| ())
                                    .map_err(|error| error.to_string())
                            })
                        {
                            rollback_error = Some(rollback);
                        }
                    }
                    return Err(match rollback_error {
                        Some(rollback) => {
                            format!(
                                "{error}; {}: {rollback}",
                                tr("откат частичного действия также завершился ошибкой")
                            )
                        }
                        None => error,
                    });
                }
                Ok::<(), String>(())
            })
        } else {
            restore_board_db(
                &self.state.inner.database,
                &project_id,
                &target_stickers,
                &drawing,
            )
            .map(|()| broadcast(&self.state, &project_id))
        };
        if let Err(error) = result {
            self.undo_stack.pop();
            self.set_message(format!("{}: {error}", tr("Не удалось вставить заметки")));
            return;
        }
        self.stickers = target_stickers;
        self.connections = drawing.connections;
        if self.remote.is_none() {
            self.local_stickers = self.stickers.clone();
        }
        self.selected_stickers = pasted.iter().map(|sticker| sticker.id.clone()).collect();
        self.project_summaries_dirty = true;
        self.record_history(tr("Вставлены заметки"));
    }

    pub(crate) fn start_board_export(&mut self, path: PathBuf, selection_only: bool) {
        if selection_only && self.selected_stickers.is_empty() {
            self.set_message(tr("Сначала выбери заметки для экспорта."));
            return;
        }
        self.export_restore_view = Some((self.zoom, self.view_offset));
        self.export_selection_only = selection_only;
        self.export_screenshot_requested = false;
        self.export_path = Some(path);
    }

    pub(crate) fn request_export_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.export_path.clone() else {
            return;
        };
        let sender = self.ui_events_tx.clone();
        let repaint = ctx.clone();
        ctx.request_screenshot(move |image| {
            let size = image.resolution();
            let pixels = image
                .pixels()
                .iter()
                .flat_map(|pixel| pixel.to_array())
                .collect();
            let result = image::RgbaImage::from_raw(size[0] as u32, size[1] as u32, pixels)
                .ok_or_else(|| tr("Размер изображения скриншота некорректен.").to_owned())
                .and_then(|image| {
                    image
                        .save_with_format(&path, image::ImageFormat::Png)
                        .map_err(|error| error.to_string())
                        .map(|()| path)
                });
            let _ = sender.send(UiEvent::ExportComplete(result));
            repaint.request_repaint();
        });
        self.export_screenshot_requested = true;
    }

    pub(crate) fn add_sticker(&mut self) {
        self.add_sticker_with_shape("square");
    }

    pub(crate) fn add_sticker_with_shape(&mut self, shape: &str) {
        let Some(project_id) = self.selected_project.clone() else {
            return;
        };
        let index = self.stickers.len();
        let columns = 3;
        let column = index % columns;
        let row = index / columns;
        let (_, color) = sticker_colors()[index % sticker_colors().len()];
        let (width, height) = if shape == "circle" {
            (240.0, 240.0)
        } else {
            (260.0, 280.0)
        };
        let sticker = Sticker {
            id: Uuid::new_v4().to_string(),
            project_id,
            title: String::new(),
            body: String::new(),
            color: color.to_owned(),
            shape: shape.to_owned(),
            x: self.view_offset.x as f64 + 40.0 + column as f64 * 292.0,
            y: self.view_offset.y as f64 + 38.0 + row as f64 * 310.0,
            width,
            height,
            group_name: String::new(),
            marker: default_sticker_marker(),
            marker_text: String::new(),
            marker_icon: default_sticker_marker_icon(),
            strokes: Vec::new(),
            text_styles: Vec::new(),
            positioned_text: Vec::new(),
            note_arrows: Vec::new(),
            image_data: None,
            locked: false,
            updated_at: now(),
        };
        self.persist_new_sticker(sticker, tr("Создан новый стикер"));
    }

    fn persist_new_sticker(&mut self, sticker: Sticker, history_action: &str) {
        let result = if let Some(remote) = self.remote.clone() {
            let new_sticker = sticker.clone();
            self.runtime.block_on(async move {
                let client = reqwest::Client::new();
                client
                    .post(format!("{}/api/stickers", remote.base_url))
                    .bearer_auth(remote.token)
                    .json(&StickerInput::from(&new_sticker))
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Sticker>()
                    .await
                    .map_err(|error| error.to_string())
            })
        } else {
            let saved = create_sticker_db(&self.state.inner.database, &sticker);
            if saved.is_ok() {
                broadcast(&self.state, &sticker.project_id);
            }
            saved.map(|_| sticker.clone())
        };
        match result {
            Ok(sticker) => {
                self.push_undo_snapshot();
                self.stickers.push(sticker.clone());
                self.sticker_appear_effect = Some((sticker.id.clone(), std::time::Instant::now()));
                if self.remote.is_none() {
                    self.local_stickers.push(sticker);
                }
                self.record_history(history_action);
            }
            Err(error) => self.set_message(format!("{}: {error}", tr("Не удалось создать стикер"))),
        }
    }

    pub(crate) fn sticker_texture(
        &mut self,
        ctx: &egui::Context,
        sticker: &Sticker,
    ) -> Result<Option<egui::TextureHandle>, String> {
        let Some(data) = sticker.image_data.as_ref() else {
            return Ok(None);
        };
        if let Some(texture) = self.sticker_textures.get(&sticker.id) {
            return texture.clone().map(Some);
        }
        let result = (|| {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .map_err(|error| error.to_string())?;
            let image = decode_sticker_image(&bytes)?;
            let rgba = image.to_rgba8();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize],
                rgba.as_raw(),
            );
            Ok(ctx.load_texture(
                format!("sticker-photo-{}", sticker.id),
                color_image,
                egui::TextureOptions::LINEAR,
            ))
        })();
        self.sticker_textures
            .insert(sticker.id.clone(), result.clone());
        result.map(Some)
    }

    pub(crate) fn add_sticker_photo(&mut self) {
        if self.selected_stickers.len() != 1 {
            self.set_message(tr("Выбери один стикер, чтобы добавить в него фото."));
            return;
        }
        let Some(id) = self.selected_stickers.iter().next().cloned() else {
            self.set_message(tr("Выбери один стикер, чтобы добавить в него фото."));
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                tr("Изображения"),
                &["png", "jpg", "jpeg", "webp", "bmp", "gif"],
            )
            .pick_file()
        else {
            return;
        };
        let result = (|| {
            let metadata = std::fs::metadata(&path).map_err(|error| error.to_string())?;
            if metadata.len() > 25 * 1024 * 1024 {
                return Err(tr("Размер исходного файла не должен превышать 25 МБ.").to_owned());
            }
            let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
            let image_data = encode_sticker_photo(&bytes)?;
            Ok::<_, String>(image_data)
        })();
        let image_data = match result {
            Ok(image_data) => image_data,
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось добавить фото")));
                return;
            }
        };
        let Some(index) = self.stickers.iter().position(|sticker| sticker.id == id) else {
            self.set_message(tr("Выбранный стикер больше не существует."));
            return;
        };
        self.push_undo_snapshot();
        let mut sticker = self.stickers[index].clone();
        sticker.image_data = Some(image_data);
        if matches!(sticker.shape.as_str(), "photo" | "photo-expanded") {
            sticker.shape = "rounded".to_owned();
        }
        sticker.updated_at = now();
        self.stickers[index] = sticker.clone();
        self.sticker_textures.remove(&id);
        self.save_sticker(&sticker);
        self.record_history(tr("Добавлено фото в стикер"));
    }

    pub(crate) fn remove_sticker_photo(&mut self, id: &str) {
        let Some(index) = self.stickers.iter().position(|sticker| sticker.id == id) else {
            return;
        };
        self.push_undo_snapshot();
        let mut sticker = self.stickers[index].clone();
        if sticker.image_data.take().is_none() {
            return;
        }
        if sticker.shape == "photo" || is_photo_expanded(&sticker.shape) {
            sticker.shape = photo_base_shape(&sticker.shape).to_owned();
        }
        sticker.updated_at = now();
        self.stickers[index] = sticker.clone();
        self.sticker_textures.remove(id);
        self.save_sticker(&sticker);
        self.record_history(tr("Удалено фото со стикера"));
    }

    pub(crate) fn delete_sticker(&mut self, id: &str) {
        let result = if let Some(remote) = self.remote.clone() {
            let url = format!("{}/api/stickers/{id}", remote.base_url);
            self.runtime.block_on(async move {
                reqwest::Client::new()
                    .delete(url)
                    .bearer_auth(remote.token)
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
        } else {
            let project_id = self
                .stickers
                .iter()
                .find(|sticker| sticker.id == id)
                .map(|sticker| sticker.project_id.clone());
            let deleted = delete_sticker_db(&self.state.inner.database, id);
            if deleted.is_ok()
                && let Some(project_id) = project_id
            {
                broadcast(&self.state, &project_id);
            }
            deleted
        };
        match result {
            Ok(()) => {
                if self
                    .comment_dialog_sticker
                    .as_ref()
                    .is_some_and(|(sticker_id, _)| sticker_id == id)
                {
                    self.close_comment_dialog();
                }
                self.comment_preview_cache.remove(id);
                self.comment_preview_errors.remove(id);
                self.comment_preview_loading.remove(id);
                self.comment_preview_refreshed_at.remove(id);
                self.comment_read_cache.remove(id);
                self.comment_read_errors.remove(id);
                self.push_undo_snapshot();
                self.stickers.retain(|sticker| sticker.id != id);
                self.selected_stickers.remove(id);
                self.sticker_textures.remove(id);
                let connection_count = self.connections.len();
                self.connections.retain(|connection| {
                    connection.from_sticker != id && connection.to_sticker != id
                });
                if self.connections.len() != connection_count {
                    self.save_drawing();
                }
                if self.drawing_sticker.as_deref() == Some(id) {
                    self.drawing_sticker = None;
                    self.current_sticker_stroke.clear();
                }
                self.record_history(tr("Удалён стикер"));
            }
            Err(error) => self.set_message(format!("{}: {error}", tr("Не удалось удалить стикер"))),
        }
    }

    pub(crate) fn save_drawing(&mut self) {
        let Some(project_id) = self.selected_project.clone() else {
            return;
        };
        let drawing = DrawingData {
            strokes: self.strokes.clone(),
            connections: self.connections.clone(),
        };
        let project_topic = project_id.clone();
        let result = if let Some(remote) = self.remote.clone() {
            let data = match serde_json::to_string(&drawing) {
                Ok(data) => data,
                Err(error) => {
                    self.set_message(format!("{}: {error}", tr("Не удалось подготовить рисунок")));
                    return;
                }
            };
            self.runtime.block_on(async move {
                let client = reqwest::Client::new();
                client
                    .put(format!(
                        "{}/api/projects/{project_id}/drawing",
                        remote.base_url
                    ))
                    .bearer_auth(remote.token)
                    .json(&DrawingInput { image_data: data })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            })
        } else {
            save_drawing_db(&self.state.inner.database, &project_id, &drawing)
        };
        match result {
            Ok(()) => {
                if self.remote.is_none() {
                    broadcast(&self.state, &project_topic);
                }
                self.record_history(tr("Изменён рисунок на стене"));
            }
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось сохранить рисунок")))
            }
        }
    }

    pub(crate) fn record_history(&mut self, action: &str) {
        self.history.insert(0, action.to_owned());
        self.history.truncate(50);
        self.project_summaries_dirty = true;
    }

    pub(crate) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (modifier, shift, undo, redo, copy, paste) = ctx.input(|input| {
            (
                input.modifiers.ctrl || input.modifiers.command,
                input.modifiers.shift,
                input.key_pressed(egui::Key::Z),
                input.key_pressed(egui::Key::Y),
                input.key_pressed(egui::Key::C),
                input.key_pressed(egui::Key::V),
            )
        });
        if !modifier {
            return;
        }
        if (undo && shift) || redo {
            self.redo();
        } else if undo {
            self.undo();
        } else if copy {
            self.copy_selected_stickers();
        } else if paste {
            self.paste_stickers();
        }
    }

    pub(crate) fn connect_to_peer(&mut self) {
        let Some(peer) = self.joining_peer.clone() else {
            return;
        };
        let address = if peer.address.contains(':') && !peer.address.starts_with('[') {
            format!("[{}]", peer.address)
        } else {
            peer.address.clone()
        };
        let base_url = format!("http://{address}:{}", peer.port);
        let password = self.peer_password.clone();
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.loading = Some(format!("{} {}…", tr("Подключаемся к"), peer.name));
        self.runtime.spawn(async move {
            let client = reqwest::Client::new();
            let result = async {
                let login = client
                    .post(format!("{base_url}/api/login"))
                    .json(&PasswordInput { password })
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<LoginResponse>()
                    .await
                    .map_err(|error| error.to_string())?;
                let projects = client
                    .get(format!("{base_url}/api/projects"))
                    .bearer_auth(&login.token)
                    .send()
                    .await
                    .map_err(|error| error.to_string())?
                    .error_for_status()
                    .map_err(|error| error.to_string())?
                    .json::<Vec<Project>>()
                    .await
                    .map_err(|error| error.to_string())?;
                Ok::<_, String>(RemoteWorkspace {
                    session: RemoteSession {
                        base_url,
                        token: login.token,
                    },
                    projects,
                })
            }
            .await;
            let _ = tx.send(UiEvent::Connected(result));
            ctx.request_repaint();
        });
    }

    pub(crate) fn prepare_manual_peer(&mut self) -> bool {
        let Some(address) = parse_peer_ipv4_address(&self.manual_peer_address) else {
            self.set_message(tr("Введи корректный IPv4-адрес."));
            return false;
        };
        self.joining_peer = Some(Peer {
            name: format!("Sticky · {address}"),
            address: address.to_string(),
            port: LAN_PORT,
        });
        self.peer_password.clear();
        true
    }

    pub(crate) fn start_remote_websocket(&mut self) {
        if let Some(task) = self.websocket_task.take() {
            task.abort();
        }
        let Some(remote) = self.remote.clone() else {
            return;
        };
        let Some(project_id) = self.selected_project.clone() else {
            return;
        };
        let tx = self.remote_updates_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        let comment_watch = self.comment_watch.clone();
        let handle = self.runtime.clone();
        self.websocket_task = Some(handle.spawn(async move {
            use futures_util::StreamExt;
            let ws_url = format!(
                "{}/ws?token={}",
                remote
                    .base_url
                    .replacen("http://", "ws://", 1)
                    .replacen("https://", "wss://", 1),
                remote.token
            );
            let Ok((mut socket, _)) = tokio_tungstenite::connect_async(ws_url).await else {
                return;
            };
            let client = reqwest::Client::new();
            while let Some(Ok(message)) = socket.next().await {
                let Some(topic) = message.to_text().ok() else {
                    continue;
                };
                if topic == "projects" {
                    if let Ok(response) = client
                        .get(format!("{}/api/projects", remote.base_url))
                        .bearer_auth(&remote.token)
                        .send()
                        .await
                        && let Ok(projects) = response.json::<Vec<Project>>().await
                    {
                        let _ = tx.send(RemoteUpdate::Projects(projects));
                        ctx.request_repaint();
                    }
                } else if topic == project_id || topic == "refresh" {
                    if let Ok(response) = client
                        .get(format!(
                            "{}/api/projects/{project_id}/stickers",
                            remote.base_url
                        ))
                        .bearer_auth(&remote.token)
                        .send()
                        .await
                        && let Ok(stickers) = response.json::<Vec<Sticker>>().await
                    {
                        let _ = tx.send(RemoteUpdate::Stickers(stickers));
                        ctx.request_repaint();
                    }
                    if let Ok(response) = client
                        .get(format!(
                            "{}/api/projects/{project_id}/drawing",
                            remote.base_url
                        ))
                        .bearer_auth(&remote.token)
                        .send()
                        .await
                        && let Ok(drawing) = response.json::<DrawingResponse>().await
                        && let Some(data) = drawing.image_data
                        && let Ok(drawing) = serde_json::from_str::<DrawingData>(&data)
                    {
                        let _ = tx.send(RemoteUpdate::Drawing(drawing));
                        ctx.request_repaint();
                    }
                    let watched_sticker = comment_watch.lock().ok().and_then(|watch| watch.clone());
                    if let Some(sticker_id) = watched_sticker
                        && let Ok(response) = client
                            .get(format!(
                                "{}/api/stickers/{sticker_id}/comments",
                                remote.base_url
                            ))
                            .bearer_auth(&remote.token)
                            .send()
                            .await
                        && let Ok(comments) = response.json::<Vec<NoteComment>>().await
                    {
                        let _ = tx.send(RemoteUpdate::Comments {
                            sticker_id,
                            comments,
                        });
                        ctx.request_repaint();
                    }
                }
            }
        }));
    }

    pub(crate) fn leave_remote(&mut self) {
        self.close_comment_dialog();
        if let Some(task) = self.websocket_task.take() {
            task.abort();
        }
        self.remote = None;
        self.projects = self.local_projects.clone();
        self.selected_project = self.local_project_id.clone();
        self.workspace_view = WorkspaceView::Projects;
        self.project_summaries_dirty = true;
        if let Err(error) = self.load_selected_project() {
            self.set_message(format!(
                "{}: {error}",
                tr("Не удалось вернуться к своим проектам")
            ));
        }
    }

    pub(crate) fn discover(&mut self) {
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.loading = Some(tr("Ищем Sticky в локальной сети…").to_owned());
        self.runtime.spawn(async move {
            let _ = tx.send(UiEvent::Peers(find_peers().await));
            ctx.request_repaint();
        });
    }

    pub(crate) fn create_room(&mut self) {
        let room_name = self.room_name.trim();
        if room_name.is_empty() || room_name.chars().count() > 60 {
            self.set_message(tr("Название комнаты должно быть от 1 до 60 символов."));
            return;
        }
        let password = self.room_password.as_str();
        if password.trim().len() < 8 {
            self.set_message(tr("Пароль комнаты должен содержать не менее 8 символов."));
            return;
        }
        let Some(project_id) = self.room_project_id.clone() else {
            self.set_message(tr("Сначала выбери проект для комнаты."));
            return;
        };
        if !self.projects.iter().any(|project| project.id == project_id) {
            self.set_message(tr("Выбранный проект больше недоступен."));
            return;
        }
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = match Argon2::default().hash_password(password.as_bytes(), &salt) {
            Ok(hash) => hash.to_string(),
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось защитить комнату")));
                return;
            }
        };
        let password_result = self
            .state
            .inner
            .room_password_hash
            .write()
            .map(|mut current| *current = Some(password_hash))
            .map_err(|error| error.to_string());
        if let Err(error) = password_result {
            self.set_message(format!("{}: {error}", tr("Не удалось защитить комнату")));
            return;
        }
        let room = SharedRoom {
            name: room_name.to_owned(),
            project_id: project_id.clone(),
        };
        let room_result = self
            .state
            .inner
            .shared_room
            .write()
            .map(|mut current| *current = Some(room))
            .map_err(|error| error.to_string());
        if let Err(error) = room_result {
            self.set_message(format!("{}: {error}", tr("Не удалось создать комнату")));
            return;
        }
        if self.share_after_room_setup {
            self.share_on_lan();
        } else {
            self.show_room_creator = false;
            self.room_password.clear();
            self.share_after_room_setup = false;
            self.begin_project_entry(project_id);
            self.set_message(tr(
                "Пароль комнаты создан. Задайте или введите пароль проектов для входа.",
            ));
        }
    }

    pub(crate) fn share_current_project(&mut self) {
        if self.workspace_view != WorkspaceView::Board {
            self.set_message(tr("Сначала откройте проект, чтобы поделиться им."));
            return;
        }
        if self.remote.is_some() || self.lan_address.is_some() {
            return;
        }
        let project_id = self
            .selected_project
            .clone()
            .or_else(|| self.projects.first().map(|project| project.id.clone()));
        let Some(project_id) = project_id else {
            self.set_message(tr("Сначала создайте проект, чтобы поделиться им."));
            return;
        };
        let room_matches_result = self
            .state
            .inner
            .shared_room
            .read()
            .map(|room| {
                room.as_ref()
                    .is_some_and(|room| room.project_id == project_id)
            })
            .map_err(|error| error.to_string());
        let room_matches = match room_matches_result {
            Ok(matches) => matches,
            Err(error) => {
                self.set_message(format!("{}: {error}", tr("Не удалось прочитать комнату")));
                return;
            }
        };
        let has_password_result = self
            .state
            .inner
            .room_password_hash
            .read()
            .map(|hash| hash.is_some())
            .map_err(|error| error.to_string());
        let has_password = match has_password_result {
            Ok(has_password) => has_password,
            Err(error) => {
                self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось проверить пароль комнаты")
                ));
                return;
            }
        };
        if room_matches && has_password {
            self.share_on_lan();
        } else {
            match self.prepare_shared_room_for_project(&project_id) {
                Ok(()) => self.share_on_lan(),
                Err(error) => self.set_message(format!(
                    "{}: {error}",
                    tr("Не удалось настроить общий доступ")
                )),
            }
        }
    }

    pub(crate) fn prepare_shared_room_for_project(&self, project_id: &str) -> Result<(), String> {
        let project = self
            .projects
            .iter()
            .find(|project| project.id == project_id)
            .ok_or_else(|| tr("Выбранный проект больше недоступен.").to_owned())?;
        let password_hash = self
            .state
            .inner
            .password_hash
            .read()
            .map_err(|error| error.to_string())?
            .clone()
            .ok_or_else(|| tr("Сначала задайте пароль при входе в локальный проект.").to_owned())?;
        let room = SharedRoom {
            name: project.name.clone(),
            project_id: project_id.to_owned(),
        };
        *self
            .state
            .inner
            .room_password_hash
            .write()
            .map_err(|error| error.to_string())? = Some(password_hash);
        *self
            .state
            .inner
            .shared_room
            .write()
            .map_err(|error| error.to_string())? = Some(room);
        Ok(())
    }

    pub(crate) fn share_on_lan(&mut self) {
        let state = self.state.clone();
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.loading = Some(tr("Включаем общий доступ…").to_owned());
        self.runtime.spawn(async move {
            let _ = tx.send(UiEvent::Lan(enable_lan_for_state(state).await));
            ctx.request_repaint();
        });
    }

    pub(crate) fn stop_share_on_lan(&mut self) {
        if self.lan_address.is_none() || self.loading.is_some() {
            return;
        }
        let state = self.state.clone();
        let tx = self.ui_events_tx.clone();
        let ctx = self.egui_ctx.clone().unwrap_or_default();
        self.loading = Some(tr("Останавливаем общий доступ…").to_owned());
        self.runtime.spawn(async move {
            let _ = tx.send(UiEvent::LanStopped(disable_lan_for_state(state).await));
            ctx.request_repaint();
        });
    }

    pub(crate) fn exit_project(&mut self) {
        self.close_comment_dialog();
        self.selected_stickers.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        if self.loading_project {
            self.loading = None;
            self.loading_project = false;
        }
        self.workspace_view = WorkspaceView::Projects;
        self.project_summaries_dirty = true;
    }

    pub(crate) fn process_ui_events(&mut self) {
        while let Ok(event) = self.ui_events_rx.try_recv() {
            match event {
                UiEvent::Peers(result) => {
                    self.loading = None;
                    match result {
                        Ok(peers) => {
                            self.peers = peers;
                            self.set_message(if self.peers.is_empty() {
                                tr("В локальной сети Sticky не найден.")
                            } else {
                                tr("Поиск завершён.")
                            });
                        }
                        Err(error) => {
                            self.set_message(format!("{}: {error}", tr("Не удалось найти Sticky")))
                        }
                    }
                }
                UiEvent::Lan(result) => {
                    self.loading = None;
                    match result {
                        Ok(address) => {
                            self.lan_address = Some(format!("http://{address}:{LAN_PORT}"));
                            if let Some(project_id) = self.room_project_id.clone() {
                                self.open_project_now(project_id);
                            }
                            self.show_room_creator = false;
                            self.room_password.clear();
                            self.share_after_room_setup = false;
                            self.set_message(format!(
                                "{}: {address}:{LAN_PORT}. {}",
                                tr("Сеть включена. Адрес"),
                                tr("Для подключения нужен пароль комнаты.")
                            ));
                        }
                        Err(error) => self.set_message(error),
                    }
                }
                UiEvent::LanStopped(result) => {
                    self.loading = None;
                    match result {
                        Ok(()) => {
                            self.lan_address = None;
                            self.set_message(tr("Общий доступ остановлен."));
                        }
                        Err(error) => self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось остановить доступ")
                        )),
                    }
                }
                UiEvent::Connected(result) => {
                    self.loading = None;
                    self.loading_project = false;
                    match result {
                        Ok(workspace) => {
                            if self.remote.is_some() {
                                self.leave_remote();
                            } else {
                                self.close_comment_dialog();
                            }
                            self.local_projects = self.projects.clone();
                            self.local_project_id = self.selected_project.clone();
                            self.remote = Some(workspace.session);
                            self.projects = workspace.projects;
                            self.undo_stack.clear();
                            self.redo_stack.clear();
                            self.selected_stickers.clear();
                            self.selected_project =
                                self.projects.first().map(|project| project.id.clone());
                            if let Some(project_id) = &self.selected_project
                                && let Err(error) = update_project_opened_db(
                                    &self.state.inner.database,
                                    project_id,
                                    now(),
                                )
                            {
                                self.set_message(format!(
                                    "{}: {error}",
                                    tr("Не удалось сохранить недавний проект")
                                ));
                            }
                            self.workspace_view = WorkspaceView::Board;
                            self.authenticated = true;
                            self.project_summaries_dirty = true;
                            self.peer_password.clear();
                            self.joining_peer = None;
                            self.stickers.clear();
                            self.strokes.clear();
                            self.connections.clear();
                            self.start_remote_websocket();
                            if let Some(project_id) = self.selected_project.clone() {
                                self.load_remote_project(project_id);
                            }
                            self.set_message(tr("Подключились к общему пространству."));
                        }
                        Err(error) => {
                            self.set_message(format!("{}: {error}", tr("Не удалось подключиться")))
                        }
                    }
                }
                UiEvent::LocalProjectLoaded { project_id, result } => {
                    if self.remote.is_some()
                        || self.selected_project.as_deref() != Some(&project_id)
                    {
                        continue;
                    }
                    self.loading = None;
                    self.loading_project = false;
                    match result {
                        Ok((stickers, drawing)) => {
                            self.local_stickers = stickers.clone();
                            self.stickers = stickers;
                            self.strokes = drawing.strokes;
                            self.connections = drawing.connections;
                        }
                        Err(error) => {
                            self.set_message(format!(
                                "{}: {error}",
                                tr("Не удалось открыть проект")
                            ));
                        }
                    }
                }
                UiEvent::ProjectLoaded { project_id, result } => {
                    if self.selected_project.as_deref() != Some(&project_id) {
                        continue;
                    }
                    self.loading = None;
                    self.loading_project = false;
                    match result {
                        Ok((stickers, strokes)) => {
                            self.stickers = stickers;
                            self.strokes = strokes.strokes;
                            self.connections = strokes.connections;
                        }
                        Err(error) => self
                            .set_message(format!("{}: {error}", tr("Не удалось открыть проект"))),
                    }
                }
                UiEvent::ExportComplete(result) => {
                    self.export_path = None;
                    self.export_screenshot_requested = false;
                    if let Some((zoom, offset)) = self.export_restore_view.take() {
                        self.zoom = zoom;
                        self.render_zoom = zoom;
                        self.view_offset = offset;
                        self.pan_velocity = egui::Vec2::ZERO;
                        self.zoom_anchor = None;
                    }
                    match result {
                        Ok(path) => self.set_message(format!(
                            "{}: {}",
                            tr("Доска экспортирована"),
                            path.display()
                        )),
                        Err(error) => self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось экспортировать PNG")
                        )),
                    }
                }
                UiEvent::CommentsLoaded { sticker_id, result } => {
                    self.comment_preview_loading.remove(&sticker_id);
                    match result {
                        Ok(comments) => {
                            self.comment_preview_errors.remove(&sticker_id);
                            self.comment_preview_cache
                                .insert(sticker_id.clone(), comments.clone());
                            self.comment_preview_refreshed_at
                                .insert(sticker_id.clone(), std::time::Instant::now());
                            let discussion_open = self
                                .comment_dialog_sticker
                                .as_ref()
                                .is_some_and(|(active_id, _)| active_id == &sticker_id);
                            if discussion_open {
                                self.note_comments = comments.clone();
                                self.comments_loading = false;
                                self.mark_note_comments_read(&sticker_id, &comments);
                            }
                        }
                        Err(error) => {
                            self.comment_preview_errors
                                .insert(sticker_id.clone(), error.clone());
                            self.comment_preview_refreshed_at
                                .insert(sticker_id.clone(), std::time::Instant::now());
                            if self
                                .comment_dialog_sticker
                                .as_ref()
                                .is_some_and(|(active_id, _)| active_id == &sticker_id)
                            {
                                self.comments_loading = false;
                            }
                            self.set_message(format!(
                                "{}: {error}",
                                tr("Не удалось загрузить обсуждение")
                            ));
                        }
                    }
                }
                UiEvent::CommentAdded { sticker_id, result } => {
                    self.comment_submit_pending = false;
                    if self
                        .comment_dialog_sticker
                        .as_ref()
                        .is_none_or(|(active_id, _)| active_id != &sticker_id)
                    {
                        continue;
                    }
                    match result {
                        Ok(comment) => {
                            if !self
                                .note_comments
                                .iter()
                                .any(|existing| existing.id == comment.id)
                            {
                                self.note_comments.push(comment.clone());
                            }
                            self.comment_preview_errors.remove(&sticker_id);
                            let preview = self.comment_preview_cache.entry(sticker_id).or_default();
                            if !preview.iter().any(|existing| existing.id == comment.id) {
                                preview.push(comment);
                            }
                            self.comment_draft.clear();
                        }
                        Err(error) => self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось отправить комментарий")
                        )),
                    }
                }
            }
        }
    }

    pub(crate) fn process_remote_updates(&mut self) {
        while let Ok(update) = self.remote_updates_rx.try_recv() {
            match update {
                RemoteUpdate::Projects(projects) => {
                    let selected_exists = self.selected_project.as_ref().is_some_and(|selected| {
                        projects.iter().any(|project| &project.id == selected)
                    });
                    self.projects = projects;
                    self.project_summaries_dirty = true;
                    if self.remote.is_some() && !selected_exists {
                        self.selected_project =
                            self.projects.first().map(|project| project.id.clone());
                        if let Err(error) = self.load_selected_project() {
                            self.set_message(format!(
                                "{}: {error}",
                                tr("Не удалось открыть проект")
                            ));
                        }
                    }
                }
                RemoteUpdate::Stickers(stickers) => {
                    self.sticker_textures.clear();
                    self.selected_stickers
                        .retain(|id| stickers.iter().any(|sticker| sticker.id == *id));
                    self.stickers = stickers;
                    self.project_summaries_dirty = true;
                }
                RemoteUpdate::Drawing(drawing) => {
                    self.strokes = drawing.strokes;
                    self.connections = drawing.connections;
                }
                RemoteUpdate::Comments {
                    sticker_id,
                    comments,
                } => {
                    self.comment_preview_errors.remove(&sticker_id);
                    self.comment_preview_cache
                        .insert(sticker_id.clone(), comments.clone());
                    self.comment_preview_refreshed_at
                        .insert(sticker_id.clone(), std::time::Instant::now());
                    let discussion_open = self
                        .comment_dialog_sticker
                        .as_ref()
                        .is_some_and(|(active_id, _)| active_id == &sticker_id);
                    if discussion_open {
                        self.note_comments = comments.clone();
                        self.mark_note_comments_read(&sticker_id, &comments);
                    }
                }
            }
        }
    }
}

impl StickyApp {
    fn draw_participants_control(&mut self, ui: &mut egui::Ui, compact_layout: bool) {
        let participants = participant_button(
            ui,
            if self.remote.is_some() { 2 } else { 1 },
            compact_layout,
        )
        .on_hover_text(tr("Устройства и участники"));
        if participants.clicked() && self.loading.is_none() {
            self.discover();
        }
        let _ = egui::Popup::menu(&participants).show(|ui| {
            ui.set_min_width(220.0);
            if let Some(address) = &self.lan_address {
                ui.label(egui::RichText::new(address).small());
                ui.separator();
            }
            if self.loading.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Ищем устройства…"));
                });
            } else if self.peers.is_empty() {
                ui.label(tr("Устройств пока не найдено"));
                if ui.button(tr("Искать ещё")).clicked() {
                    self.discover();
                }
            } else {
                ui.label(tr("Устройства рядом"));
                for peer in self.peers.clone() {
                    if ui
                        .button(peer.name.trim_end_matches("._sticky._tcp.local."))
                        .clicked()
                    {
                        self.joining_peer = Some(peer);
                        ui.close();
                    }
                }
                if ui.button(tr("Обновить список")).clicked() {
                    self.discover();
                }
            }
            ui.separator();
            ui.label(tr("Подключиться по IP"));
            ui.horizontal(|ui| {
                ui.add_sized(
                    [ui.available_width() - 88.0, 34.0],
                    egui::TextEdit::singleline(&mut self.manual_peer_address)
                        .hint_text(tr("IP или http://IP:43651")),
                );
                if ui
                    .add_enabled(
                        !self.manual_peer_address.trim().is_empty() && self.loading.is_none(),
                        ui_tonal_button(tr("Подключить")),
                    )
                    .clicked()
                    && self.prepare_manual_peer()
                {
                    ui.close();
                }
            });
        });
    }

    fn draw_board_tools(&mut self, ui: &mut egui::Ui, compact_layout: bool) {
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let icon_size = if compact_layout {
            22.0
        } else if minimalist {
            24.0
        } else {
            26.0
        };
        let size = egui::vec2(icon_size, icon_size);
        ui.spacing_mut().item_spacing.x = if terminal {
            10.0
        } else if minimalist {
            4.0
        } else {
            5.0
        };
        ui.horizontal_wrapped(|ui| {
            if terminal {
                ui.label(
                    egui::RichText::new("TOOLS")
                        .text_style(ui_text_style("LabelSmall"))
                        .color(ui_on_surface_variant()),
                );
                ui.separator();
            }
            let png_export = ui
                .add_enabled_ui(self.selected_project.is_some(), |ui| {
                    board_tool_button(ui, UiIcon::Photo, false, size, "[PNG]")
                })
                .inner
                .on_hover_text(tr("Экспортировать весь проект в PNG"));
            if png_export.clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("PNG", &["png"])
                    .set_file_name("Sticky-project.png")
                    .save_file()
                {
                    self.start_board_export(path, false);
                }
            }
            let text_export = ui
                .add_enabled_ui(self.selected_project.is_some(), |ui| {
                    board_tool_button(ui, UiIcon::Text, false, size, "[TXT]")
                })
                .inner
                .on_hover_text(tr("Экспортировать проект в текстовый файл"));
            if text_export.clicked() {
                let project_name = self
                    .selected_project
                    .as_ref()
                    .and_then(|project_id| {
                        self.projects
                            .iter()
                            .find(|project| &project.id == project_id)
                    })
                    .map(|project| project.name.as_str())
                    .unwrap_or("Sticky-project");
                let filename = project_name
                    .chars()
                    .map(|character| {
                        if character.is_control()
                            || matches!(
                                character,
                                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                            )
                        {
                            '_'
                        } else {
                            character
                        }
                    })
                    .collect::<String>();
                let filename = if filename.trim().is_empty() {
                    "Sticky-project".to_owned()
                } else {
                    filename
                        .trim_end_matches(|character| character == ' ' || character == '.')
                        .to_owned()
                };
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Text", &["txt"])
                    .set_file_name(format!("Sticky-{filename}.txt"))
                    .save_file()
                {
                    let text =
                        format_project_text_export(project_name, &self.stickers, &self.connections);
                    match std::fs::write(&path, text) {
                        Ok(()) => self.set_message(format!(
                            "{}: {}",
                            tr("Текстовый файл сохранён"),
                            path.display()
                        )),
                        Err(error) => self.set_message(format!(
                            "{}: {error}",
                            tr("Не удалось экспортировать текст")
                        )),
                    }
                }
            }
            if !terminal {
                let presentation = plain_icon_button(ui, UiIcon::Play, false, size)
                    .on_hover_text(tr("Режим презентации — скоро"));
                if presentation.clicked() {
                    self.set_message(tr("Режим презентации появится позже."));
                }
            }
            if board_tool_button(ui, UiIcon::Home, false, size, "[BACK]")
                .on_hover_text(tr("Выйти из проекта"))
                .clicked()
            {
                self.exit_project();
            }
            let export_separator = ui.separator();
            self.toolbar_export_separator_x = Some(export_separator.rect.center().x);

            let add_enabled = self.selected_project.is_some() && self.loading.is_none();
            if board_tool_button(ui, UiIcon::Cursor, false, size, "[SEL]")
                .on_hover_text(tr("Выбор"))
                .clicked()
            {
                self.drawing_mode = false;
                self.eraser_mode = false;
                self.drawing_sticker = None;
                self.connector_mode = false;
            }
            if ui
                .add_enabled_ui(!self.selected_stickers.is_empty(), |ui| {
                    board_tool_button(ui, UiIcon::Deselect, false, size, "[CLR]")
                })
                .inner
                .on_hover_text(tr("Снять выделение"))
                .clicked()
            {
                self.selected_stickers.clear();
            }
            if ui
                .add_enabled_ui(add_enabled, |ui| {
                    board_tool_button(ui, UiIcon::Text, false, size, "[TEXT]")
                })
                .inner
                .on_hover_text(tr("Текст"))
                .clicked()
            {
                self.eraser_mode = false;
                self.add_sticker();
            }
            if ui
                .add_enabled_ui(add_enabled, |ui| {
                    board_tool_button(ui, UiIcon::Square, false, size, "[NOTE]")
                })
                .inner
                .on_hover_text(tr("Заметка"))
                .clicked()
            {
                self.eraser_mode = false;
                self.add_sticker_with_shape("round");
            }
            if board_tool_button(ui, UiIcon::Brush, self.drawing_mode, size, "[DRAW]")
                .on_hover_text(tr("Кисть"))
                .clicked()
            {
                self.drawing_mode = !self.drawing_mode;
                self.eraser_mode = false;
                self.connecting_from = None;
                self.drawing_sticker = None;
            }
            if ui
                .add_enabled_ui(add_enabled, |ui| {
                    board_tool_button(ui, UiIcon::Eraser, self.eraser_mode, size, "[ERASE]")
                })
                .inner
                .on_hover_text(tr("Ластик"))
                .clicked()
            {
                self.eraser_mode = !self.eraser_mode;
                self.drawing_mode = false;
                self.connector_mode = false;
                self.connecting_from = None;
                self.drawing_sticker = None;
                self.eraser_gesture_changed = false;
            }
            if board_tool_button(ui, UiIcon::Connector, self.connector_mode, size, "[LINK]")
                .on_hover_text(tr(
                    "Протяни по холсту, чтобы нарисовать стрелку, или выбери две заметки",
                ))
                .clicked()
            {
                self.connector_mode = !self.connector_mode;
                self.eraser_mode = false;
                self.connecting_from = None;
                self.drawing_mode = false;
                self.drawing_sticker = None;
            }
            if ui
                .add_enabled_ui(add_enabled && self.selected_stickers.len() == 1, |ui| {
                    board_tool_button(ui, UiIcon::Photo, false, size, "[IMG]")
                })
                .inner
                .on_hover_text(tr("Добавить фото в выбранный стикер"))
                .clicked()
            {
                self.eraser_mode = false;
                self.add_sticker_photo();
            }
            let all_locked = !self.selected_stickers.is_empty()
                && self
                    .stickers
                    .iter()
                    .filter(|sticker| self.selected_stickers.contains(&sticker.id))
                    .all(|sticker| sticker.locked);
            if ui
                .add_enabled_ui(!self.selected_stickers.is_empty(), |ui| {
                    board_tool_button(ui, UiIcon::Lock, all_locked, size, "[LOCK]")
                })
                .inner
                .on_hover_text(tr("Блокировать выбранное"))
                .clicked()
            {
                self.eraser_mode = false;
                self.toggle_selected_lock();
            }
        });
    }
}

fn board_tool_button(
    ui: &mut egui::Ui,
    icon: UiIcon,
    selected: bool,
    size: egui::Vec2,
    terminal_label: &str,
) -> egui::Response {
    if ui_style() == UiStyle::Terminal {
        let width = (terminal_label.chars().count() as f32 * 8.0 + 16.0).max(size.x);
        let button = if selected {
            ui_filled_button(terminal_label)
        } else {
            ui_text_button(terminal_label)
        };
        ui.add_sized([width, size.y], button)
    } else {
        plain_icon_button(ui, icon, selected, size)
    }
}

fn trim_snapshot_stack(stack: &mut Vec<BoardSnapshot>) {
    const MAX_UNDO_BYTES: usize = 64 * 1024 * 1024;
    const MAX_UNDO_STEPS: usize = 30;
    let mut retained_bytes: usize = stack.iter().map(board_snapshot_bytes).sum();
    while stack.len() > MAX_UNDO_STEPS || retained_bytes > MAX_UNDO_BYTES {
        retained_bytes = retained_bytes.saturating_sub(board_snapshot_bytes(&stack[0]));
        stack.remove(0);
    }
}

impl eframe::App for StickyApp {
    fn ui(&mut self, root_ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root_ui.ctx().clone();
        self.egui_ctx = Some(ctx.clone());
        set_ui_language(self.language);
        UI_DARK_THEME.store(self.dark_theme, Ordering::Relaxed);
        if self.startup_at.elapsed() < std::time::Duration::from_millis(900) {
            self.draw_startup(root_ui, &ctx);
            return;
        }
        if !self.database_unlocked || self.database_unlock_transition_started_at.is_some() {
            self.draw_database_unlock(root_ui);
            return;
        }
        self.process_ui_events();
        let style = ui_style();
        let terminal = style == UiStyle::Terminal;
        let minimalist = style == UiStyle::Minimalist;
        let login_elapsed = self
            .login_transition_started_at
            .map(|started_at| started_at.elapsed().as_secs_f32());
        let auth_exit_duration = if terminal {
            0.12
        } else if minimalist {
            PASSWORD_DIALOG_EXIT_DURATION
        } else {
            PASSWORD_DIALOG_ANIMATION_DURATION
        };
        let dialog_target_open = !self.authenticated
            || login_elapsed.is_some_and(|elapsed| elapsed < PASSWORD_DOTS_DURATION);
        let dialog_animation_duration = if dialog_target_open {
            PASSWORD_DIALOG_ANIMATION_DURATION
        } else {
            auth_exit_duration
        };
        let dialog_progress = ctx.animate_bool_with_time(
            egui::Id::unique("project-password-dialog-reveal"),
            dialog_target_open,
            dialog_animation_duration,
        );
        let auth_transition_duration = PASSWORD_DOTS_DURATION + auth_exit_duration;
        let show_auth_dialog = !self.authenticated
            || login_elapsed.is_some_and(|elapsed| elapsed < auth_transition_duration)
            || dialog_progress > 0.001;
        if show_auth_dialog {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        let workspace_entry_progress = login_elapsed.map(|elapsed| {
            let duration = if terminal {
                0.12
            } else {
                WORKSPACE_ENTRY_DURATION
            };
            ((elapsed - auth_transition_duration) / duration).clamp(0.0, 1.0)
        });
        if let Some(progress) = workspace_entry_progress {
            if progress < 1.0 {
                let eased = 1.0 - (1.0 - progress).powi(3);
                let scale = if terminal {
                    0.985 + eased * 0.015
                } else {
                    0.92 + eased * 0.08
                };
                let center = root_ui.available_rect_before_wrap().center().to_vec2();
                let transform = egui::emath::TSTransform::from_translation(center)
                    * egui::emath::TSTransform::from_scaling(scale)
                    * egui::emath::TSTransform::from_translation(-center);
                ctx.set_transform_layer(root_ui.layer_id(), transform);
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            } else {
                self.login_transition_started_at = None;
                self.login_password_dot_count = 0;
                ctx.set_transform_layer(root_ui.layer_id(), egui::emath::TSTransform::IDENTITY);
            }
        } else {
            ctx.set_transform_layer(root_ui.layer_id(), egui::emath::TSTransform::IDENTITY);
        }
        if self.authenticated && !show_auth_dialog {
            self.handle_shortcuts(&ctx);
        }
        self.process_remote_updates();
        if self.authenticated
            && !show_auth_dialog
            && !ctx.egui_wants_keyboard_input()
            && ctx.input(|input| input.key_pressed(egui::Key::H))
        {
            self.workspace_view = if self.workspace_view == WorkspaceView::History {
                WorkspaceView::Board
            } else {
                WorkspaceView::History
            };
        }
        if self.export_path.is_some() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(ui_wall_surface()))
                .show(root_ui, |ui| self.draw_wall(ui, &ctx));
            if !self.export_screenshot_requested {
                self.request_export_screenshot(&ctx);
            }
            if show_auth_dialog {
                self.draw_auth(root_ui, &ctx);
            }
            return;
        }
        self.draw_sidebar(root_ui);
        let terminal = ui_style() == UiStyle::Terminal;
        if terminal {
            self.draw_inspector(root_ui);
        }
        let dashboard_view = matches!(
            self.workspace_view,
            WorkspaceView::Projects | WorkspaceView::Favorites | WorkspaceView::RecentProjects
        );
        let compact_threshold = if terminal && self.workspace_view == WorkspaceView::Board {
            900.0
        } else if dashboard_view {
            900.0
        } else {
            1080.0
        };
        let compact_layout = root_ui.available_width() < compact_threshold;
        let mut selected_project = self.selected_project.clone();
        let mut rename_project_requested = false;
        egui::Panel::top("topbar")
            .frame(
                egui::Frame::new()
                    .fill(if terminal {
                        ui_surface()
                    } else {
                        ui_surface_container_low()
                    })
                    .inner_margin(if compact_layout {
                        egui::Margin::symmetric(12, 4)
                    } else {
                        egui::Margin::symmetric(if terminal { 12 } else { 18 }, 4)
                    }),
            )
            .show(root_ui, |ui| {
                ui.spacing_mut().item_spacing.x = if compact_layout { 2.0 } else { 6.0 };
                ui.spacing_mut().interact_size = egui::vec2(32.0, 32.0);
                ui.spacing_mut().button_padding = egui::vec2(14.0, 4.0);
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(if terminal {
                            ui_surface()
                        } else {
                            ui_surface_container_high()
                        })
                        .stroke(egui::Stroke::new(
                            1.0,
                            if terminal {
                                ui_outline_variant()
                            } else {
                                egui::Color32::TRANSPARENT
                            },
                        ))
                        .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                        .inner_margin(egui::Margin::symmetric(10, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| match self.workspace_view {
                                WorkspaceView::Board => {
                                    let name = self
                                        .projects
                                        .iter()
                                        .find(|project| {
                                            self.selected_project.as_deref() == Some(&project.id)
                                        })
                                        .map(|project| project.name.clone())
                                        .unwrap_or_else(|| tr("Выбери проект").to_owned());
                                    let (icon_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(20.0, 20.0),
                                        egui::Sense::hover(),
                                    );
                                    paint_ui_icon(
                                        ui.painter(),
                                        icon_rect,
                                        UiIcon::Folder,
                                        ui_primary(),
                                    );
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(
                                            if compact_layout { 120.0 } else { 160.0 },
                                            32.0,
                                        ),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            let project_font =
                                                egui::FontId::new(13.0, ui_font_medium());
                                            let project_picker =
                                                egui::ComboBox::from_id_salt("active-project")
                                                    .selected_text(
                                                        egui::RichText::new(name.clone())
                                                            .font(project_font.clone())
                                                            .color(egui::Color32::TRANSPARENT),
                                                    )
                                                    .width(if compact_layout {
                                                        120.0
                                                    } else {
                                                        160.0
                                                    })
                                                    .show_ui(ui, |ui| {
                                                        for project in &self.projects {
                                                            ui.selectable_value(
                                                                &mut selected_project,
                                                                Some(project.id.clone()),
                                                                &project.name,
                                                            );
                                                        }
                                                        ui.separator();
                                                        if ui
                                                            .add(ui_text_button(tr(
                                                                "Переименовать проект",
                                                            )))
                                                            .clicked()
                                                        {
                                                            rename_project_requested = true;
                                                        }
                                                    });
                                            let text_rect = egui::Rect::from_min_max(
                                                project_picker.response.rect.left_top()
                                                    + egui::vec2(12.0, 0.0),
                                                project_picker.response.rect.right_bottom()
                                                    - egui::vec2(28.0, 0.0),
                                            );
                                            // The custom font's visible glyphs sit low in the ComboBox line.
                                            ui.painter().with_clip_rect(text_rect).text(
                                                egui::pos2(
                                                    text_rect.left(),
                                                    text_rect.center().y + 1.5,
                                                ),
                                                egui::Align2::LEFT_CENTER,
                                                name,
                                                project_font,
                                                ui_on_surface(),
                                            );
                                        },
                                    );
                                }
                                WorkspaceView::Projects
                                | WorkspaceView::Favorites
                                | WorkspaceView::RecentProjects
                                | WorkspaceView::History => {
                                    let is_projects = self.workspace_view != WorkspaceView::History;
                                    let (icon_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(20.0, 20.0),
                                        egui::Sense::hover(),
                                    );
                                    paint_ui_icon(
                                        ui.painter(),
                                        icon_rect,
                                        if is_projects {
                                            UiIcon::Grid
                                        } else {
                                            UiIcon::History
                                        },
                                        ui_primary(),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            if self.workspace_view == WorkspaceView::Favorites {
                                                tr("Избранное")
                                            } else if self.workspace_view
                                                == WorkspaceView::RecentProjects
                                            {
                                                tr("Недавние доски")
                                            } else if is_projects {
                                                tr("Главная")
                                            } else {
                                                tr("История запуска")
                                            },
                                        )
                                        .text_style(ui_text_style("TitleLarge"))
                                        .color(ui_on_surface()),
                                    );
                                }
                            });
                        });
                    if self.workspace_view == WorkspaceView::Board
                        && selected_project != self.selected_project
                        && let Some(project_id) = selected_project.clone()
                    {
                        self.select_project(project_id);
                    }
                    if rename_project_requested
                        && let Some(project) = self
                            .projects
                            .iter()
                            .find(|project| {
                                selected_project.as_deref() == Some(project.id.as_str())
                            })
                            .cloned()
                    {
                        self.project_name = project.name;
                        self.editing_project = Some(project.id);
                        self.show_project_creator = true;
                    }
                    if self.workspace_view == WorkspaceView::Board {
                        ui.separator();
                        let undo = ui
                            .add_enabled_ui(!self.undo_stack.is_empty(), |ui| {
                                history_icon_button(
                                    ui,
                                    &self.undo_icon_texture,
                                    egui::vec2(28.0, 28.0),
                                )
                            })
                            .inner
                            .on_hover_text(tr("Отменить (Ctrl+Z)"));
                        if undo.clicked() {
                            self.undo();
                        }
                        let redo = ui
                            .add_enabled_ui(!self.redo_stack.is_empty(), |ui| {
                                history_icon_button(
                                    ui,
                                    &self.redo_icon_texture,
                                    egui::vec2(28.0, 28.0),
                                )
                            })
                            .inner
                            .on_hover_text(tr("Повторить (Ctrl+Y)"));
                        if redo.clicked() {
                            self.redo();
                        }
                        ui.separator();
                        let pending = !self.pending_edits.is_empty();
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui
                                .allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                            if pending {
                                ui.painter().circle_stroke(
                                    icon_rect.center(),
                                    8.0,
                                    egui::Stroke::new(1.8, ui_secondary()),
                                );
                                ui.painter().text(
                                    icon_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "…",
                                    egui::FontId::new(14.0, ui_font_medium()),
                                    ui_secondary(),
                                );
                            } else {
                                ui.painter()
                                    .circle_filled(icon_rect.center(), 8.0, ui_primary());
                                paint_ui_icon(
                                    ui.painter(),
                                    icon_rect.shrink(2.0),
                                    UiIcon::Check,
                                    ui_on_primary(),
                                );
                            }
                            let status = if pending {
                                tr("Сохранение…")
                            } else {
                                tr("Сохранено")
                            };
                            ui.label(
                                egui::RichText::new(status)
                                    .text_style(ui_text_style("LabelMedium"))
                                    .color(ui_on_surface()),
                            );
                        });
                        ui.separator();
                        if !compact_layout {
                            let search_text_width = ui
                                .available_width()
                                .clamp(180.0, if terminal { 360.0 } else { 230.0 });
                            egui::Frame::new()
                                .fill(ui_surface_container_highest())
                                .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                                .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                                .inner_margin(egui::Margin::symmetric(8, 1))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (search_icon, _) = ui.allocate_exact_size(
                                            egui::vec2(18.0, 18.0),
                                            egui::Sense::hover(),
                                        );
                                        paint_ui_icon(
                                            ui.painter(),
                                            search_icon,
                                            UiIcon::Search,
                                            ui_on_surface_variant(),
                                        );
                                        ui.add_sized(
                                            [search_text_width, 30.0],
                                            egui::TextEdit::singleline(&mut self.search_query)
                                                .hint_text(tr("Поиск по проекту…"))
                                                .font(egui::FontId::new(13.0, ui_font_medium()))
                                                .align(egui::Align2::LEFT_CENTER)
                                                .frame(
                                                    egui::Frame::new()
                                                        .fill(egui::Color32::TRANSPARENT)
                                                        .stroke(egui::Stroke::NONE)
                                                        .inner_margin(egui::Margin {
                                                            left: 0,
                                                            right: 0,
                                                            top: 0,
                                                            bottom: 4,
                                                        }),
                                                ),
                                        );
                                    });
                                });
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let share_width = if terminal {
                            112.0
                        } else if compact_layout {
                            96.0
                        } else {
                            120.0
                        };
                        if self.loading.is_some() {
                            ui.label(tr("Загрузка…"));
                            ui.spinner();
                        }
                        if self.remote.is_some() {
                            ui.add_enabled(
                                false,
                                ui_tonal_button(tr("Вместе"))
                                    .min_size(egui::vec2(share_width, 32.0)),
                            );
                        } else if self.lan_address.is_some() {
                            let stop_width = if terminal {
                                share_width
                            } else if compact_layout {
                                120.0
                            } else {
                                136.0
                            };
                            if ui
                                .add_enabled(
                                    self.loading.is_none(),
                                    ui_tonal_button(if terminal {
                                        "Stop"
                                    } else {
                                        tr("Остановить доступ")
                                    })
                                    .min_size(egui::vec2(stop_width, 32.0)),
                                )
                                .clicked()
                            {
                                self.stop_share_on_lan();
                            }
                        } else if self.workspace_view == WorkspaceView::Board
                            && ui
                                .add_enabled(
                                    self.loading.is_none(),
                                    ui_filled_button(tr("Поделиться"))
                                        .min_size(egui::vec2(share_width, 32.0)),
                                )
                                .clicked()
                        {
                            self.share_current_project();
                        }
                        if !terminal || self.workspace_view != WorkspaceView::Board {
                            self.draw_participants_control(ui, compact_layout);
                        }
                        if self.workspace_view == WorkspaceView::Board {
                            if !compact_layout && !terminal {
                                ui.separator();
                                self.draw_board_tools(ui, false);
                            }
                        }
                    });
                });
                if (compact_layout || terminal) && self.workspace_view == WorkspaceView::Board {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        self.draw_board_tools(ui, compact_layout);
                        if terminal {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| self.draw_participants_control(ui, compact_layout),
                            );
                        }
                    });
                }
            });
        if !terminal {
            self.draw_inspector(root_ui);
        }
        if !compact_layout
            && terminal
            && matches!(
                self.workspace_view,
                WorkspaceView::Projects | WorkspaceView::Favorites | WorkspaceView::RecentProjects
            )
        {
            self.draw_dashboard_quick_access(root_ui);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui_app_background()).inner_margin(
                match self.workspace_view {
                    WorkspaceView::Board => egui::Margin::ZERO,
                    WorkspaceView::Projects
                    | WorkspaceView::Favorites
                    | WorkspaceView::RecentProjects
                        if compact_layout =>
                    {
                        egui::Margin::symmetric(12, 12)
                    }
                    WorkspaceView::Projects
                    | WorkspaceView::Favorites
                    | WorkspaceView::RecentProjects
                        if !terminal =>
                    {
                        egui::Margin::symmetric(40, 28)
                    }
                    WorkspaceView::Projects
                    | WorkspaceView::Favorites
                    | WorkspaceView::RecentProjects => egui::Margin::symmetric(24, 20),
                    WorkspaceView::History if compact_layout => egui::Margin::symmetric(12, 12),
                    WorkspaceView::History => egui::Margin::symmetric(24, 20),
                },
            ))
            .show(root_ui, |ui| {
                let content_rect = ui.available_rect_before_wrap();
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(content_rect),
                    |ui| match self.workspace_view {
                        WorkspaceView::Board => self.draw_wall(ui, &ctx),
                        WorkspaceView::Projects
                        | WorkspaceView::Favorites
                        | WorkspaceView::RecentProjects => self.draw_project_overview(ui),
                        WorkspaceView::History => self.draw_history_view(ui),
                    },
                );
            });
        self.draw_room_creator(&ctx);
        self.draw_join_dialog(&ctx);
        self.draw_project_dialog(&ctx);
        self.draw_project_details_dialog(&ctx);
        self.draw_delete_project_dialog(&ctx);
        self.draw_note_editor(&ctx);
        self.draw_comment_dialog(&ctx);
        self.draw_toast(&ctx);
        if show_auth_dialog {
            self.draw_auth(root_ui, &ctx);
        }
    }
}

impl From<&Sticker> for StickerInput {
    fn from(sticker: &Sticker) -> Self {
        Self {
            id: Some(sticker.id.clone()),
            project_id: sticker.project_id.clone(),
            title: sticker.title.clone(),
            body: sticker.body.clone(),
            color: sticker.color.clone(),
            shape: sticker.shape.clone(),
            x: sticker.x,
            y: sticker.y,
            width: sticker.width,
            height: sticker.height,
            group_name: sticker.group_name.clone(),
            marker: sticker.marker.clone(),
            marker_text: sticker.marker_text.clone(),
            marker_icon: sticker.marker_icon.clone(),
            strokes: sticker.strokes.clone(),
            text_styles: sticker.text_styles.clone(),
            positioned_text: sticker.positioned_text.clone(),
            note_arrows: sticker.note_arrows.clone(),
            image_data: sticker.image_data.clone(),
            locked: sticker.locked,
        }
    }
}

#[cfg(test)]
mod export_tests {
    use super::*;

    fn sticker(id: &str, title: &str, body: &str, x: f64, y: f64) -> Sticker {
        Sticker {
            id: id.into(),
            project_id: "project".into(),
            title: title.into(),
            body: body.into(),
            color: "#FFFFFF".into(),
            shape: "rounded".into(),
            x,
            y,
            width: 240.0,
            height: 200.0,
            group_name: String::new(),
            marker: default_sticker_marker(),
            marker_text: String::new(),
            marker_icon: default_sticker_marker_icon(),
            strokes: Vec::new(),
            text_styles: Vec::new(),
            positioned_text: Vec::new(),
            note_arrows: Vec::new(),
            image_data: None,
            locked: false,
            updated_at: 0,
        }
    }

    #[test]
    fn text_export_includes_note_content_and_sorts_by_board_position() {
        let mut lower = sticker("lower", "Second", "lower note body", 100.0, 200.0);
        lower.group_name = "Follow-up".into();

        let mut upper = sticker("upper", "First", "upper note body", 100.0, 80.0);
        upper.marker = "important".into();
        upper.positioned_text.push(StickerTextBlock {
            text: "extra text".into(),
            ..StickerTextBlock::default()
        });
        let mut middle = sticker("middle", "Middle", "middle note body", 100.0, 150.0);
        middle.group_name = "Follow-up".into();

        let text = format_project_text_export(
            "Planning",
            &[lower, upper, middle],
            &[BoardConnection {
                from_sticker: "upper".into(),
                to_sticker: "lower".into(),
            }],
        );

        assert!(text.contains("Project: Planning"));
        let first = text.find("First").unwrap();
        let middle = text.find("Middle").unwrap();
        let second = text.find("Second").unwrap();
        assert!(first < middle && middle < second);
        assert!(text.contains("upper note body"));
        assert!(text.contains("Marker: Important"));
        assert!(text.contains("Group: Follow-up"));
        assert!(text.contains("===== Follow-up ====="));
        assert!(
            text.find("===== Ungrouped =====").unwrap()
                < text.find("===== Follow-up =====").unwrap()
        );
        assert!(text.contains("extra text"));
        assert!(text.contains("First -> Second"));
    }
}
