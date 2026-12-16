use super::glass::{glass_backdrop_shape, paint_glass_overlay};
use crate::*;

pub(crate) fn sticker_corner_target(
    shape: &str,
    visual_size: egui::Vec2,
    terminal: bool,
    standalone_photo: bool,
) -> f32 {
    if terminal || standalone_photo {
        0.0
    } else {
        match photo_base_shape(shape) {
            "circle" => visual_size
                .x
                .min(visual_size.y)
                .mul_add(0.5, 0.0)
                .clamp(0.0, 255.0),
            "round" => 30.0,
            _ => 22.0,
        }
    }
}

pub(crate) fn wall_arrow_strokes(start: [f32; 2], end: [f32; 2]) -> Option<[Vec<[f32; 2]>; 3]> {
    let delta = egui::vec2(end[0] - start[0], end[1] - start[1]);
    let length = delta.length();
    if !length.is_finite() || length < 8.0 {
        return None;
    }
    let direction = delta / length;
    let perpendicular = egui::vec2(-direction.y, direction.x);
    let head_length = (length * 0.3).min(18.0);
    let head_width = head_length * 0.7;
    let head_a = [
        end[0] - direction.x * head_length + perpendicular.x * head_width,
        end[1] - direction.y * head_length + perpendicular.y * head_width,
    ];
    let head_b = [
        end[0] - direction.x * head_length - perpendicular.x * head_width,
        end[1] - direction.y * head_length - perpendicular.y * head_width,
    ];
    Some([vec![start, end], vec![end, head_a], vec![end, head_b]])
}

impl StickyApp {
    pub(crate) fn fit_export_view(&mut self, canvas: egui::Rect) {
        let mut min = egui::pos2(f32::INFINITY, f32::INFINITY);
        let mut max = egui::pos2(f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut include = |x: f32, y: f32| {
            min.x = min.x.min(x);
            min.y = min.y.min(y);
            max.x = max.x.max(x);
            max.y = max.y.max(y);
        };
        for sticker in &self.stickers {
            if self.export_selection_only && !self.selected_stickers.contains(&sticker.id) {
                continue;
            }
            include(sticker.x as f32, sticker.y as f32);
            include(
                sticker.x as f32 + sticker.width as f32,
                sticker.y as f32 + sticker.height as f32,
            );
        }
        if !self.export_selection_only {
            for stroke in &self.strokes {
                for point in stroke {
                    include(point[0], point[1]);
                }
            }
        }
        if !min.x.is_finite() {
            min = egui::pos2(0.0, 0.0);
            max = egui::pos2(800.0, 600.0);
        }
        let margin = 44.0;
        let size = (max - min) + egui::vec2(margin * 2.0, margin * 2.0);
        self.zoom = (canvas.width() / size.x.max(1.0))
            .min(canvas.height() / size.y.max(1.0))
            .clamp(0.05, 2.0);
        self.render_zoom = self.zoom;
        self.zoom_animation = None;
        self.zoom_anchor = None;
        self.view_offset = egui::vec2((min.x + max.x) * 0.5, (min.y + max.y) * 0.5)
            - canvas.size() / (2.0 * self.zoom);
    }

    pub(crate) fn draw_wall(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let viewport = ui.available_rect_before_wrap();
        let viewport_size = ui.available_size();
        if self.loading_project {
            let (response, painter) = ui.allocate_painter(viewport_size, egui::Sense::hover());
            painter.rect_filled(response.rect, egui::CornerRadius::ZERO, ui_wall_surface());
            let center = response.rect.center();
            let angle = ctx.input(|input| input.time) as f32 * 4.0;
            let spinner_center = center - egui::vec2(0.0, 14.0);
            painter.circle_stroke(
                spinner_center,
                9.0,
                egui::Stroke::new(1.5, ui_outline_variant()),
            );
            painter.circle_filled(
                spinner_center + egui::vec2(angle.cos(), angle.sin()) * 9.0,
                2.5,
                ui_primary(),
            );
            painter.text(
                center + egui::vec2(0.0, 12.0),
                egui::Align2::CENTER_TOP,
                tr("Загружаем проект…"),
                egui::FontId::new(14.0, ui_font_regular()),
                ui_on_surface_variant(),
            );
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
            return;
        }
        let (response, painter) = ui.allocate_painter(viewport_size, egui::Sense::drag());
        let canvas = response.rect;
        if self.export_path.is_some() {
            self.fit_export_view(canvas);
        }
        if self.export_path.is_none() && !self.drawing_mode && !ctx.egui_wants_keyboard_input() {
            let (pointer, scroll_zoom_delta) = ctx.input(|input| {
                let zoom_delta = input
                    .raw
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::MouseWheel { unit, delta, .. } => Some(
                            delta.y
                                * match unit {
                                    egui::MouseWheelUnit::Point => 0.0015,
                                    egui::MouseWheelUnit::Line => 0.12,
                                    egui::MouseWheelUnit::Page => 0.5,
                                },
                        ),
                        _ => None,
                    })
                    .sum::<f32>();
                (input.pointer.hover_pos(), zoom_delta)
            });
            if scroll_zoom_delta.abs() > f32::EPSILON
                && let Some(pointer) = pointer.filter(|position| canvas.contains(*position))
            {
                let new_zoom = snap_zoom_to_step(self.zoom * scroll_zoom_delta.exp());
                if (new_zoom - self.zoom).abs() > f32::EPSILON {
                    let screen_offset = pointer - canvas.left_top();
                    let target_offset = zoom_offset_at_pointer(
                        self.view_offset,
                        canvas.left_top(),
                        pointer,
                        self.render_zoom.max(0.001),
                        new_zoom,
                    );
                    let world_anchor = target_offset + screen_offset / new_zoom;
                    self.zoom_anchor = Some((pointer, world_anchor));
                    self.zoom = new_zoom;
                    self.zoom_animation = Some((self.render_zoom, std::time::Instant::now()));
                    self.pan_velocity = egui::Vec2::ZERO;
                }
            }
        }
        if self.export_path.is_none() {
            if let Some((start_zoom, started_at)) = self.zoom_animation {
                let duration = if ui_style() == UiStyle::Terminal {
                    0.08
                } else {
                    0.32
                };
                let progress = (started_at.elapsed().as_secs_f32() / duration).clamp(0.0, 1.0);
                let eased_progress = ease_out_cubic(progress);
                self.render_zoom = start_zoom + (self.zoom - start_zoom) * eased_progress;
                if progress >= 1.0 {
                    self.render_zoom = self.zoom;
                    self.zoom_animation = None;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_millis(16));
                }
            } else {
                self.render_zoom = self.zoom;
            }
            if let Some((pointer, world_anchor)) = self.zoom_anchor {
                self.view_offset =
                    world_anchor - (pointer - canvas.left_top()) / self.render_zoom.max(0.001);
                if (self.render_zoom - self.zoom).abs() < 0.001 {
                    self.zoom_anchor = None;
                }
            }
        }
        painter.rect_filled(canvas, egui::CornerRadius::ZERO, ui_wall_surface());
        if self.show_grid {
            let mut column = first_visible_wall_grid_index(self.view_offset.x);
            let mut x = wall_grid_screen_position(
                canvas.left(),
                self.view_offset.x,
                self.render_zoom,
                column,
            );
            while x < canvas.right() {
                let major = column.rem_euclid(5) == 0;
                painter.line_segment(
                    [egui::pos2(x, canvas.top()), egui::pos2(x, canvas.bottom())],
                    egui::Stroke::new(
                        if major { 1.3 } else { 0.8 },
                        wall_grid_color(dark_theme_enabled(), major),
                    ),
                );
                column += 1;
                x = wall_grid_screen_position(
                    canvas.left(),
                    self.view_offset.x,
                    self.render_zoom,
                    column,
                );
            }
            let mut row = first_visible_wall_grid_index(self.view_offset.y);
            let mut y =
                wall_grid_screen_position(canvas.top(), self.view_offset.y, self.render_zoom, row);
            while y < canvas.bottom() {
                let major = row.rem_euclid(5) == 0;
                painter.line_segment(
                    [egui::pos2(canvas.left(), y), egui::pos2(canvas.right(), y)],
                    egui::Stroke::new(
                        if major { 1.3 } else { 0.8 },
                        wall_grid_color(dark_theme_enabled(), major),
                    ),
                );
                row += 1;
                y = wall_grid_screen_position(
                    canvas.top(),
                    self.view_offset.y,
                    self.render_zoom,
                    row,
                );
            }
        }
        let modifier_pan = ctx.input(|input| {
            input.modifiers.shift
                && input.pointer.button_down(egui::PointerButton::Primary)
                && input
                    .pointer
                    .hover_pos()
                    .is_some_and(|position| canvas.contains(position))
                && !ctx.egui_wants_keyboard_input()
        });
        let middle_pan = ctx.input(|input| {
            input.pointer.button_down(egui::PointerButton::Middle)
                && input
                    .pointer
                    .hover_pos()
                    .is_some_and(|position| canvas.contains(position))
        });
        let pan_active =
            (response.dragged() && !self.drawing_mode && !self.eraser_mode && !self.connector_mode)
                || modifier_pan
                || middle_pan;
        let pan_dt = ctx.input(|input| input.stable_dt.clamp(1.0 / 240.0, 0.05));
        if pan_active {
            self.zoom_anchor = None;
            if !self.pan_active {
                self.pan_velocity = egui::Vec2::ZERO;
            }
            let pointer_delta = ctx.input(|input| input.pointer.delta());
            let delta = pointer_delta / self.render_zoom;
            self.view_offset -= delta;
            if pointer_delta.length_sq() > 0.0001 {
                let sampled_velocity = pointer_delta / pan_dt;
                let smoothing = 1.0 - (-65.0 * pan_dt).exp();
                self.pan_velocity += (sampled_velocity - self.pan_velocity) * smoothing;
            }
            self.pan_active = true;
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            ctx.request_repaint();
        } else {
            if self.pan_active {
                self.pan_active = false;
            }
            if self.pan_velocity.length() >= 12.0 {
                (self.view_offset, self.pan_velocity) = pan_inertia_step(
                    self.view_offset,
                    self.pan_velocity,
                    self.render_zoom,
                    pan_dt,
                );
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            } else {
                self.pan_velocity = egui::Vec2::ZERO;
            }
            if !self.drawing_mode
                && !self.eraser_mode
                && ctx
                    .input(|input| input.pointer.hover_pos())
                    .is_some_and(|position| canvas.contains(position))
            {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
        if self.eraser_mode
            && !modifier_pan
            && !middle_pan
            && ctx
                .input(|input| input.pointer.hover_pos())
                .is_some_and(|position| canvas.contains(position))
        {
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        let (eraser_pointer, eraser_pressed, eraser_down, eraser_released) = ctx.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.button_pressed(egui::PointerButton::Primary),
                input.pointer.button_down(egui::PointerButton::Primary),
                input.pointer.button_released(egui::PointerButton::Primary),
            )
        });
        if eraser_pressed && self.eraser_gesture_changed {
            self.save_drawing();
            self.eraser_gesture_changed = false;
        }
        if self.eraser_mode && !modifier_pan && !middle_pan {
            if (eraser_pressed || eraser_down || eraser_released)
                && let Some(position) = eraser_pointer.filter(|position| canvas.contains(*position))
            {
                let world_point = egui::vec2(
                    (position.x - canvas.left()) / self.render_zoom + self.view_offset.x,
                    (position.y - canvas.top()) / self.render_zoom + self.view_offset.y,
                );
                let radius = 14.0 / self.render_zoom.max(0.001);
                if wall_strokes_hit(&self.strokes, world_point, radius)
                    || arrow_connections_screen_hit(
                        &self.stickers,
                        &self.connections,
                        position.to_vec2(),
                        canvas,
                        self.view_offset,
                        self.render_zoom,
                    )
                {
                    if !self.eraser_gesture_changed {
                        self.push_undo_snapshot();
                        self.eraser_gesture_changed = true;
                    }
                    let strokes_changed =
                        erase_wall_strokes(&mut self.strokes, world_point, radius);
                    let arrows_changed = erase_arrow_connections_screen(
                        &self.stickers,
                        &mut self.connections,
                        position.to_vec2(),
                        canvas,
                        self.view_offset,
                        self.render_zoom,
                    );
                    if strokes_changed || arrows_changed {
                        ctx.request_repaint();
                    }
                }
            }
        }
        if eraser_released && self.eraser_gesture_changed {
            self.save_drawing();
            self.eraser_gesture_changed = false;
        }
        if self.drawing_mode && !modifier_pan && !middle_pan {
            let pointer = ctx.input(|input| input.pointer.interact_pos());
            if response.drag_started() {
                self.push_undo_snapshot();
                self.current_stroke.clear();
            }
            if response.dragged()
                && let Some(position) = pointer
                && canvas.contains(position)
            {
                let local = [
                    (position.x - canvas.left()) / self.render_zoom + self.view_offset.x,
                    (position.y - canvas.top()) / self.render_zoom + self.view_offset.y,
                ];
                if self.current_stroke.last().is_none_or(|last| {
                    (last[0] - local[0]).abs() + (last[1] - local[1]).abs() > 1.5
                }) {
                    self.current_stroke.push(local);
                }
            }
            if response.drag_stopped() && !self.current_stroke.is_empty() {
                self.strokes.push(std::mem::take(&mut self.current_stroke));
                self.save_drawing();
            }
        }
        if self.connector_mode && !modifier_pan && !middle_pan {
            let pointer = ctx.input(|input| input.pointer.interact_pos());
            if response.drag_started()
                && let Some(position) = pointer.filter(|position| canvas.contains(*position))
            {
                let world = [
                    (position.x - canvas.left()) / self.render_zoom + self.view_offset.x,
                    (position.y - canvas.top()) / self.render_zoom + self.view_offset.y,
                ];
                let over_sticker = self.stickers.iter().any(|sticker| {
                    position.x
                        >= canvas.left()
                            + (sticker.x as f32 - self.view_offset.x) * self.render_zoom
                        && position.x
                            <= canvas.left()
                                + (sticker.x as f32 + sticker.width as f32 - self.view_offset.x)
                                    * self.render_zoom
                        && position.y
                            >= canvas.top()
                                + (sticker.y as f32 - self.view_offset.y) * self.render_zoom
                        && position.y
                            <= canvas.top()
                                + (sticker.y as f32 + sticker.height as f32 - self.view_offset.y)
                                    * self.render_zoom
                });
                if !over_sticker {
                    self.current_arrow = Some((world, world));
                }
            }
            if (response.dragged() || response.drag_stopped())
                && let Some(position) = pointer.filter(|position| canvas.contains(*position))
                && let Some((start, _)) = self.current_arrow
            {
                let end = [
                    (position.x - canvas.left()) / self.render_zoom + self.view_offset.x,
                    (position.y - canvas.top()) / self.render_zoom + self.view_offset.y,
                ];
                self.current_arrow = Some((start, end));
            }
            if response.drag_stopped()
                && let Some((start, end)) = self.current_arrow.take()
                && let Some(arrow_strokes) = wall_arrow_strokes(start, end)
            {
                self.push_undo_snapshot();
                self.strokes.extend(arrow_strokes);
                self.save_drawing();
                self.record_history(tr("Нарисована стрелка"));
                self.connector_mode = false;
                self.connecting_from = None;
            }
        }
        let draw_world_strokes = |strokes: &[Vec<[f32; 2]>],
                                  painter: &egui::Painter,
                                  width: f32| {
            for stroke in strokes {
                for pair in stroke.windows(2) {
                    painter.line_segment(
                        [
                            egui::pos2(
                                canvas.left()
                                    + (pair[0][0] - self.view_offset.x) * self.render_zoom,
                                canvas.top() + (pair[0][1] - self.view_offset.y) * self.render_zoom,
                            ),
                            egui::pos2(
                                canvas.left()
                                    + (pair[1][0] - self.view_offset.x) * self.render_zoom,
                                canvas.top() + (pair[1][1] - self.view_offset.y) * self.render_zoom,
                            ),
                        ],
                        egui::Stroke::new(width, ui_primary()),
                    );
                }
            }
        };
        if self.export_path.is_none() || !self.export_selection_only {
            draw_world_strokes(&self.strokes, &painter, 3.2 * self.render_zoom);
        }
        for connection in &self.connections {
            if self.export_path.is_some()
                && self.export_selection_only
                && (!self.selected_stickers.contains(&connection.from_sticker)
                    || !self.selected_stickers.contains(&connection.to_sticker))
            {
                continue;
            }
            let Some(from) = self
                .stickers
                .iter()
                .find(|sticker| sticker.id == connection.from_sticker)
            else {
                continue;
            };
            let Some(to) = self
                .stickers
                .iter()
                .find(|sticker| sticker.id == connection.to_sticker)
            else {
                continue;
            };
            let to_world = egui::pos2(
                to.x as f32 + to.width as f32 * 0.5,
                to.y as f32 + to.height as f32 * 0.5,
            );
            let from_world = egui::pos2(
                from.x as f32 + from.width as f32 * 0.5,
                from.y as f32 + from.height as f32 * 0.5,
            );
            let direction = (to_world - from_world).normalized();
            if !direction.is_finite() {
                continue;
            }
            let edge_distance = |sticker: &Sticker, axis: egui::Vec2| {
                (sticker.width as f32 * 0.5 / axis.x.abs().max(0.001))
                    .min(sticker.height as f32 * 0.5 / axis.y.abs().max(0.001))
            };
            let from_world = from_world + direction * edge_distance(from, direction);
            let to_world = to_world - direction * edge_distance(to, direction);
            let start = egui::pos2(
                canvas.left() + (from_world.x - self.view_offset.x) * self.render_zoom,
                canvas.top() + (from_world.y - self.view_offset.y) * self.render_zoom,
            );
            let end = egui::pos2(
                canvas.left() + (to_world.x - self.view_offset.x) * self.render_zoom,
                canvas.top() + (to_world.y - self.view_offset.y) * self.render_zoom,
            );
            let span = (end - start).length();
            let bend = (span * 0.22).clamp(18.0, 72.0) * self.render_zoom.clamp(0.8, 1.2);
            let perpendicular = egui::vec2(-direction.y, direction.x);
            let control_a = start + (end - start) * 0.35 + perpendicular * bend;
            let control_b = end - (end - start) * 0.35 + perpendicular * bend;
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                [start, control_a, control_b, end],
                false,
                egui::Color32::TRANSPARENT,
                egui::Stroke::new(
                    6.0 * self.render_zoom,
                    ui_primary_container().gamma_multiply(0.56),
                ),
            ));
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                [start, control_a, control_b, end],
                false,
                egui::Color32::TRANSPARENT,
                egui::Stroke::new(2.6 * self.render_zoom, ui_primary()),
            ));
            let tangent = (end - control_b).normalized();
            let side = egui::vec2(-tangent.y, tangent.x);
            let head_length = 11.0 * self.render_zoom;
            painter.line_segment(
                [end, end - tangent * head_length + side * head_length * 0.55],
                egui::Stroke::new(2.6 * self.render_zoom, ui_primary()),
            );
            painter.line_segment(
                [end, end - tangent * head_length - side * head_length * 0.55],
                egui::Stroke::new(2.6 * self.render_zoom, ui_primary()),
            );
        }
        if self.drawing_mode && !modifier_pan && !middle_pan && !self.current_stroke.is_empty() {
            draw_world_strokes(
                std::slice::from_ref(&self.current_stroke),
                &painter,
                3.2 * self.render_zoom,
            );
        }
        if let Some((start, end)) = self.current_arrow {
            if let Some(arrow_strokes) = wall_arrow_strokes(start, end) {
                draw_world_strokes(&arrow_strokes, &painter, 3.2 * self.render_zoom);
            } else {
                draw_world_strokes(&[vec![start, end]], &painter, 3.2 * self.render_zoom);
            }
        }
        if self.stickers.is_empty() {
            let welcome = egui::Rect::from_center_size(canvas.center(), egui::vec2(390.0, 174.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(welcome), |ui| {
                egui::Frame::new()
                    .fill(ui_surface())
                    .stroke(egui::Stroke::new(1.0, ui_outline_variant()))
                    .corner_radius(egui::CornerRadius::same(
                        if ui_style() == UiStyle::Terminal {
                            0
                        } else {
                            12
                        },
                    ))
                    .inner_margin(egui::Margin::same(26))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(if self.selected_project.is_some() {
                                    tr("Начни с одной идеи")
                                } else {
                                    tr("Создай свой первый проект")
                                })
                                .text_style(ui_text_style("HeadlineSmall"))
                                .color(ui_primary()),
                            );
                            ui.add_space(5.0);
                            ui.label(if self.selected_project.is_some() {
                                tr("Добавь стикер — и собирай мысли на стене.")
                            } else {
                                tr("Проекты помогают держать идеи раздельно.")
                            });
                            ui.add_space(12.0);
                            if self.selected_project.is_some()
                                && ui
                                    .add(ui_filled_button(tr("Добавить первый стикер")))
                                    .clicked()
                            {
                                self.add_sticker();
                            }
                        });
                    });
            });
        }
        let parent_clip = ui.clip_rect();
        ui.set_clip_rect(parent_clip.intersect(canvas));
        self.draw_stickers(ui, canvas);
        if self.eraser_mode
            && let Some(pointer) = ctx
                .input(|input| input.pointer.hover_pos())
                .filter(|position| canvas.contains(*position))
        {
            painter.circle_stroke(pointer, 14.0, egui::Stroke::new(1.3, ui_error()));
            painter.circle_filled(pointer, 1.5, ui_error());
        }
        ui.set_clip_rect(parent_clip);
        if self.export_path.is_none() {
            self.draw_wall_tools(ctx, viewport);
        }
    }

    pub(crate) fn draw_wall_tools(&mut self, ctx: &egui::Context, viewport: egui::Rect) {
        let mut zoom_delta = 0.0;
        let mut reset_zoom = false;
        let mut reset_view = false;
        if self.show_minimap {
            egui::Area::new(egui::Id::unique("wall-minimap"))
                .order(egui::Order::Foreground)
                .movable(false)
                .fixed_pos(egui::pos2(
                    viewport.left() + 14.0,
                    viewport.bottom() - 184.0,
                ))
                .constrain_to(viewport)
                .show(ctx, |ui| {
                    let glass = is_luma_glass() && luma_glass_effects_enabled();
                    let mut frame = egui::Frame::new()
                        .fill(if glass {
                            egui::Color32::TRANSPARENT
                        } else {
                            ui_surface_container()
                        })
                        .stroke(if glass {
                            egui::Stroke::NONE
                        } else {
                            egui::Stroke::new(1.0, ui_outline_variant())
                        })
                        .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                        .inner_margin(egui::Margin::same(8))
                        .begin(ui);
                    let backdrop_shape =
                        glass.then(|| frame.content_ui.painter().add(egui::Shape::Noop));
                    {
                        let ui = &mut frame.content_ui;
                        ui.set_width(154.0);
                        ui.label(
                            egui::RichText::new(tr("Мини-карта"))
                                .text_style(ui_text_style("LabelMedium"))
                                .color(ui_on_surface()),
                        );
                        let (map_rect, map_response) =
                            ui.allocate_exact_size(egui::vec2(138.0, 78.0), egui::Sense::click());
                        ui.painter().rect_filled(
                            map_rect,
                            egui::CornerRadius::same(ui_corner_radius()),
                            ui_wall_surface(),
                        );
                        ui.painter().rect_stroke(
                            map_rect,
                            egui::CornerRadius::same(ui_corner_radius()),
                            egui::Stroke::new(1.0, ui_outline_variant()),
                            egui::StrokeKind::Inside,
                        );
                        let mut min = egui::pos2(f32::INFINITY, f32::INFINITY);
                        let mut max = egui::pos2(f32::NEG_INFINITY, f32::NEG_INFINITY);
                        for sticker in &self.stickers {
                            min.x = min.x.min(sticker.x as f32);
                            min.y = min.y.min(sticker.y as f32);
                            max.x = max.x.max(sticker.x as f32 + sticker.width as f32);
                            max.y = max.y.max(sticker.y as f32 + sticker.height as f32);
                        }
                        if !min.x.is_finite() {
                            min = egui::pos2(0.0, 0.0);
                            max = egui::pos2(800.0, 600.0);
                        }
                        min -= egui::vec2(60.0, 60.0);
                        max += egui::vec2(60.0, 60.0);
                        let world_size = (max - min).max(egui::vec2(1.0, 1.0));
                        let map_point = |world: egui::Pos2| {
                            egui::pos2(
                                map_rect.left()
                                    + (world.x - min.x) / world_size.x * map_rect.width(),
                                map_rect.top()
                                    + (world.y - min.y) / world_size.y * map_rect.height(),
                            )
                        };
                        for sticker in &self.stickers {
                            let top_left =
                                map_point(egui::pos2(sticker.x as f32, sticker.y as f32));
                            let bottom_right = map_point(egui::pos2(
                                sticker.x as f32 + sticker.width as f32,
                                sticker.y as f32 + sticker.height as f32,
                            ));
                            ui.painter().rect_filled(
                                egui::Rect::from_min_max(top_left, bottom_right),
                                egui::CornerRadius::same(2),
                                sticker_display_color(&sticker.color),
                            );
                        }
                        let view_min =
                            map_point(egui::pos2(self.view_offset.x, self.view_offset.y));
                        let view_max = map_point(egui::pos2(
                            self.view_offset.x + viewport.width() / self.zoom,
                            self.view_offset.y + viewport.height() / self.zoom,
                        ));
                        ui.painter().rect_stroke(
                            egui::Rect::from_min_max(view_min, view_max).intersect(map_rect),
                            egui::CornerRadius::same(3),
                            egui::Stroke::new(1.2, ui_primary()),
                            egui::StrokeKind::Inside,
                        );
                        if map_response.clicked()
                            && let Some(pointer) = map_response.interact_pointer_pos()
                        {
                            let world = egui::pos2(
                                min.x
                                    + (pointer.x - map_rect.left()) / map_rect.width()
                                        * world_size.x,
                                min.y
                                    + (pointer.y - map_rect.top()) / map_rect.height()
                                        * world_size.y,
                            );
                            self.view_offset = egui::vec2(
                                world.x - viewport.width() / self.zoom * 0.5,
                                world.y - viewport.height() / self.zoom * 0.5,
                            );
                            self.pan_velocity = egui::Vec2::ZERO;
                            self.zoom_anchor = None;
                        }
                    }
                    let frame_response = frame.end(ui);
                    if let Some(shape) = backdrop_shape {
                        let rect = frame_response.rect;
                        ui.painter().set(
                            shape,
                            glass_backdrop_shape(
                                rect,
                                ui_corner_radius(),
                                dark_theme_enabled(),
                                ui.input(|input| input.pointer.hover_pos()),
                            ),
                        );
                        paint_glass_overlay(
                            ui.painter(),
                            rect,
                            ui_corner_radius(),
                            dark_theme_enabled(),
                        );
                    }
                });
        }
        egui::Area::new(egui::Id::unique("wall-bottom-controls"))
            .order(egui::Order::Foreground)
            .movable(false)
            .fixed_pos(egui::pos2(viewport.left() + 12.0, viewport.bottom() - 54.0))
            .constrain_to(viewport)
            .show(ctx, |ui| {
                let glass = is_luma_glass() && luma_glass_effects_enabled();
                let mut frame = egui::Frame::new()
                    .fill(if glass {
                        egui::Color32::TRANSPARENT
                    } else {
                        ui_surface_container()
                    })
                    .stroke(if glass {
                        egui::Stroke::NONE
                    } else {
                        egui::Stroke::new(1.0, ui_outline_variant())
                    })
                    .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .begin(ui);
                let backdrop_shape =
                    glass.then(|| frame.content_ui.painter().add(egui::Shape::Noop));
                {
                    let ui = &mut frame.content_ui;
                    ui.spacing_mut().interact_size = egui::vec2(32.0, 32.0);
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    ui.horizontal(|ui| {
                        if icon_button(ui, UiIcon::Minus, false, false, egui::vec2(30.0, 30.0))
                            .on_hover_text(tr("Уменьшить масштаб"))
                            .clicked()
                        {
                            zoom_delta = -0.05;
                        }
                        if ui
                            .add_sized(
                                [44.0, 30.0],
                                ui_text_button(format!("{:.0}%", self.zoom * 100.0))
                                    .min_size(egui::vec2(44.0, 30.0)),
                            )
                            .clicked()
                        {
                            reset_zoom = true;
                        }
                        if icon_button(ui, UiIcon::Plus, false, false, egui::vec2(30.0, 30.0))
                            .on_hover_text(tr("Увеличить масштаб"))
                            .clicked()
                        {
                            zoom_delta = 0.05;
                        }
                        ui.separator();
                        ui.label(tr("Сетка"));
                        ui_checkbox(ui, &mut self.show_grid, "");
                        ui.separator();
                        if icon_button(ui, UiIcon::Expand, false, false, egui::vec2(30.0, 30.0))
                            .on_hover_text(tr("Вписать и отцентрировать доску"))
                            .clicked()
                        {
                            reset_view = true;
                        }
                        let minimap = icon_button(
                            ui,
                            UiIcon::Minimap,
                            false,
                            self.show_minimap,
                            egui::vec2(30.0, 30.0),
                        )
                        .on_hover_text(tr(if self.show_minimap {
                            "Скрыть мини-карту"
                        } else {
                            "Показать мини-карту"
                        }));
                        if minimap.clicked() {
                            self.show_minimap = !self.show_minimap;
                        }
                    });
                }
                let frame_response = frame.end(ui);
                if let Some(shape) = backdrop_shape {
                    let rect = frame_response.rect;
                    ui.painter().set(
                        shape,
                        glass_backdrop_shape(
                            rect,
                            ui_corner_radius(),
                            dark_theme_enabled(),
                            ui.input(|input| input.pointer.hover_pos()),
                        ),
                    );
                    paint_glass_overlay(
                        ui.painter(),
                        rect,
                        ui_corner_radius(),
                        dark_theme_enabled(),
                    );
                }
            });
        let world_x = self.view_offset.x as i32;
        let world_y = self.view_offset.y as i32;
        egui::Area::new(egui::Id::unique("wall-coordinate-status"))
            .order(egui::Order::Foreground)
            .movable(false)
            .fixed_pos(egui::pos2(
                viewport.right() - 182.0,
                viewport.bottom() - 54.0,
            ))
            .constrain_to(viewport)
            .show(ctx, |ui| {
                let glass = is_luma_glass() && luma_glass_effects_enabled();
                let mut frame = egui::Frame::new()
                    .fill(if glass {
                        egui::Color32::TRANSPARENT
                    } else {
                        ui_surface_container()
                    })
                    .stroke(if glass {
                        egui::Stroke::NONE
                    } else {
                        egui::Stroke::new(1.0, ui_outline_variant())
                    })
                    .corner_radius(egui::CornerRadius::same(ui_corner_radius()))
                    .inner_margin(egui::Margin::symmetric(10, 4))
                    .begin(ui);
                let backdrop_shape =
                    glass.then(|| frame.content_ui.painter().add(egui::Shape::Noop));
                {
                    let ui = &mut frame.content_ui;
                    ui.set_width(148.0);
                    ui.set_min_height(32.0);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("X: {world_x}   Y: {world_y}"))
                                .small()
                                .color(ui_on_surface_variant()),
                        );
                    });
                }
                let frame_response = frame.end(ui);
                if let Some(shape) = backdrop_shape {
                    let rect = frame_response.rect;
                    ui.painter().set(
                        shape,
                        glass_backdrop_shape(
                            rect,
                            ui_corner_radius(),
                            dark_theme_enabled(),
                            ui.input(|input| input.pointer.hover_pos()),
                        ),
                    );
                    paint_glass_overlay(
                        ui.painter(),
                        rect,
                        ui_corner_radius(),
                        dark_theme_enabled(),
                    );
                }
            });
        if reset_view {
            self.view_offset = egui::Vec2::ZERO;
            self.pan_velocity = egui::Vec2::ZERO;
            self.zoom_anchor = None;
            self.zoom = 1.0;
            self.zoom_animation = Some((self.render_zoom, std::time::Instant::now()));
        } else if reset_zoom {
            let pointer = viewport.center();
            let world_anchor = zoom_world_anchor_at_pointer(
                self.view_offset,
                viewport.left_top(),
                pointer,
                self.render_zoom,
            );
            self.zoom_anchor = Some((pointer, world_anchor));
            self.pan_velocity = egui::Vec2::ZERO;
            self.zoom = snap_zoom_to_step(1.0);
            self.zoom_animation = Some((self.render_zoom, std::time::Instant::now()));
        } else if zoom_delta != 0.0 {
            let new_zoom = snap_zoom_to_step(self.zoom + zoom_delta);
            if (new_zoom - self.zoom).abs() > f32::EPSILON {
                let pointer = viewport.center();
                let world_anchor = zoom_world_anchor_at_pointer(
                    self.view_offset,
                    viewport.left_top(),
                    pointer,
                    self.render_zoom,
                );
                self.zoom_anchor = Some((pointer, world_anchor));
                self.pan_velocity = egui::Vec2::ZERO;
                self.zoom = new_zoom;
                self.zoom_animation = Some((self.render_zoom, std::time::Instant::now()));
            }
        }
    }

    pub(crate) fn draw_stickers(&mut self, ui: &mut egui::Ui, canvas: egui::Rect) {
        let mut delete_id = None;
        let mut connection_target = None;
        let mut text_drop = None;
        let terminal = ui_style() == UiStyle::Terminal;
        let glass = is_luma_glass();
        if terminal {
            self.settle_effect = None;
            self.sticker_appear_effect = None;
        }
        let search_query = if self.export_path.is_some() {
            String::new()
        } else {
            self.search_query.trim().to_lowercase()
        };
        for index in 0..self.stickers.len() {
            let mut sticker = self.stickers[index].clone();
            if self.export_path.is_some()
                && self.export_selection_only
                && !self.selected_stickers.contains(&sticker.id)
            {
                continue;
            }
            if !search_query.is_empty()
                && !format!("{} {}", sticker.title, sticker.body)
                    .to_lowercase()
                    .contains(&search_query)
            {
                continue;
            }
            let photo_texture = self.sticker_texture(ui.ctx(), &sticker);
            let photo_sticker = sticker.image_data.is_some() && is_photo_expanded(&sticker.shape);
            let standalone_photo = sticker.image_data.is_some() && sticker.shape == "photo";
            let drawing_active = !photo_sticker
                && !standalone_photo
                && self.drawing_sticker.as_deref() == Some(&sticker.id);
            let size = egui::vec2(
                sticker.width as f32 * self.render_zoom,
                sticker.height as f32 * self.render_zoom,
            );
            let is_dragging = self.active_drag.as_deref() == Some(&sticker.id);
            let is_selected =
                self.export_path.is_none() && self.selected_stickers.contains(&sticker.id);
            let target_x =
                canvas.left() + (sticker.x as f32 - self.view_offset.x) * self.render_zoom;
            let target_y =
                canvas.top() + (sticker.y as f32 - self.view_offset.y) * self.render_zoom;
            let mut settle_offset = egui::Vec2::ZERO;
            let mut settle_scale = egui::vec2(1.0, 1.0);
            if !terminal
                && let Some((id, started, velocity, wobble_phase)) = &self.settle_effect
                && id == &sticker.id
            {
                let elapsed = started.elapsed().as_secs_f32();
                if elapsed >= 0.62 {
                    self.settle_effect = None;
                } else {
                    let rebound = (elapsed * 16.0).sin() * (-5.0 * elapsed).exp();
                    let direction = if velocity.length_sq() > 0.001 {
                        velocity.normalized()
                    } else {
                        egui::Vec2::Y
                    };
                    settle_offset = -direction * (16.0 * rebound);
                    let release_scale = sticker_drag_scale(*velocity, *wobble_phase);
                    let stretch_recovery = (-8.0 * elapsed).exp();
                    settle_scale = egui::vec2(
                        1.0 + (release_scale.x - 1.0) * stretch_recovery + 0.04 * rebound,
                        1.0 + (release_scale.y - 1.0) * stretch_recovery + 0.04 * rebound,
                    );
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(16));
                }
            }
            let mut appear_scale = 1.0;
            if !terminal
                && let Some((id, started)) = &self.sticker_appear_effect
                && id == &sticker.id
            {
                let progress = (started.elapsed().as_secs_f32() / 0.42).clamp(0.0, 1.0);
                let eased = 1.0 - (1.0 - progress).powi(3);
                appear_scale = 0.72 + 0.38 * eased - 0.1 * progress;
                if progress >= 1.0 {
                    self.sticker_appear_effect = None;
                } else {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(16));
                }
            }
            let drag_scale = if is_dragging && !terminal {
                sticker_drag_scale(self.drag_velocity, self.drag_wobble_phase)
            } else {
                egui::vec2(1.0, 1.0)
            };
            let drag_wobble_offset = if is_dragging && !terminal {
                sticker_drag_wobble_offset(self.drag_velocity, self.drag_wobble_phase)
            } else {
                egui::Vec2::ZERO
            };
            let visual_size = size * appear_scale * drag_scale * settle_scale;
            let bounds = egui::Rect::from_center_size(
                egui::pos2(
                    target_x + size.x * 0.5 + settle_offset.x + drag_wobble_offset.x,
                    target_y + size.y * 0.5 + settle_offset.y + drag_wobble_offset.y,
                ),
                visual_size,
            );
            let corner_target =
                sticker_corner_target(&sticker.shape, visual_size, terminal, standalone_photo);
            let corner = if terminal {
                corner_target as u8
            } else {
                ui.ctx().animate_value_with_time(
                    egui::Id::unique(("sticker-shape", sticker.id.as_str())),
                    corner_target,
                    0.2,
                ) as u8
            };
            let content_margin = if !terminal && sticker.shape == "circle" {
                let min_dimension = visual_size.x.min(visual_size.y);
                let centered_circle_inset =
                    (min_dimension * (1.0 - std::f32::consts::FRAC_1_SQRT_2) * 0.5).round();
                let horizontal_extra = ((visual_size.x - min_dimension) * 0.5).round();
                let vertical_extra = ((visual_size.y - min_dimension) * 0.5).round();
                let horizontal =
                    (17.0 + centered_circle_inset + horizontal_extra).clamp(17.0, 127.0) as i8;
                let vertical =
                    (17.0 + centered_circle_inset + vertical_extra).clamp(17.0, 127.0) as i8;
                egui::Margin {
                    left: horizontal,
                    right: horizontal,
                    top: vertical,
                    bottom: vertical,
                }
            } else {
                egui::Margin::same(17)
            };
            let arrow_mode_active = self.note_arrow_mode.as_deref() == Some(&sticker.id);
            let hovering = ui
                .ctx()
                .input(|input| input.pointer.hover_pos())
                .is_some_and(|pointer| bounds.contains(pointer));
            let move_hovering = hovering
                && !sticker.locked
                && !self.text_move_mode
                && !self.drawing_mode
                && !self.eraser_mode
                && !self.connector_mode
                && !arrow_mode_active;
            let connector_clicked = self.connector_mode
                && ui
                    .ctx()
                    .input(|input| input.pointer.button_clicked(egui::PointerButton::Primary))
                && ui
                    .ctx()
                    .pointer_hover_pos()
                    .is_some_and(|pointer| bounds.contains(pointer));
            let target_lift = if terminal {
                0.0
            } else if is_dragging {
                14.0
            } else if move_hovering {
                7.0
            } else {
                2.0
            };
            let lift = if terminal {
                0.0
            } else {
                ui.ctx().animate_value_with_time(
                    egui::Id::unique(("sticker-lift", sticker.id.as_str())),
                    target_lift,
                    0.24,
                )
            };
            let sticker_shadows: &[(f32, u8)] = if glass {
                if luma_glass_effects_enabled() {
                    &[(lift + 7.0, 8), (lift + 3.0, 14)]
                } else {
                    &[]
                }
            } else {
                &[
                    (lift + 12.0, 6),
                    (lift + 9.0, 10),
                    (lift + 6.0, 16),
                    (lift + 3.0, 23),
                ]
            };
            for &(offset, alpha) in sticker_shadows {
                ui.painter().rect_filled(
                    bounds.translate(egui::vec2(1.0, offset)),
                    egui::CornerRadius::same(corner),
                    egui::Color32::from_black_alpha(if is_dragging { alpha + 12 } else { alpha }),
                );
            }
            let shadow_target = if terminal {
                0.0
            } else if is_dragging {
                1.0
            } else if move_hovering {
                0.72
            } else {
                0.0
            };
            let shadow_strength = if terminal {
                0.0
            } else {
                ui.ctx().animate_value_with_time(
                    egui::Id::unique(("sticker-hover-shadow", sticker.id.as_str())),
                    shadow_target,
                    0.22,
                )
            };
            let hover_shadows: &[(f32, u8)] = if glass {
                if luma_glass_effects_enabled() {
                    &[(6.0, 7), (3.0, 13)]
                } else {
                    &[]
                }
            } else {
                &[(12.0, 5), (9.0, 8), (6.0, 12), (3.0, 18)]
            };
            for &(spread, alpha) in hover_shadows {
                let shadow_corner = (f32::from(corner) + spread).round().min(255.0) as u8;
                ui.painter().rect_filled(
                    bounds.expand(spread),
                    egui::CornerRadius::same(shadow_corner),
                    egui::Color32::from_black_alpha((alpha as f32 * shadow_strength) as u8),
                );
            }
            let mut changed = false;
            let mut edit_focused = false;
            let mut drawing_changed = false;
            let mut note_arrow_changed = false;
            let mut resize_stopped = false;
            let pointer = ui.ctx().input(|input| input.pointer.hover_pos());
            let resize_hotspot = is_selected
                && !sticker.locked
                && [
                    bounds.left_top(),
                    bounds.right_top(),
                    bounds.left_bottom(),
                    bounds.right_bottom(),
                ]
                .into_iter()
                .any(|position| {
                    pointer.is_some_and(|pointer| {
                        egui::Rect::from_center_size(position, egui::vec2(20.0, 20.0))
                            .contains(pointer)
                    })
                });
            let drag_sense = if self.text_move_mode
                || self.drawing_mode
                || self.eraser_mode
                || drawing_active
                || arrow_mode_active
            {
                egui::Sense::hover()
            } else if self.connector_mode || sticker.locked {
                egui::Sense::click()
            } else if resize_hotspot || self.active_resize.as_deref() == Some(&sticker.id) {
                egui::Sense::hover()
            } else {
                egui::Sense::drag()
            };
            let comment_marker = matches!(sticker.marker.as_str(), "important" | "idea");
            let show_unread_badge = is_selected || is_dragging;
            if (comment_marker && hovering) || show_unread_badge {
                self.load_comment_preview(sticker.id.clone());
            }
            let unread_comments = if show_unread_badge {
                self.unread_comment_count(&sticker.id)
            } else {
                None
            };
            let preview_comments = self.comment_preview_cache.get(&sticker.id).cloned();
            let preview_error = self.comment_preview_errors.get(&sticker.id).cloned();
            let preview_loading = self.comment_preview_loading.contains(&sticker.id);
            let drag = ui.interact(
                bounds,
                egui::Id::unique(("sticker-drag", sticker.id.as_str())),
                drag_sense,
            );
            let drag = if comment_marker {
                drag.on_hover_ui(|ui| {
                    ui.set_min_width(180.0);
                    ui.set_max_width(240.0);
                    if let Some(error) = preview_error {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}: {error}",
                                tr("Не удалось загрузить обсуждение")
                            ))
                            .small()
                            .color(ui_error()),
                        );
                    } else if preview_loading {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(egui::RichText::new(tr("Загружаем обсуждение…")).small());
                        });
                    } else if let Some(comments) = preview_comments {
                        if comments.is_empty() {
                            ui.label(egui::RichText::new(tr("Пока нет комментариев.")).small());
                        } else {
                            egui::ScrollArea::vertical()
                                .max_height(120.0)
                                .show(ui, |ui| {
                                    ui.set_max_width(220.0);
                                    for comment in comments.iter().take(5) {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                egui::RichText::new(&comment.author)
                                                    .small()
                                                    .strong()
                                                    .color(ui_on_surface()),
                                            );
                                            ui.label(
                                                egui::RichText::new(&comment.body)
                                                    .small()
                                                    .color(ui_on_surface_variant()),
                                            );
                                        });
                                        ui.add_space(2.0);
                                    }
                                });
                        }
                    }
                })
            } else {
                drag.on_hover_text(if self.connector_mode {
                    tr("Выбери объект, от которого начнётся стрелка")
                } else if sticker.locked {
                    tr("Объект закреплён от перемещения")
                } else if photo_sticker || standalone_photo {
                    tr("Перетащить фотографию")
                } else {
                    tr("Перетаскивай стикер за фон; текстовые поля остаются для редактирования")
                })
            };
            if connector_clicked {
                connection_target = Some(sticker.id.clone());
            } else if drag.clicked() {
                let add_to_selection =
                    ui.input(|input| input.modifiers.ctrl || input.modifiers.shift);
                if add_to_selection {
                    if !self.selected_stickers.remove(&sticker.id) {
                        self.selected_stickers.insert(sticker.id.clone());
                    }
                } else {
                    self.selected_stickers.clear();
                    self.selected_stickers.insert(sticker.id.clone());
                }
            }
            if arrow_mode_active {
                let arrow_rect = sticker_text_rect(bounds);
                let arrow_drag = ui.interact(
                    arrow_rect,
                    ui.make_persistent_id(("sticker-arrow-drag", sticker.id.as_str())),
                    egui::Sense::drag(),
                );
                let local_position = |position: egui::Pos2| {
                    [
                        ((position.x - arrow_rect.left()) / arrow_rect.width().max(1.0))
                            .clamp(0.0, 1.0),
                        ((position.y - arrow_rect.top()) / arrow_rect.height().max(1.0))
                            .clamp(0.0, 1.0),
                    ]
                };
                if arrow_drag.drag_started()
                    && let Some(position) = ui.ctx().input(|input| input.pointer.interact_pos())
                {
                    let point = local_position(position);
                    self.pending_note_arrow = Some((sticker.id.clone(), point, point));
                }
                if arrow_drag.dragged()
                    && let Some(position) = ui.ctx().input(|input| input.pointer.interact_pos())
                    && let Some((id, start, _)) = self.pending_note_arrow.clone()
                    && id == sticker.id
                {
                    self.pending_note_arrow = Some((id, start, local_position(position)));
                }
                if arrow_drag.drag_stopped()
                    && let Some((id, start, end)) = self.pending_note_arrow.take()
                    && id == sticker.id
                {
                    if start != end {
                        sticker.note_arrows.push(StickerArrow {
                            start,
                            end,
                            style: self.note_arrow_style,
                        });
                        note_arrow_changed = true;
                    }
                }
            }
            drag.context_menu(|ui| {
                if ui.button(tr("Выбрать заметку")).clicked() {
                    if !self.selected_stickers.contains(&sticker.id) {
                        self.selected_stickers.clear();
                        self.selected_stickers.insert(sticker.id.clone());
                    }
                    ui.close();
                }
                if ui.button(tr("Копировать")).clicked() {
                    if !self.selected_stickers.contains(&sticker.id) {
                        self.selected_stickers.clear();
                        self.selected_stickers.insert(sticker.id.clone());
                    }
                    self.copy_selected_stickers();
                    ui.close();
                }
                if ui
                    .button(if sticker.locked {
                        tr("Разблокировать")
                    } else {
                        tr("Заблокировать")
                    })
                    .clicked()
                {
                    sticker.locked = !sticker.locked;
                    ui.close();
                }
                if ui.button(tr("Удалить")).clicked() {
                    delete_id = Some(sticker.id.clone());
                    ui.close();
                }
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(bounds), |ui| {
                if photo_sticker {
                    ui.painter().rect_filled(
                        bounds,
                        egui::CornerRadius::same(corner),
                        sticker_display_color(&sticker.color),
                    );
                    let photo_bounds = bounds.shrink(8.0);
                    match &photo_texture {
                        Ok(Some(texture)) => {
                            let [width, height] = texture.resolution();
                            let photo_corner = if terminal {
                                0
                            } else {
                                match photo_base_shape(&sticker.shape) {
                                    "circle" => u8::MAX,
                                    "round" => 30,
                                    "square" => 8,
                                    _ => 22,
                                }
                            };
                            ui.put(
                                photo_bounds,
                                egui::Image::new(texture)
                                    .uv(photo_fill_uv(
                                        egui::vec2(width as f32, height as f32),
                                        photo_bounds.size(),
                                    ))
                                    .fit_to_exact_size(photo_bounds.size())
                                    .corner_radius(egui::CornerRadius::same(photo_corner))
                                    .sense(egui::Sense::hover()),
                            );
                        }
                        Ok(None) => {}
                        Err(_) => {
                            ui.painter().rect_filled(
                                photo_bounds,
                                egui::CornerRadius::same(corner),
                                ui_error_container(),
                            );
                            ui.painter().text(
                                photo_bounds.center(),
                                egui::Align2::CENTER_CENTER,
                                tr("Фото не удалось загрузить"),
                                egui::FontId::proportional(14.0),
                                ui_on_error_container(),
                            );
                        }
                    }
                    if photo_keeps_text(&sticker.shape) {
                        let overlay_bounds = bounds.shrink(16.0);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_bounds), |ui| {
                            let text_color = ui.visuals().widgets.noninteractive.fg_stroke.color;
                            egui::Frame::NONE
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    let editable = !self.drawing_mode
                                        && !self.eraser_mode
                                        && !self.connector_mode
                                        && !arrow_mode_active;
                                    if editable {
                                        let title = ui.add_sized(
                                            [ui.available_width(), 28.0],
                                            egui::TextEdit::singleline(&mut sticker.title)
                                                .interactive(!arrow_mode_active)
                                                .align(egui::Align2::LEFT_CENTER)
                                                .font(egui::FontId::new(18.0, ui_font_medium()))
                                                .text_color(text_color)
                                                .frame(egui::Frame::NONE),
                                        );
                                        changed |= title.changed();
                                        edit_focused |= title.has_focus();
                                        ui.add_space(4.0);
                                        let body_font = egui::FontId::new(15.0, ui_font_regular());
                                        let body_styles = &sticker.text_styles;
                                        let previous_selection =
                                            self.text_selections.get(&sticker.id).copied();
                                        let mut body_layouter = |ui: &egui::Ui,
                                                                 text: &dyn egui::TextBuffer,
                                                                 wrap_width: f32| {
                                            let mut job = sticker_text_layout_job(
                                                text.as_str(),
                                                body_styles,
                                                body_font.clone(),
                                                text_color,
                                            );
                                            job.wrap.max_width = wrap_width;
                                            ui.fonts_mut(|fonts| fonts.layout_job(job))
                                        };
                                        let body = egui::TextEdit::multiline(&mut sticker.body)
                                            .id_salt(("expanded-sticker-body", sticker.id.as_str()))
                                            .desired_rows(1)
                                            .font(body_font.clone())
                                            .text_color(text_color)
                                            .frame(egui::Frame::NONE)
                                            .interactive(!arrow_mode_active)
                                            .layouter(&mut body_layouter)
                                            .show(ui);
                                        changed |= body.response.changed();
                                        edit_focused |= body.response.has_focus();
                                        if body.response.has_focus()
                                            && !self.selected_stickers.contains(&sticker.id)
                                        {
                                            self.selected_stickers.clear();
                                            self.selected_stickers.insert(sticker.id.clone());
                                        }
                                        let (
                                            pointer,
                                            primary_pressed,
                                            primary_down,
                                            primary_released,
                                        ) = ui.ctx().input(|input| {
                                            (
                                                input
                                                    .pointer
                                                    .interact_pos()
                                                    .or(input.pointer.hover_pos()),
                                                input
                                                    .pointer
                                                    .button_pressed(egui::PointerButton::Primary),
                                                input
                                                    .pointer
                                                    .button_down(egui::PointerButton::Primary),
                                                input
                                                    .pointer
                                                    .button_released(egui::PointerButton::Primary),
                                            )
                                        });
                                        let cursor = pointer.map(|position| {
                                            body.galley
                                                .cursor_from_pos(position - body.galley_pos)
                                                .index
                                                .into()
                                        });
                                        let drag_update = if self.text_move_mode
                                            && !self.active_positioned_text.as_ref().is_some_and(
                                                |(active_id, _)| active_id == &sticker.id,
                                            ) {
                                            update_text_drag_with_drop_target(
                                                &mut self.active_text_drag,
                                                &sticker.id,
                                                previous_selection,
                                                pointer,
                                                pointer.is_some_and(|position| {
                                                    body.response.rect.contains(position)
                                                }),
                                                pointer.is_some_and(|position| {
                                                    bounds.contains(position)
                                                }),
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
                                                ui.ctx().request_repaint_after(
                                                    std::time::Duration::from_millis(16),
                                                );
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
                                                    text_color,
                                                );
                                                ui.ctx().request_repaint();
                                            }
                                            TextDragUpdate::Released {
                                                source_id,
                                                target_id,
                                                start,
                                                end,
                                                pointer,
                                                ..
                                            } => {
                                                text_drop = Some((
                                                    source_id, start, end, target_id, pointer,
                                                    bounds,
                                                ));
                                            }
                                            TextDragUpdate::None => {}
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
                                            &sticker.id,
                                            body.response.has_focus(),
                                            selection,
                                        );
                                        if body.response.has_focus() {
                                            self.active_positioned_text = None;
                                        }
                                    } else {
                                        if !sticker.title.trim().is_empty() {
                                            ui.label(
                                                egui::RichText::new(sticker.title.trim())
                                                    .text_style(ui_text_style("TitleMedium"))
                                                    .color(text_color),
                                            );
                                            ui.add_space(4.0);
                                        }
                                        if !sticker.body.trim().is_empty() {
                                            let job = sticker_text_layout_job(
                                                &sticker.body,
                                                &sticker.text_styles,
                                                egui::FontId::new(16.0, ui_font_regular()),
                                                text_color,
                                            );
                                            ui.label(egui::WidgetText::from(job));
                                        }
                                    }
                                });
                        });
                    }
                    ui.painter().rect_stroke(
                        bounds,
                        egui::CornerRadius::same(corner),
                        egui::Stroke::new(
                            1.0,
                            if terminal {
                                ui_outline_variant()
                            } else {
                                egui::Color32::from_rgba_unmultiplied(73, 82, 68, 24)
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );
                } else if standalone_photo {
                    match &photo_texture {
                        Ok(Some(texture)) => {
                            let [width, height] = texture.resolution();
                            ui.painter().with_clip_rect(bounds.intersect(canvas)).image(
                                texture.id(),
                                bounds,
                                photo_fill_uv(
                                    egui::vec2(width as f32, height as f32),
                                    bounds.size(),
                                ),
                                egui::Color32::WHITE,
                            );
                        }
                        Ok(None) => {}
                        Err(_) => {
                            ui.painter().rect_filled(
                                bounds,
                                egui::CornerRadius::ZERO,
                                ui_error_container(),
                            );
                            ui.painter().text(
                                bounds.center(),
                                egui::Align2::CENTER_CENTER,
                                tr("Фото не удалось загрузить"),
                                egui::FontId::proportional(14.0),
                                ui_on_error_container(),
                            );
                        }
                    }
                } else {
                    let color = sticker_display_color(&sticker.color);
                    let text_color = sticker_text_color(&sticker.color);
                    egui::Frame::new()
                        .fill(color)
                        .stroke(egui::Stroke::new(
                            1.0,
                            if glass {
                                ui_outline_variant()
                            } else if terminal {
                                ui_outline_variant()
                            } else {
                                egui::Color32::from_rgba_unmultiplied(73, 82, 68, 24)
                            },
                        ))
                        .corner_radius(egui::CornerRadius::same(corner))
                        .inner_margin(content_margin)
                        .show(ui, |ui| {
                            let horizontal_margin =
                                f32::from(content_margin.left) + f32::from(content_margin.right);
                            let vertical_margin =
                                f32::from(content_margin.top) + f32::from(content_margin.bottom);
                            ui.set_width((visual_size.x - horizontal_margin).max(1.0));
                            ui.set_height((visual_size.y - vertical_margin).max(1.0));
                            if !terminal && !glass {
                                paint_sticker_paper_texture(
                                    ui.painter(),
                                    bounds,
                                    sticker.id.as_str(),
                                );
                            }
                            ui.add_space(10.0);
                            if drawing_active {
                                ui.label(
                                    egui::RichText::new(tr("Рисуй прямо на листке"))
                                        .size(12.0)
                                        .strong()
                                        .color(ui_primary()),
                                );
                                if let Ok(Some(texture)) = &photo_texture {
                                    ui.add_space(5.0);
                                    let size = sticker_photo_size(texture, ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.add_space(
                                            ((ui.available_width() - size.x) * 0.5).max(0.0),
                                        );
                                        ui.add(egui::Image::new(texture).fit_to_exact_size(size));
                                    });
                                    if glass && luma_glass_effects_enabled() {
                                        let inner_bounds = bounds.shrink(2.0);
                                        ui.painter().rect_stroke(
                                            inner_bounds,
                                            egui::CornerRadius::same(corner.saturating_sub(2)),
                                            egui::Stroke::new(
                                                0.7,
                                                egui::Color32::from_white_alpha(
                                                    if dark_theme_enabled() { 28 } else { 66 },
                                                ),
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                        paint_ui_sheen(ui.painter(), bounds, corner, false);
                                    }
                                }
                            } else {
                                let marker_label =
                                    sticker_marker_label(&sticker.marker, &sticker.marker_text);
                                let marker_symbol =
                                    sticker_marker_symbol(&sticker.marker, &sticker.marker_icon);
                                let badge_count = usize::from(marker_label.is_some())
                                    + usize::from(sticker.locked);
                                let badges_width = badge_count as f32 * 37.0;
                                let title_width = (ui.available_width() - badges_width).max(64.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    if self.drawing_mode
                                        || self.eraser_mode
                                        || self.connector_mode
                                        || arrow_mode_active
                                    {
                                        if !sticker.title.trim().is_empty() {
                                            ui.add_sized(
                                                [title_width, 28.0],
                                                egui::Label::new(
                                                    egui::RichText::new(sticker.title.trim())
                                                        .text_style(ui_text_style("TitleMedium"))
                                                        .color(text_color),
                                                ),
                                            );
                                        }
                                    } else {
                                        let title = ui.add_sized(
                                            [title_width, 28.0],
                                            egui::TextEdit::singleline(&mut sticker.title)
                                                .interactive(!arrow_mode_active)
                                                .align(egui::Align2::LEFT_CENTER)
                                                .font(egui::FontId::new(18.0, ui_font_medium()))
                                                .text_color(text_color)
                                                .frame(egui::Frame::NONE),
                                        );
                                        changed |= title.changed();
                                        edit_focused |= title.has_focus();
                                    }
                                    if let (Some(label), Some(symbol)) =
                                        (marker_label.as_deref(), marker_symbol)
                                    {
                                        let (fill, icon_color) = match sticker.marker.as_str() {
                                            "important" if dark_theme_enabled() => {
                                                (ui_tertiary(), ui_on_tertiary())
                                            }
                                            "important" => (
                                                ui_tertiary_container(),
                                                ui_on_tertiary_container(),
                                            ),
                                            "idea" => (
                                                ui_tertiary_container(),
                                                ui_on_tertiary_container(),
                                            ),
                                            "question" | "todo" => (
                                                ui_secondary_container(),
                                                ui_on_secondary_container(),
                                            ),
                                            _ => (ui_surface_container_high(), ui_on_surface()),
                                        };
                                        let (badge_rect, response) = ui.allocate_exact_size(
                                            egui::vec2(32.0, 32.0),
                                            if comment_marker {
                                                egui::Sense::click()
                                            } else {
                                                egui::Sense::hover()
                                            },
                                        );
                                        if terminal && sticker.marker == "important" {
                                            ui.painter().rect_filled(
                                                badge_rect,
                                                egui::CornerRadius::same(2),
                                                fill,
                                            );
                                            ui.painter().rect_stroke(
                                                badge_rect,
                                                egui::CornerRadius::same(2),
                                                egui::Stroke::new(1.0, icon_color),
                                                egui::StrokeKind::Inside,
                                            );
                                            ui.painter().text(
                                                badge_rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                "[!]",
                                                egui::FontId::new(11.0, ui_font_regular()),
                                                icon_color,
                                            );
                                        } else if sticker.marker == "important" {
                                            ui.painter().circle_filled(
                                                badge_rect.center(),
                                                15.0,
                                                fill,
                                            );
                                            ui.painter().circle_stroke(
                                                badge_rect.center(),
                                                15.0,
                                                egui::Stroke::new(1.0, icon_color),
                                            );
                                        } else {
                                            ui.painter().rect_filled(
                                                badge_rect,
                                                egui::CornerRadius::same(10),
                                                fill,
                                            );
                                        }
                                        if !terminal || sticker.marker != "important" {
                                            paint_sticker_marker_icon(
                                                ui.painter(),
                                                badge_rect.shrink(5.0),
                                                &sticker.marker,
                                                symbol,
                                                &self.marker_bulb_texture,
                                                icon_color,
                                            );
                                        }
                                        let clicked = response.clicked();
                                        if comment_marker {
                                            if clicked {
                                                self.open_comment_dialog(
                                                    sticker.id.clone(),
                                                    if sticker.title.trim().is_empty() {
                                                        tr("Заметка").to_owned()
                                                    } else {
                                                        sticker.title.clone()
                                                    },
                                                );
                                            }
                                        } else {
                                            response.on_hover_text(label);
                                        }
                                    }
                                    if sticker.locked {
                                        let (badge_rect, response) = ui.allocate_exact_size(
                                            egui::vec2(32.0, 32.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            badge_rect,
                                            egui::CornerRadius::same(10),
                                            ui_secondary_container(),
                                        );
                                        let lock_color = if dark_theme_enabled() {
                                            egui::Color32::WHITE
                                        } else {
                                            ui_on_secondary_container()
                                        };
                                        ui.painter().image(
                                            self.locked_badge_texture.id(),
                                            badge_rect.shrink(5.0),
                                            egui::Rect::from_min_max(
                                                egui::Pos2::ZERO,
                                                egui::pos2(1.0, 1.0),
                                            ),
                                            lock_color,
                                        );
                                        response.on_hover_text(tr("Закреплено"));
                                    }
                                });
                                ui.add_space(7.0);
                                if let Ok(Some(texture)) = &photo_texture {
                                    let size = sticker_photo_size(texture, ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.add_space(
                                            ((ui.available_width() - size.x) * 0.5).max(0.0),
                                        );
                                        ui.add(egui::Image::new(texture).fit_to_exact_size(size));
                                    });
                                    ui.add_space(5.0);
                                } else if photo_texture.is_err() {
                                    ui.label(
                                        egui::RichText::new(tr("Фото не удалось загрузить"))
                                            .small()
                                            .color(ui_error()),
                                    );
                                }
                                let body_height = (ui.available_height() - 34.0).max(1.0);
                                egui::ScrollArea::vertical()
                                    .id_salt(("sticker-body", sticker.id.as_str()))
                                    .max_height(body_height)
                                    .min_scrolled_height(body_height)
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                    )
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        if self.drawing_mode
                                            || self.eraser_mode
                                            || self.connector_mode
                                        {
                                            if !sticker.body.trim().is_empty() {
                                                let job = sticker_text_layout_job(
                                                    &sticker.body,
                                                    &sticker.text_styles,
                                                    egui::FontId::new(15.0, ui_font_regular()),
                                                    text_color,
                                                );
                                                ui.label(egui::WidgetText::from(job));
                                            }
                                        } else {
                                            let body_font =
                                                egui::FontId::new(15.0, ui_font_regular());
                                            let body_styles = &sticker.text_styles;
                                            let previous_selection =
                                                self.text_selections.get(&sticker.id).copied();
                                            let mut body_layouter = |ui: &egui::Ui,
                                                                     text: &dyn egui::TextBuffer,
                                                                     wrap_width: f32| {
                                                let mut job = sticker_text_layout_job(
                                                    text.as_str(),
                                                    body_styles,
                                                    body_font.clone(),
                                                    text_color,
                                                );
                                                job.wrap.max_width = wrap_width;
                                                ui.fonts_mut(|fonts| fonts.layout_job(job))
                                            };
                                            let body = egui::TextEdit::multiline(&mut sticker.body)
                                                .id_salt(("sticker-body", sticker.id.as_str()))
                                                .desired_width(f32::INFINITY)
                                                .desired_rows(1)
                                                .font(body_font.clone())
                                                .text_color(text_color)
                                                .frame(egui::Frame::NONE)
                                                .interactive(!arrow_mode_active)
                                                .layouter(&mut body_layouter)
                                                .show(ui);
                                            changed |= body.response.changed();
                                            edit_focused |= body.response.has_focus();
                                            if body.response.has_focus()
                                                && !self.selected_stickers.contains(&sticker.id)
                                            {
                                                self.selected_stickers.clear();
                                                self.selected_stickers.insert(sticker.id.clone());
                                            }
                                            let (
                                                pointer,
                                                primary_pressed,
                                                primary_down,
                                                primary_released,
                                            ) = ui.ctx().input(|input| {
                                                (
                                                    input
                                                        .pointer
                                                        .interact_pos()
                                                        .or(input.pointer.hover_pos()),
                                                    input.pointer.button_pressed(
                                                        egui::PointerButton::Primary,
                                                    ),
                                                    input
                                                        .pointer
                                                        .button_down(egui::PointerButton::Primary),
                                                    input.pointer.button_released(
                                                        egui::PointerButton::Primary,
                                                    ),
                                                )
                                            });
                                            let cursor = pointer.map(|position| {
                                                body.galley
                                                    .cursor_from_pos(position - body.galley_pos)
                                                    .index
                                                    .into()
                                            });
                                            let drag_update = if self.text_move_mode
                                                && !self
                                                    .active_positioned_text
                                                    .as_ref()
                                                    .is_some_and(|(active_id, _)| {
                                                        active_id == &sticker.id
                                                    }) {
                                                update_text_drag_with_drop_target(
                                                    &mut self.active_text_drag,
                                                    &sticker.id,
                                                    previous_selection,
                                                    pointer,
                                                    pointer.is_some_and(|position| {
                                                        body.response.rect.contains(position)
                                                    }),
                                                    pointer.is_some_and(|position| {
                                                        bounds.contains(position)
                                                    }),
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
                                                    ui.ctx().request_repaint_after(
                                                        std::time::Duration::from_millis(16),
                                                    );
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
                                                        text_color,
                                                    );
                                                    ui.ctx().request_repaint();
                                                }
                                                TextDragUpdate::Released {
                                                    source_id,
                                                    target_id,
                                                    start,
                                                    end,
                                                    pointer,
                                                    ..
                                                } => {
                                                    text_drop = Some((
                                                        source_id, start, end, target_id, pointer,
                                                        bounds,
                                                    ));
                                                }
                                                TextDragUpdate::None => {}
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
                                                &sticker.id,
                                                body.response.has_focus(),
                                                selection,
                                            );
                                            if body.response.has_focus() {
                                                self.active_positioned_text = None;
                                            }
                                        }
                                    });
                            }
                        });
                }
            });
            let tape_rect = egui::Rect::from_center_size(
                egui::pos2(bounds.center().x, bounds.top() + 2.0),
                egui::vec2(
                    78.0 * self.render_zoom.min(1.0),
                    20.0 * self.render_zoom.min(1.0),
                ),
            );
            let tape_response = if terminal || photo_sticker || standalone_photo {
                drag.clone()
            } else {
                ui.interact(
                    tape_rect,
                    ui.make_persistent_id(("sticker-tape", sticker.id.as_str())),
                    drag_sense,
                )
                .on_hover_text(tr("Перетащить стикер за скотч"))
            };
            if !terminal && !photo_sticker && !standalone_photo {
                let tape_painter = ui.painter();
                tape_painter.rect_filled(
                    tape_rect.translate(egui::vec2(0.0, 2.0)),
                    egui::CornerRadius::same(3),
                    egui::Color32::from_black_alpha(30),
                );
                tape_painter.rect_filled(
                    tape_rect,
                    egui::CornerRadius::same(3),
                    egui::Color32::from_rgba_unmultiplied(235, 222, 174, 218),
                );
                tape_painter.rect_stroke(
                    tape_rect,
                    egui::CornerRadius::same(3),
                    egui::Stroke::new(0.7, egui::Color32::from_rgba_unmultiplied(130, 116, 75, 55)),
                    egui::StrokeKind::Inside,
                );
            }
            if !terminal {
                paint_ui_sheen(ui.painter(), bounds, corner, sticker.shape == "circle");
            }
            if let Some(count) = unread_comments.filter(|count| *count > 0) {
                let label = if count > 99 {
                    "99+".to_owned()
                } else {
                    count.to_string()
                };
                let badge_width = if count > 9 { 30.0 } else { 24.0 };
                let badge_rect = egui::Rect::from_center_size(
                    egui::pos2(bounds.right() + 1.0, bounds.top() + 12.0),
                    egui::vec2(badge_width, 22.0),
                );
                let painter = ui.painter();
                painter.rect_filled(badge_rect, egui::CornerRadius::same(11), ui_primary());
                painter.text(
                    badge_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::new(12.0, ui_font_medium()),
                    ui_on_primary(),
                );
            }
            if self.export_path.is_none() && is_selected && !sticker.locked {
                let resize_handles = [
                    (bounds.left_top() + egui::vec2(8.0, 8.0), -1.0, -1.0),
                    (bounds.right_top() + egui::vec2(-8.0, 8.0), 1.0, -1.0),
                    (bounds.left_bottom() + egui::vec2(8.0, -8.0), -1.0, 1.0),
                    (bounds.right_bottom() + egui::vec2(-8.0, -8.0), 1.0, 1.0),
                ];
                for (handle_index, (center, horizontal, vertical)) in
                    resize_handles.into_iter().enumerate()
                {
                    let handle_rect = egui::Rect::from_center_size(center, egui::vec2(18.0, 18.0));
                    let response = ui.interact(
                        handle_rect,
                        ui.make_persistent_id((
                            "sticker-resize",
                            sticker.id.as_str(),
                            handle_index,
                        )),
                        egui::Sense::drag(),
                    );
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(match (horizontal, vertical) {
                            (-1.0, -1.0) | (1.0, 1.0) => egui::CursorIcon::ResizeNwSe,
                            _ => egui::CursorIcon::ResizeNeSw,
                        });
                    }
                    if response.drag_started() {
                        self.push_undo_snapshot();
                        self.active_resize = Some(sticker.id.clone());
                    }
                    if response.dragged() || response.drag_stopped() {
                        let delta = ui.input(|input| input.pointer.delta()) / self.render_zoom;
                        resize_sticker(&mut sticker, delta, horizontal, vertical);
                        ui.ctx().request_repaint();
                    }
                    if response.drag_stopped() {
                        resize_stopped = true;
                        self.active_resize = None;
                    }
                }
            }
            let drawing_rect = sticker_content_rect(bounds);
            if !photo_sticker && drawing_active && drawing_rect.is_positive() {
                let drawing_painter = ui.painter().with_clip_rect(drawing_rect);
                for stroke in &sticker.strokes {
                    for pair in stroke.windows(2) {
                        drawing_painter.line_segment(
                            [
                                egui::pos2(
                                    drawing_rect.left() + pair[0][0] * drawing_rect.width(),
                                    drawing_rect.top() + pair[0][1] * drawing_rect.height(),
                                ),
                                egui::pos2(
                                    drawing_rect.left() + pair[1][0] * drawing_rect.width(),
                                    drawing_rect.top() + pair[1][1] * drawing_rect.height(),
                                ),
                            ],
                            egui::Stroke::new(3.2 * self.render_zoom, ui_primary()),
                        );
                    }
                }
                if !self.current_sticker_stroke.is_empty() {
                    for pair in self.current_sticker_stroke.windows(2) {
                        drawing_painter.line_segment(
                            [
                                egui::pos2(
                                    drawing_rect.left() + pair[0][0] * drawing_rect.width(),
                                    drawing_rect.top() + pair[0][1] * drawing_rect.height(),
                                ),
                                egui::pos2(
                                    drawing_rect.left() + pair[1][0] * drawing_rect.width(),
                                    drawing_rect.top() + pair[1][1] * drawing_rect.height(),
                                ),
                            ],
                            egui::Stroke::new(3.2 * self.render_zoom, ui_primary()),
                        );
                    }
                }
                if drawing_active {
                    let drawing_response = ui.interact(
                        drawing_rect,
                        egui::Id::unique(("sticker-drawing", sticker.id.as_str())),
                        egui::Sense::drag(),
                    );
                    if drawing_response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                    }
                    if drawing_response.drag_started() {
                        self.push_undo_snapshot();
                        self.current_sticker_stroke.clear();
                    }
                    if drawing_response.dragged()
                        && let Some(position) = ui.input(|input| input.pointer.interact_pos())
                        && drawing_rect.contains(position)
                    {
                        let point = [
                            ((position.x - drawing_rect.left()) / drawing_rect.width())
                                .clamp(0.0, 1.0),
                            ((position.y - drawing_rect.top()) / drawing_rect.height())
                                .clamp(0.0, 1.0),
                        ];
                        if self.current_sticker_stroke.last().is_none_or(|last| {
                            (last[0] - point[0]).abs() + (last[1] - point[1]).abs() > 0.003
                        }) {
                            self.current_sticker_stroke.push(point);
                        }
                        ui.ctx().request_repaint();
                    }
                    if drawing_response.drag_stopped() && !self.current_sticker_stroke.is_empty() {
                        sticker
                            .strokes
                            .push(std::mem::take(&mut self.current_sticker_stroke));
                        drawing_changed = true;
                    }
                }
            }
            let text_area = sticker_content_rect(bounds);
            let text_color = ui.visuals().widgets.noninteractive.fg_stroke.color;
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
                    egui::FontId::new(15.0, ui_font_regular()),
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
                let editable_font = egui::FontId::new(15.0, ui_font_regular());
                let output = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .id_salt(("positioned-text-edit", sticker.id.as_str(), block_index))
                            .max_rect(rect),
                        |child| {
                            egui::TextEdit::multiline(&mut editable_text)
                                .id_salt(("positioned-text-edit", sticker.id.as_str(), block_index))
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
                            .insert((sticker.id.clone(), block_index), selection);
                        self.active_positioned_text = Some((sticker.id.clone(), block_index));
                    }
                }
                if response.has_focus() {
                    self.active_positioned_text = Some((sticker.id.clone(), block_index));
                }
                response.context_menu(|menu| {
                    if menu.button(tr("Вернуть текст в редактор")).clicked() {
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
                        ui.ctx().input(|input| {
                            (
                                input.pointer.interact_pos().or(input.pointer.hover_pos()),
                                input.pointer.button_pressed(egui::PointerButton::Primary),
                                input.pointer.button_down(egui::PointerButton::Primary),
                                input.pointer.button_released(egui::PointerButton::Primary),
                            )
                        });
                    let selection = self
                        .positioned_text_selections
                        .get(&(sticker.id.clone(), block_index))
                        .copied();
                    let drag_id = format!("positioned-text:{}:{}", sticker.id, block_index);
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
                        self.positioned_text_drag = Some((sticker.id.clone(), block_index));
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
                                == Some(&(sticker.id.clone(), block_index))
                            {
                                ui.ctx()
                                    .request_repaint_after(std::time::Duration::from_millis(16));
                            }
                        }
                        TextDragUpdate::Active {
                            start,
                            end,
                            pointer,
                        } => {
                            if self.positioned_text_drag.as_ref()
                                == Some(&(sticker.id.clone(), block_index))
                            {
                                paint_text_drag_preview(
                                    ui,
                                    &block.text,
                                    start,
                                    end,
                                    pointer,
                                    editable_font.clone(),
                                    text_color,
                                );
                                ui.ctx().request_repaint();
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
                                && source_id == sticker.id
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
                    self.editing_sticker = Some(sticker.id.clone());
                    changed = true;
                } else if delete_positioned_text {
                    sticker.positioned_text.remove(block_index);
                    changed = true;
                }
            }
            for arrow in &sticker.note_arrows {
                paint_sticker_arrow(
                    ui.painter(),
                    sticker_text_rect(bounds),
                    arrow,
                    ui_primary(),
                    self.render_zoom,
                );
            }
            if let Some((id, start, end)) = &self.pending_note_arrow
                && id == &sticker.id
            {
                paint_sticker_arrow(
                    ui.painter(),
                    sticker_text_rect(bounds),
                    &StickerArrow {
                        start: *start,
                        end: *end,
                        style: self.note_arrow_style,
                    },
                    ui_primary(),
                    self.render_zoom,
                );
            }
            let tape_drag_started = tape_response.drag_started();
            let tape_dragged = tape_response.dragged();
            let tape_drag_stopped = tape_response.drag_stopped();
            let tape_hovered = tape_response.hovered();
            let drag_stopped = drag.drag_stopped() || tape_drag_stopped;
            let drag_motion = drag.dragged() || tape_dragged || drag_stopped;
            if tape_hovered && !tape_dragged {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
            if drag.dragged() || tape_dragged {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            if drag.drag_started() || tape_drag_started {
                self.push_undo_snapshot();
                if !self.selected_stickers.contains(&sticker.id) {
                    self.selected_stickers.clear();
                    self.selected_stickers.insert(sticker.id.clone());
                }
                self.active_drag = Some(sticker.id.clone());
                self.drag_velocity = egui::Vec2::ZERO;
                self.drag_wobble_phase = 0.0;
            }
            if drag_motion {
                let pointer_delta = ui.input(|input| input.pointer.delta());
                self.drag_velocity = self.drag_velocity * 0.35 + pointer_delta * 0.65;
                if pointer_delta.length_sq() > 0.0001 {
                    let dt = ui.input(|input| input.stable_dt.clamp(1.0 / 240.0, 1.0 / 30.0));
                    self.drag_wobble_phase = (self.drag_wobble_phase
                        + dt * (10.0 + pointer_delta.length() * 0.8))
                        .rem_euclid(std::f32::consts::TAU);
                }
                let delta = pointer_delta / self.render_zoom;
                sticker.x += delta.x as f64;
                sticker.y += delta.y as f64;
                for selected_sticker in &mut self.stickers {
                    if selected_sticker.id != sticker.id
                        && self.selected_stickers.contains(&selected_sticker.id)
                        && !selected_sticker.locked
                    {
                        selected_sticker.x += delta.x as f64;
                        selected_sticker.y += delta.y as f64;
                    }
                }
                self.stickers[index].x = sticker.x;
                self.stickers[index].y = sticker.y;
                ui.ctx().request_repaint();
            }
            let moved = drag_stopped;
            if moved {
                self.active_drag = None;
                self.settle_effect = if terminal {
                    None
                } else {
                    Some((
                        sticker.id.clone(),
                        std::time::Instant::now(),
                        self.drag_velocity,
                        self.drag_wobble_phase,
                    ))
                };
                let final_x =
                    canvas.left() + (sticker.x as f32 - self.view_offset.x) * self.render_zoom;
                let final_y =
                    canvas.top() + (sticker.y as f32 - self.view_offset.y) * self.render_zoom;
                let _ = ui.ctx().animate_value_with_time(
                    egui::Id::unique(("sticker-x", sticker.id.as_str())),
                    final_x,
                    0.0,
                );
                let _ = ui.ctx().animate_value_with_time(
                    egui::Id::unique(("sticker-y", sticker.id.as_str())),
                    final_y,
                    0.0,
                );
            }
            let resizing = self.active_resize.as_deref() == Some(&sticker.id) || resize_stopped;
            if resizing && !resize_stopped {
                self.stickers[index] = sticker.clone();
            }
            let style_changed = sticker.shape != self.stickers[index].shape
                || sticker.color != self.stickers[index].color
                || sticker.width != self.stickers[index].width
                || sticker.height != self.stickers[index].height
                || sticker.locked != self.stickers[index].locked;
            let committed_style_change = style_changed && (!resizing || resize_stopped);
            if changed || moved || committed_style_change || drawing_changed || note_arrow_changed {
                if (changed && !self.pending_edits.contains(&sticker.id))
                    || (committed_style_change && !resize_stopped)
                    || note_arrow_changed
                {
                    self.push_undo_snapshot();
                }
                sticker.updated_at = now();
                self.stickers[index] = sticker.clone();
                if changed {
                    self.pending_edits.insert(sticker.id.clone());
                }
                if moved || committed_style_change || drawing_changed || note_arrow_changed {
                    self.pending_edits.remove(&sticker.id);
                    if moved && self.selected_stickers.len() > 1 {
                        let selected_to_save: Vec<_> = self
                            .stickers
                            .iter()
                            .filter(|selected_sticker| {
                                self.selected_stickers.contains(&selected_sticker.id)
                                    && !selected_sticker.locked
                            })
                            .cloned()
                            .collect();
                        for selected_sticker in selected_to_save {
                            self.save_sticker(&selected_sticker);
                        }
                    } else {
                        self.save_sticker(&sticker);
                    }
                    self.record_history(if note_arrow_changed {
                        tr("Добавлена стрелка в заметку")
                    } else if moved {
                        tr("Перемещён стикер")
                    } else if drawing_changed {
                        tr("Нарисован рисунок на стикере")
                    } else {
                        tr("Изменён стикер")
                    });
                }
            }
            if changed {
                sticker.updated_at = now();
                self.stickers[index] = sticker.clone();
                self.pending_edits.insert(sticker.id.clone());
            }
            if !edit_focused && self.pending_edits.remove(&sticker.id) {
                self.save_sticker(&self.stickers[index].clone());
                self.record_history(tr("Изменён текст стикера"));
            }
        }
        if ui
            .ctx()
            .input(|input| input.pointer.button_released(egui::PointerButton::Primary))
            && self.active_text_drag.is_some()
            && text_drop.is_none()
        {
            self.active_text_drag = None;
        }
        if ui
            .ctx()
            .input(|input| input.pointer.button_released(egui::PointerButton::Primary))
            && self.active_positioned_text_drag.is_some()
        {
            self.active_positioned_text_drag = None;
            self.positioned_text_drag = None;
        }
        if let Some((source_id, start, end, target_id, pointer, bounds)) = text_drop {
            let content_rect = sticker_content_rect(bounds);
            let drop_position = pointer + egui::vec2(12.0, 12.0);
            let position = [
                (drop_position.x - content_rect.left()) / content_rect.width().max(1.0),
                (drop_position.y - content_rect.top()) / content_rect.height().max(1.0),
            ];
            self.move_text_between_stickers(&source_id, start, end, &target_id, position);
        }
        if let Some(id) = delete_id {
            self.delete_sticker(&id);
        }
        if let Some(target) = connection_target {
            if let Some(source) = self.connecting_from.take() {
                if source != target
                    && !self.connections.iter().any(|connection| {
                        connection.from_sticker == source && connection.to_sticker == target
                    })
                {
                    self.push_undo_snapshot();
                    self.connections.push(BoardConnection {
                        from_sticker: source,
                        to_sticker: target,
                    });
                    self.save_drawing();
                    self.record_history(tr("Соединены две заметки"));
                } else {
                    self.set_message(tr("Выбери две разные заметки для соединения."));
                }
                self.connector_mode = false;
            } else {
                self.connecting_from = Some(target);
                self.set_message(tr("Теперь выбери заметку, куда должна вести стрелка."));
            }
        }
    }
}
