use crate::{
    BoardConnection, Sticker, UiStyle, ui_font_medium, ui_primary, ui_primary_container, ui_style,
};
use eframe::egui;

pub(crate) fn wall_grid_color(dark: bool, major: bool) -> egui::Color32 {
    if ui_style() == UiStyle::Terminal {
        return egui::Color32::from_white_alpha(if major { 24 } else { 12 });
    }
    let alpha = match (dark, major) {
        (true, true) => 62,
        (true, false) => 36,
        (false, true) => 150,
        (false, false) => 105,
    };
    egui::Color32::from_rgba_unmultiplied(112, 137, 116, alpha)
}

pub(crate) fn first_visible_wall_grid_index(view_offset: f32) -> i32 {
    ((view_offset - 18.0) / 22.0).ceil() as i32
}

pub(crate) fn wall_grid_screen_position(
    canvas_origin: f32,
    view_offset: f32,
    zoom: f32,
    grid_index: i32,
) -> f32 {
    canvas_origin + (18.0 + grid_index as f32 * 22.0 - view_offset) * zoom
}

pub(crate) fn zoom_offset_at_pointer(
    view_offset: egui::Vec2,
    canvas_origin: egui::Pos2,
    pointer: egui::Pos2,
    old_zoom: f32,
    new_zoom: f32,
) -> egui::Vec2 {
    let world_anchor = zoom_world_anchor_at_pointer(view_offset, canvas_origin, pointer, old_zoom);
    let screen_offset = pointer - canvas_origin;
    world_anchor - screen_offset / new_zoom.max(0.001)
}

pub(crate) fn zoom_world_anchor_at_pointer(
    view_offset: egui::Vec2,
    canvas_origin: egui::Pos2,
    pointer: egui::Pos2,
    zoom: f32,
) -> egui::Vec2 {
    view_offset + (pointer - canvas_origin) / zoom.max(0.001)
}

pub(crate) fn snap_zoom_to_step(zoom: f32) -> f32 {
    ((zoom.clamp(0.4, 1.75) * 20.0).round() / 20.0).clamp(0.4, 1.75)
}

pub(crate) fn ease_out_cubic(progress: f32) -> f32 {
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3)
}

pub(crate) fn is_photo_expanded(shape: &str) -> bool {
    shape == "photo-expanded" || shape.starts_with("photo-expanded-")
}

pub(crate) fn photo_keeps_text(shape: &str) -> bool {
    shape.starts_with("photo-expanded-text-")
}

pub(crate) fn photo_base_shape(shape: &str) -> &str {
    shape
        .strip_prefix("photo-expanded-text-")
        .or_else(|| shape.strip_prefix("photo-expanded-"))
        .filter(|base| !base.is_empty())
        .unwrap_or(match shape {
            "photo" | "photo-expanded" => "rounded",
            _ => shape,
        })
}

pub(crate) fn expanded_photo_shape(shape: &str) -> String {
    expanded_photo_shape_with_text(shape, false)
}

pub(crate) fn expanded_photo_shape_with_text(shape: &str, keep_text: bool) -> String {
    let text_mode = if keep_text { "text-" } else { "" };
    format!("photo-expanded-{text_mode}{}", photo_base_shape(shape))
}

pub(crate) fn photo_fill_uv(source_size: egui::Vec2, target_size: egui::Vec2) -> egui::Rect {
    let source_aspect = source_size.x.max(1.0) / source_size.y.max(1.0);
    let target_aspect = target_size.x.max(1.0) / target_size.y.max(1.0);
    if source_aspect > target_aspect {
        let visible_width = (target_aspect / source_aspect).clamp(0.0, 1.0);
        let left = (1.0 - visible_width) * 0.5;
        egui::Rect::from_min_max(egui::pos2(left, 0.0), egui::pos2(1.0 - left, 1.0))
    } else {
        let visible_height = (source_aspect / target_aspect).clamp(0.0, 1.0);
        let top = (1.0 - visible_height) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, 1.0 - top))
    }
}

pub(crate) fn point_segment_distance_sq(
    point: egui::Vec2,
    start: egui::Vec2,
    end: egui::Vec2,
) -> f32 {
    let segment = end - start;
    let length_sq = segment.length_sq();
    if length_sq <= f32::EPSILON {
        return (point - start).length_sq();
    }
    let t = ((point - start).dot(segment) / length_sq).clamp(0.0, 1.0);
    (point - (start + segment * t)).length_sq()
}

pub(crate) fn wall_strokes_hit(strokes: &[Vec<[f32; 2]>], point: egui::Vec2, radius: f32) -> bool {
    let radius_sq = radius * radius;
    strokes.iter().any(|stroke| {
        if stroke.len() == 1 {
            let sample = egui::vec2(stroke[0][0], stroke[0][1]);
            (point - sample).length_sq() <= radius_sq
        } else {
            stroke.windows(2).any(|segment| {
                point_segment_distance_sq(
                    point,
                    egui::vec2(segment[0][0], segment[0][1]),
                    egui::vec2(segment[1][0], segment[1][1]),
                ) <= radius_sq
            })
        }
    })
}

pub(crate) fn erase_wall_strokes(
    strokes: &mut Vec<Vec<[f32; 2]>>,
    point: egui::Vec2,
    radius: f32,
) -> bool {
    let radius_sq = radius * radius;
    let mut changed = false;
    let mut kept_strokes = Vec::new();
    for stroke in std::mem::take(strokes) {
        if stroke.is_empty() {
            kept_strokes.push(stroke);
            continue;
        }
        if stroke.len() == 1 {
            let sample = egui::vec2(stroke[0][0], stroke[0][1]);
            if (point - sample).length_sq() > radius_sq {
                kept_strokes.push(stroke);
            } else {
                changed = true;
            }
            continue;
        }

        let mut fragments = Vec::new();
        let mut fragment = vec![stroke[0]];
        for segment in stroke.windows(2) {
            let start = egui::vec2(segment[0][0], segment[0][1]);
            let end = egui::vec2(segment[1][0], segment[1][1]);
            if point_segment_distance_sq(point, start, end) <= radius_sq {
                changed = true;
                if fragment.len() > 1 {
                    fragments.push(std::mem::take(&mut fragment));
                }
                fragment.clear();
                fragment.push(segment[1]);
            } else {
                if fragment.is_empty() {
                    fragment.push(segment[0]);
                }
                if fragment.last() != Some(&segment[1]) {
                    fragment.push(segment[1]);
                }
            }
        }
        if fragment.len() > 1 {
            fragments.push(fragment);
        }
        kept_strokes.extend(fragments);
    }
    *strokes = kept_strokes;
    changed
}

fn connection_curve_points(
    stickers: &[Sticker],
    connection: &BoardConnection,
) -> Option<[egui::Pos2; 4]> {
    let from = stickers
        .iter()
        .find(|sticker| sticker.id == connection.from_sticker)?;
    let to = stickers
        .iter()
        .find(|sticker| sticker.id == connection.to_sticker)?;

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
        return None;
    }
    let edge_distance = |sticker: &Sticker, axis: egui::Vec2| {
        (sticker.width as f32 * 0.5 / axis.x.abs().max(0.001))
            .min(sticker.height as f32 * 0.5 / axis.y.abs().max(0.001))
    };
    let start = from_world + direction * edge_distance(from, direction);
    let end = to_world - direction * edge_distance(to, direction);
    let span = (end - start).length();
    let bend = (span * 0.22).clamp(18.0, 72.0);
    let perpendicular = egui::vec2(-direction.y, direction.x);
    let control_a = start + (end - start) * 0.35 + perpendicular * bend;
    let control_b = end - (end - start) * 0.35 + perpendicular * bend;
    Some([start, control_a, control_b, end])
}

fn cubic_bezier_point(points: [egui::Pos2; 4], t: f32) -> egui::Pos2 {
    let u = 1.0 - t;
    let u2 = u * u;
    let t2 = t * t;
    let weights = [u2 * u, 3.0 * u2 * t, 3.0 * u * t2, t2 * t];
    egui::pos2(
        points
            .iter()
            .zip(weights)
            .map(|(point, weight)| point.x * weight)
            .sum(),
        points
            .iter()
            .zip(weights)
            .map(|(point, weight)| point.y * weight)
            .sum(),
    )
}

#[cfg(test)]
pub(crate) fn arrow_connections_hit(
    stickers: &[Sticker],
    connections: &[BoardConnection],
    point: egui::Vec2,
    radius: f32,
) -> bool {
    connections.iter().any(|connection| {
        let Some(curve) = connection_curve_points(stickers, connection) else {
            return false;
        };
        let mut previous = curve[0];
        for index in 1..=32 {
            let t = index as f32 / 32.0;
            let current = cubic_bezier_point(curve, t);
            if point_segment_distance_sq(point, previous.to_vec2(), current.to_vec2())
                <= radius * radius
            {
                return true;
            }
            previous = current;
        }
        false
    })
}

#[cfg(test)]
pub(crate) fn erase_arrow_connections(
    stickers: &[Sticker],
    connections: &mut Vec<BoardConnection>,
    point: egui::Vec2,
    radius: f32,
) -> bool {
    let radius_sq = radius * radius;
    let mut changed = false;
    connections.retain(|connection| {
        let keep = connection_curve_points(stickers, connection).is_none_or(|curve| {
            let mut previous = curve[0];
            for index in 1..=32 {
                let t = index as f32 / 32.0;
                let current = cubic_bezier_point(curve, t);
                if point_segment_distance_sq(point, previous.to_vec2(), current.to_vec2())
                    <= radius_sq
                {
                    changed = true;
                    return false;
                }
                previous = current;
            }
            true
        });
        keep
    });
    changed
}

fn connection_screen_curve(
    stickers: &[Sticker],
    connection: &BoardConnection,
    canvas: egui::Rect,
    view_offset: egui::Vec2,
    zoom: f32,
) -> Option<[egui::Pos2; 4]> {
    let world_curve = connection_curve_points(stickers, connection)?;
    let world_to_screen = |world: egui::Pos2| {
        egui::pos2(
            canvas.left() + (world.x - view_offset.x) * zoom,
            canvas.top() + (world.y - view_offset.y) * zoom,
        )
    };
    let start = world_to_screen(world_curve[0]);
    let end = world_to_screen(world_curve[3]);
    let span = (end - start).length();
    let bend = (span * 0.22).clamp(18.0, 72.0) * zoom.clamp(0.8, 1.2);
    let screen_direction = (end - start).normalized();
    if !screen_direction.is_finite() {
        return None;
    }
    let screen_perpendicular = egui::vec2(-screen_direction.y, screen_direction.x);
    let control_a = start + (end - start) * 0.35 + screen_perpendicular * bend;
    let control_b = end - (end - start) * 0.35 + screen_perpendicular * bend;
    Some([start, control_a, control_b, end])
}

fn arrow_parts_hit(curve: [egui::Pos2; 4], point: egui::Vec2, radius: f32, zoom: f32) -> bool {
    let radius_sq = radius * radius;
    let mut previous = curve[0];
    for index in 1..=64 {
        let current = cubic_bezier_point(curve, index as f32 / 64.0);
        if point_segment_distance_sq(point, previous.to_vec2(), current.to_vec2()) <= radius_sq {
            return true;
        }
        previous = current;
    }

    let tangent = (curve[3] - curve[2]).normalized();
    if !tangent.is_finite() {
        return false;
    }
    let side = egui::vec2(-tangent.y, tangent.x);
    let head_length = 11.0 * zoom;
    let end = curve[3];
    point_segment_distance_sq(
        point,
        end.to_vec2(),
        (end - tangent * head_length + side * head_length * 0.55).to_vec2(),
    ) <= radius_sq
        || point_segment_distance_sq(
            point,
            end.to_vec2(),
            (end - tangent * head_length - side * head_length * 0.55).to_vec2(),
        ) <= radius_sq
}

pub(crate) fn arrow_connections_screen_hit(
    stickers: &[Sticker],
    connections: &[BoardConnection],
    point: egui::Vec2,
    canvas: egui::Rect,
    view_offset: egui::Vec2,
    zoom: f32,
) -> bool {
    connections.iter().any(|connection| {
        connection_screen_curve(stickers, connection, canvas, view_offset, zoom)
            .is_some_and(|curve| arrow_parts_hit(curve, point, 14.0, zoom))
    })
}

pub(crate) fn erase_arrow_connections_screen(
    stickers: &[Sticker],
    connections: &mut Vec<BoardConnection>,
    point: egui::Vec2,
    canvas: egui::Rect,
    view_offset: egui::Vec2,
    zoom: f32,
) -> bool {
    let radius = 14.0;
    let mut changed = false;
    connections.retain(|connection| {
        let keep = connection_screen_curve(stickers, connection, canvas, view_offset, zoom)
            .is_none_or(|curve| !arrow_parts_hit(curve, point, radius, zoom));
        if !keep {
            changed = true;
        }
        keep
    });
    changed
}

pub(crate) fn update_text_style(
    text: &str,
    styles: &mut Vec<crate::StickerTextStyle>,
    range: std::ops::Range<usize>,
    kind: &str,
    enabled: bool,
) -> bool {
    let char_count = text.chars().count();
    let start = range.start.min(char_count);
    let end = range.end.min(char_count);
    if start >= end {
        return false;
    }

    let mut per_char = vec![crate::StickerTextStyle::default(); char_count];
    for style in styles.iter() {
        for item in per_char
            .iter_mut()
            .take(style.end.min(char_count))
            .skip(style.start.min(char_count))
        {
            item.bold = style.bold;
            item.underline = style.underline;
            item.highlight = style.highlight;
        }
    }
    for style in per_char.iter_mut().take(end).skip(start) {
        match kind {
            "bold" => style.bold = enabled,
            "underline" => style.underline = enabled,
            "highlight" => style.highlight = enabled,
            _ => return false,
        }
    }

    let mut normalized: Vec<crate::StickerTextStyle> = Vec::new();
    for (index, style) in per_char.into_iter().enumerate() {
        if style == crate::StickerTextStyle::default() {
            continue;
        }
        if let Some(last) = normalized.last_mut()
            && last.end == index
            && last.bold == style.bold
            && last.underline == style.underline
            && last.highlight == style.highlight
        {
            last.end += 1;
        } else {
            normalized.push(crate::StickerTextStyle {
                start: index,
                end: index + 1,
                ..style
            });
        }
    }
    let changed = *styles != normalized;
    *styles = normalized;
    changed
}

pub(crate) fn text_style_enabled(
    styles: &[crate::StickerTextStyle],
    range: std::ops::Range<usize>,
    kind: &str,
) -> bool {
    range.start < range.end
        && (range.start..range.end).all(|index| {
            styles
                .iter()
                .find(|style| style.start <= index && index < style.end)
                .is_some_and(|style| match kind {
                    "bold" => style.bold,
                    "underline" => style.underline,
                    "highlight" => style.highlight,
                    _ => false,
                })
        })
}

pub(crate) fn update_text_selection(
    selections: &mut std::collections::HashMap<String, (usize, usize)>,
    id: &str,
    has_focus: bool,
    range: Option<(usize, usize)>,
) {
    if has_focus && let Some((start, end)) = range {
        selections.insert(id.to_owned(), (start.min(end), start.max(end)));
    }
}

pub(crate) enum TextDragUpdate {
    None,
    Waiting,
    Active {
        start: usize,
        end: usize,
        pointer: egui::Pos2,
    },
    Released {
        source_id: String,
        target_id: String,
        start: usize,
        end: usize,
        pointer: egui::Pos2,
    },
}

pub(crate) fn update_text_drag(
    drag: &mut Option<crate::TextDragState>,
    sticker_id: &str,
    selection: Option<(usize, usize)>,
    pointer: Option<egui::Pos2>,
    pointer_inside: bool,
    cursor: Option<usize>,
    primary_pressed: bool,
    primary_down: bool,
    primary_released: bool,
    now: std::time::Instant,
) -> TextDragUpdate {
    update_text_drag_with_drop_target(
        drag,
        sticker_id,
        selection,
        pointer,
        pointer_inside,
        pointer_inside,
        cursor,
        primary_pressed,
        primary_down,
        primary_released,
        now,
    )
}

pub(crate) fn update_text_drag_with_drop_target(
    drag: &mut Option<crate::TextDragState>,
    sticker_id: &str,
    selection: Option<(usize, usize)>,
    pointer: Option<egui::Pos2>,
    pointer_inside: bool,
    drop_target_contains_pointer: bool,
    cursor: Option<usize>,
    primary_pressed: bool,
    primary_down: bool,
    primary_released: bool,
    now: std::time::Instant,
) -> TextDragUpdate {
    const LONG_PRESS: std::time::Duration = std::time::Duration::from_millis(500);
    const MOVE_TOLERANCE: f32 = 8.0;

    if primary_pressed
        && pointer_inside
        && let (Some((start, end)), Some(position), Some(cursor)) = (selection, pointer, cursor)
        && start < end
        && (start..=end).contains(&cursor)
    {
        *drag = Some(crate::TextDragState {
            sticker_id: sticker_id.to_owned(),
            start,
            end,
            pressed_at: now,
            origin: position,
            pointer: position,
            active: false,
        });
    }

    let Some(state) = drag.as_mut() else {
        return TextDragUpdate::None;
    };

    if primary_released {
        let result = if state.active && drop_target_contains_pointer {
            pointer.map(|pointer| TextDragUpdate::Released {
                source_id: state.sticker_id.clone(),
                target_id: sticker_id.to_owned(),
                start: state.start,
                end: state.end,
                pointer,
            })
        } else {
            None
        };
        if result.is_some() {
            *drag = None;
        }
        return result.unwrap_or(TextDragUpdate::None);
    }

    if state.sticker_id != sticker_id {
        return TextDragUpdate::None;
    }

    if !primary_down {
        *drag = None;
        return TextDragUpdate::None;
    }

    if let Some(position) = pointer {
        if !state.active && position.distance(state.origin) > MOVE_TOLERANCE {
            *drag = None;
            return TextDragUpdate::None;
        }
        state.pointer = position;
    }

    if !state.active && now.duration_since(state.pressed_at) >= LONG_PRESS {
        state.active = true;
    }

    if state.active {
        TextDragUpdate::Active {
            start: state.start,
            end: state.end,
            pointer: state.pointer,
        }
    } else {
        TextDragUpdate::Waiting
    }
}

pub(crate) fn paint_text_drag_preview(
    ui: &egui::Ui,
    text: &str,
    start: usize,
    end: usize,
    pointer: egui::Pos2,
    font: egui::FontId,
    color: egui::Color32,
) {
    let selected: String = text
        .chars()
        .skip(start)
        .take(end.saturating_sub(start))
        .collect();
    if selected.is_empty() {
        return;
    }
    let galley = ui.painter().layout_no_wrap(
        selected,
        egui::FontId::new(font.size * 1.15, font.family),
        color,
    );
    let padding = egui::vec2(9.0, 6.0);
    let rect = egui::Rect::from_min_size(
        pointer + egui::vec2(12.0, 12.0),
        galley.size() + padding * 2.0,
    );
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(8), ui_primary_container());
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(8),
        egui::Stroke::new(1.0, ui_primary()),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(rect.min + padding, galley, color);
}

pub(crate) fn reconcile_text_styles(
    old_text: &str,
    new_text: &str,
    styles: &mut Vec<crate::StickerTextStyle>,
) {
    let old_chars: Vec<char> = old_text.chars().collect();
    let new_chars: Vec<char> = new_text.chars().collect();
    let mut prefix = 0;
    while prefix < old_chars.len()
        && prefix < new_chars.len()
        && old_chars[prefix] == new_chars[prefix]
    {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old_chars.len().saturating_sub(prefix)
        && suffix < new_chars.len().saturating_sub(prefix)
        && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let old_styles = styles.clone();
    let style_at = |index: usize| {
        old_styles
            .iter()
            .find(|style| style.start <= index && index < style.end)
            .cloned()
            .unwrap_or_default()
    };
    let mut per_char = vec![crate::StickerTextStyle::default(); new_chars.len()];
    for index in 0..prefix {
        per_char[index] = style_at(index);
    }
    for index in 0..suffix {
        per_char[new_chars.len() - 1 - index] = style_at(old_chars.len() - 1 - index);
    }
    *styles = Vec::new();
    for (index, style) in per_char.into_iter().enumerate() {
        if style == crate::StickerTextStyle::default() {
            continue;
        }
        if let Some(last) = styles.last_mut()
            && last.end == index
            && last.bold == style.bold
            && last.underline == style.underline
            && last.highlight == style.highlight
        {
            last.end += 1;
        } else {
            styles.push(crate::StickerTextStyle {
                start: index,
                end: index + 1,
                ..style
            });
        }
    }
}

pub(crate) fn extract_text_range(
    text: &mut String,
    styles: &mut Vec<crate::StickerTextStyle>,
    start: usize,
    end: usize,
) -> Option<(String, Vec<crate::StickerTextStyle>)> {
    let mut chars: Vec<char> = text.chars().collect();
    let start = start.min(chars.len());
    let end = end.min(chars.len());
    if start >= end {
        return None;
    }

    let mut per_char = styles_per_character(chars.len(), styles);
    let extracted_text = chars[start..end].iter().collect();
    let extracted_styles = compress_text_styles(per_char[start..end].to_vec());
    chars.drain(start..end);
    per_char.drain(start..end);
    *text = chars.into_iter().collect();
    *styles = compress_text_styles(per_char);
    Some((extracted_text, extracted_styles))
}

pub(crate) fn append_positioned_text_to_body(
    text: &mut String,
    styles: &mut Vec<crate::StickerTextStyle>,
    block: &crate::StickerTextBlock,
) {
    let mut char_offset = text.chars().count();
    if !text.is_empty() {
        text.push('\n');
        char_offset += 1;
    }

    text.push_str(&block.text);
    for style in &block.styles {
        styles.push(crate::StickerTextStyle {
            start: style.start.saturating_add(char_offset),
            end: style.end.saturating_add(char_offset),
            bold: style.bold,
            underline: style.underline,
            highlight: style.highlight,
        });
    }
    styles.sort_by_key(|style| style.start);
}

pub(crate) fn move_positioned_text_range(
    sticker: &mut crate::Sticker,
    source_index: usize,
    start: usize,
    end: usize,
    position: [f32; 2],
) -> bool {
    let Some(source) = sticker.positioned_text.get_mut(source_index) else {
        return false;
    };
    let Some((text, styles)) = extract_text_range(&mut source.text, &mut source.styles, start, end)
    else {
        return false;
    };
    sticker.positioned_text.push(crate::StickerTextBlock {
        text,
        styles,
        x: position[0].clamp(0.0, 1.0),
        y: position[1].clamp(0.0, 1.0),
    });
    true
}

fn styles_per_character(
    char_count: usize,
    styles: &[crate::StickerTextStyle],
) -> Vec<crate::StickerTextStyle> {
    (0..char_count)
        .map(|index| {
            styles
                .iter()
                .find(|style| style.start <= index && index < style.end)
                .cloned()
                .unwrap_or_default()
        })
        .collect()
}

fn compress_text_styles(per_char: Vec<crate::StickerTextStyle>) -> Vec<crate::StickerTextStyle> {
    let mut styles: Vec<crate::StickerTextStyle> = Vec::new();
    for (index, style) in per_char.into_iter().enumerate() {
        if style == crate::StickerTextStyle::default() {
            continue;
        }
        if let Some(last) = styles.last_mut()
            && last.end == index
            && last.bold == style.bold
            && last.underline == style.underline
            && last.highlight == style.highlight
        {
            last.end += 1;
        } else {
            styles.push(crate::StickerTextStyle {
                start: index,
                end: index + 1,
                ..style
            });
        }
    }
    styles
}

pub(crate) fn sticker_text_layout_job(
    text: &str,
    styles: &[crate::StickerTextStyle],
    font: egui::FontId,
    color: egui::Color32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut run_start = 0;
    let mut previous_style = crate::StickerTextStyle::default();
    let chars: Vec<char> = text.chars().collect();
    for index in 0..=chars.len() {
        let style = if index < chars.len() {
            styles
                .iter()
                .find(|style| style.start <= index && index < style.end)
                .cloned()
                .unwrap_or_default()
        } else {
            crate::StickerTextStyle::default()
        };
        if index == 0 {
            previous_style = style;
            continue;
        }
        if style != previous_style || index == chars.len() {
            let segment: String = chars[run_start..index].iter().collect();
            if !segment.is_empty() {
                let font_id = if previous_style.bold {
                    egui::FontId::new(font.size, ui_font_medium())
                } else {
                    font.clone()
                };
                let mut format = egui::TextFormat {
                    font_id,
                    color,
                    ..Default::default()
                };
                if previous_style.underline {
                    format.underline = egui::Stroke::new(1.0, color);
                }
                if previous_style.highlight {
                    format.background = egui::Color32::from_rgba_unmultiplied(255, 213, 79, 120);
                    format.background_corner_radius = egui::CornerRadius::same(2);
                }
                job.append(&segment, 0.0, format);
            }
            run_start = index;
            previous_style = style;
        }
    }
    job
}

pub(crate) fn positioned_text_galley(
    ui: &egui::Ui,
    block: &crate::StickerTextBlock,
    font: egui::FontId,
    color: egui::Color32,
    wrap_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = sticker_text_layout_job(&block.text, &block.styles, font, color);
    job.wrap.max_width = wrap_width.max(1.0);
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

pub(crate) fn paint_sticker_arrow(
    painter: &egui::Painter,
    bounds: egui::Rect,
    arrow: &crate::StickerArrow,
    color: egui::Color32,
    zoom: f32,
) {
    let start = egui::pos2(
        bounds.left() + arrow.start[0] * bounds.width(),
        bounds.top() + arrow.start[1] * bounds.height(),
    );
    let end = egui::pos2(
        bounds.left() + arrow.end[0] * bounds.width(),
        bounds.top() + arrow.end[1] * bounds.height(),
    );
    let start_to_end = end - start;
    let direction = start_to_end.normalized();
    if !direction.is_finite() {
        return;
    }
    let width = 2.4 * zoom.max(0.65);
    let head = 10.0 * zoom.max(0.65);
    let arrow_direction = match arrow.style {
        crate::StickerArrowStyle::Straight => {
            painter.line_segment([start, end], egui::Stroke::new(width, color));
            direction
        }
        crate::StickerArrowStyle::Soft => {
            let side = egui::vec2(-direction.y, direction.x);
            let bend = (start_to_end.length() * 0.18).clamp(6.0, 30.0);
            let curve = [
                start,
                start + start_to_end * 0.32 + side * bend,
                end - start_to_end * 0.32 + side * bend,
                end,
            ];
            let mut previous = start;
            for index in 1..=32 {
                let point = cubic_bezier_point(curve, index as f32 / 32.0);
                painter.line_segment([previous, point], egui::Stroke::new(width, color));
                previous = point;
            }
            painter.circle_filled(start, width * 0.5, color);
            (end - curve[2]).normalized()
        }
    };
    if !arrow_direction.is_finite() {
        return;
    }
    let side = egui::vec2(-arrow_direction.y, arrow_direction.x);
    painter.line_segment(
        [end, end - arrow_direction * head + side * head * 0.55],
        egui::Stroke::new(width, color),
    );
    painter.line_segment(
        [end, end - arrow_direction * head - side * head * 0.55],
        egui::Stroke::new(width, color),
    );
}

pub(crate) fn sticker_content_rect(bounds: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(bounds.left() + 16.0, bounds.top() + 54.0),
        egui::pos2(bounds.right() - 16.0, bounds.bottom() - 38.0),
    )
    .intersect(bounds)
}

pub(crate) fn sticker_text_rect(bounds: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(bounds.left() + 16.0, bounds.top() + 86.0),
        egui::pos2(bounds.right() - 16.0, bounds.bottom() - 51.0),
    )
    .intersect(bounds)
}

pub(crate) fn pan_inertia_step(
    view_offset: egui::Vec2,
    velocity: egui::Vec2,
    zoom: f32,
    dt: f32,
) -> (egui::Vec2, egui::Vec2) {
    const FRICTION: f32 = 6.5;
    const STOP_SPEED: f32 = 12.0;
    let dt = dt.clamp(0.0, 0.05);
    let next_offset = view_offset - velocity * (dt / zoom.max(0.001));
    let next_velocity = velocity * (-FRICTION * dt).exp();
    (
        next_offset,
        if next_velocity.length() < STOP_SPEED {
            egui::Vec2::ZERO
        } else {
            next_velocity
        },
    )
}

pub(crate) fn sticker_drag_scale(velocity: egui::Vec2, wobble_phase: f32) -> egui::Vec2 {
    let speed = velocity.length();
    if speed < 0.001 {
        return egui::vec2(1.0, 1.0);
    }
    let direction = velocity / speed;
    let stretch = (speed * 0.0055).clamp(0.0, 0.06);
    let wobble = (speed / 6.0).clamp(0.0, 1.0) * 0.012 * wobble_phase.sin();
    egui::vec2(
        (1.0 + stretch * direction.x.abs() - stretch * 0.28 * direction.y.abs() + wobble)
            .clamp(0.94, 1.06),
        (1.0 + stretch * direction.y.abs() - stretch * 0.28 * direction.x.abs() + wobble)
            .clamp(0.94, 1.06),
    )
}

pub(crate) fn resize_sticker(
    sticker: &mut Sticker,
    delta: egui::Vec2,
    horizontal: f32,
    vertical: f32,
) {
    let old_width = sticker.width;
    let old_height = sticker.height;
    sticker.width = (old_width + f64::from(delta.x * horizontal)).clamp(160.0, 900.0);
    sticker.height = (old_height + f64::from(delta.y * vertical)).clamp(150.0, 900.0);
    if horizontal < 0.0 {
        sticker.x -= sticker.width - old_width;
    }
    if vertical < 0.0 {
        sticker.y -= sticker.height - old_height;
    }
}

pub(crate) fn sticker_drag_wobble_offset(velocity: egui::Vec2, wobble_phase: f32) -> egui::Vec2 {
    let speed = velocity.length();
    if speed < 0.001 {
        return egui::Vec2::ZERO;
    }

    let direction = velocity / speed;
    let amplitude = (speed / 6.0).clamp(0.0, 1.0) * 1.6 * wobble_phase.sin();
    egui::vec2(-direction.y, direction.x) * amplitude
}
