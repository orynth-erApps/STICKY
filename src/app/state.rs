use eframe::egui;
use mdns_sd::ServiceDaemon;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, Mutex, RwLock, atomic::AtomicBool},
};
use tokio::{runtime::Handle, sync::broadcast, task::JoinHandle};

pub(crate) const PASSWORD_DOTS_DURATION: f32 = 0.62;
pub(crate) const PASSWORD_DIALOG_ANIMATION_DURATION: f32 = 0.4;
pub(crate) const PASSWORD_DIALOG_EXIT_DURATION: f32 = 0.2;
pub(crate) const WORKSPACE_ENTRY_DURATION: f32 = 0.55;

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) inner: Arc<Inner>,
}

pub(crate) struct Inner {
    pub(crate) database: PathBuf,
    pub(crate) database_ready: AtomicBool,
    pub(crate) password_hash: RwLock<Option<String>>,
    pub(crate) room_password_hash: RwLock<Option<String>>,
    pub(crate) shared_room: RwLock<Option<SharedRoom>>,
    pub(crate) tokens: Mutex<HashSet<String>>,
    pub(crate) updates: broadcast::Sender<String>,
    pub(crate) lan_enabled: AtomicBool,
    pub(crate) mdns: Mutex<Option<ServiceDaemon>>,
    pub(crate) server_task: Mutex<Option<JoinHandle<()>>>,
}

#[derive(Clone, Debug)]
pub(crate) struct SharedRoom {
    pub(crate) name: String,
    pub(crate) project_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct Project {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) description: String,
    pub(crate) created_at: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceView {
    Board,
    Projects,
    Favorites,
    RecentProjects,
    History,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EntryScreen {
    Welcome,
    Projects,
    Join,
}

#[derive(Clone)]
pub(crate) struct ProjectSummary {
    pub(crate) project: Project,
    pub(crate) sticker_count: Option<usize>,
    pub(crate) preview: Vec<ProjectPreviewSticker>,
    pub(crate) is_favorite: bool,
    pub(crate) last_opened_at: i64,
}

#[derive(Clone)]
pub(crate) struct ProjectPreviewSticker {
    pub(crate) title: String,
    pub(crate) color: String,
    pub(crate) shape: String,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) struct Sticker {
    pub(crate) id: String,
    pub(crate) project_id: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) color: String,
    pub(crate) shape: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) group_name: String,
    #[serde(default = "default_sticker_marker")]
    pub(crate) marker: String,
    #[serde(default)]
    pub(crate) marker_text: String,
    #[serde(default = "default_sticker_marker_icon")]
    pub(crate) marker_icon: String,
    #[serde(default)]
    pub(crate) strokes: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub(crate) text_styles: Vec<StickerTextStyle>,
    #[serde(default)]
    pub(crate) positioned_text: Vec<StickerTextBlock>,
    #[serde(default)]
    pub(crate) note_arrows: Vec<StickerArrow>,
    #[serde(default)]
    pub(crate) image_data: Option<String>,
    #[serde(default)]
    pub(crate) locked: bool,
    pub(crate) updated_at: i64,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct PasswordInput {
    pub(crate) password: String,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct ProjectInput {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) description: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub(crate) struct StickerInput {
    #[serde(default)]
    pub(crate) id: Option<String>,
    pub(crate) project_id: String,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) color: String,
    pub(crate) shape: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) group_name: String,
    #[serde(default = "default_sticker_marker")]
    pub(crate) marker: String,
    #[serde(default)]
    pub(crate) marker_text: String,
    #[serde(default = "default_sticker_marker_icon")]
    pub(crate) marker_icon: String,
    #[serde(default)]
    pub(crate) strokes: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub(crate) text_styles: Vec<StickerTextStyle>,
    #[serde(default)]
    pub(crate) positioned_text: Vec<StickerTextBlock>,
    #[serde(default)]
    pub(crate) note_arrows: Vec<StickerArrow>,
    #[serde(default)]
    pub(crate) image_data: Option<String>,
    #[serde(default)]
    pub(crate) locked: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq, Eq)]
pub(crate) struct StickerTextStyle {
    pub(crate) start: usize,
    pub(crate) end: usize,
    #[serde(default)]
    pub(crate) bold: bool,
    #[serde(default)]
    pub(crate) underline: bool,
    #[serde(default)]
    pub(crate) highlight: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub(crate) struct StickerTextBlock {
    pub(crate) text: String,
    #[serde(default)]
    pub(crate) styles: Vec<StickerTextStyle>,
    #[serde(default)]
    pub(crate) x: f32,
    #[serde(default)]
    pub(crate) y: f32,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub(crate) struct StickerArrow {
    pub(crate) start: [f32; 2],
    pub(crate) end: [f32; 2],
    #[serde(default)]
    pub(crate) style: StickerArrowStyle,
}

pub(crate) struct TextDragState {
    pub(crate) sticker_id: String,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) pressed_at: std::time::Instant,
    pub(crate) origin: egui::Pos2,
    pub(crate) pointer: egui::Pos2,
    pub(crate) active: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum StickerArrowStyle {
    #[default]
    Straight,
    Soft,
}

pub(crate) fn default_sticker_marker() -> String {
    "none".to_owned()
}

pub(crate) fn default_sticker_marker_icon() -> String {
    "!".to_owned()
}

pub(crate) fn valid_sticker_marker(marker: &str) -> bool {
    matches!(
        marker,
        "none" | "important" | "idea" | "question" | "todo" | "custom"
    )
}

pub(crate) fn valid_sticker_marker_icon(icon: &str) -> bool {
    matches!(icon, "!" | "?" | "✓" | "★" | "●" | "✦")
}

pub(crate) fn sticker_marker_label(marker: &str, marker_text: &str) -> Option<String> {
    match marker {
        "important" => Some("Важно".to_owned()),
        "idea" => Some("Идея".to_owned()),
        "question" => Some("Вопрос".to_owned()),
        "todo" => Some("Задача".to_owned()),
        "custom" if !marker_text.trim().is_empty() => Some(marker_text.trim().to_owned()),
        _ => None,
    }
}

pub(crate) fn sticker_marker_symbol<'a>(marker: &str, custom_icon: &'a str) -> Option<&'a str> {
    match marker {
        "important" => Some("!"),
        "idea" => Some("💡"),
        "question" => Some("?"),
        "todo" => Some("✓"),
        "custom" => Some(custom_icon),
        _ => None,
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub(crate) struct BoardConnection {
    pub(crate) from_sticker: String,
    pub(crate) to_sticker: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub(crate) struct NoteComment {
    pub(crate) id: String,
    pub(crate) sticker_id: String,
    pub(crate) author_id: String,
    pub(crate) author: String,
    pub(crate) body: String,
    pub(crate) created_at: i64,
}

pub(crate) fn unread_note_comment_count(
    comments: &[NoteComment],
    reader_id: &str,
    read_comment_ids: &HashSet<String>,
) -> usize {
    comments
        .iter()
        .filter(|comment| comment.author_id != reader_id && !read_comment_ids.contains(&comment.id))
        .count()
}

#[derive(Deserialize, Serialize)]
pub(crate) struct NoteCommentInput {
    pub(crate) author_id: String,
    pub(crate) author: String,
    pub(crate) body: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub(crate) struct CommentAuthor {
    pub(crate) author_id: String,
    pub(crate) name: String,
}

pub(crate) const DUPLICATE_COMMENT_AUTHOR_ERROR: &str =
    "Это имя автора уже используется в проекте.";

pub(crate) fn normalize_comment_author(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[derive(Deserialize, Serialize)]
pub(crate) struct DrawingInput {
    pub(crate) image_data: String,
}

#[derive(Deserialize)]
pub(crate) struct TokenQuery {
    pub(crate) token: String,
}

#[derive(Serialize, Clone)]
pub(crate) struct Peer {
    pub(crate) name: String,
    pub(crate) address: String,
    pub(crate) port: u16,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub(crate) struct DrawingData {
    pub(crate) strokes: Vec<Vec<[f32; 2]>>,
    #[serde(default)]
    pub(crate) connections: Vec<BoardConnection>,
}

#[derive(Clone)]
pub(crate) struct BoardSnapshot {
    pub(crate) project_id: String,
    pub(crate) stickers: Vec<Sticker>,
    pub(crate) drawing: DrawingData,
}

pub(crate) fn board_snapshot_bytes(snapshot: &BoardSnapshot) -> usize {
    snapshot
        .stickers
        .iter()
        .map(|sticker| {
            sticker.title.len()
                + sticker.body.len()
                + sticker.group_name.len()
                + sticker.image_data.as_ref().map_or(0, String::len)
                + sticker.text_styles.len() * std::mem::size_of::<StickerTextStyle>()
                + sticker
                    .positioned_text
                    .iter()
                    .map(|block| {
                        block.text.len()
                            + block.styles.len() * std::mem::size_of::<StickerTextStyle>()
                    })
                    .sum::<usize>()
                + sticker.note_arrows.len() * std::mem::size_of::<StickerArrow>()
                + sticker
                    .strokes
                    .iter()
                    .map(|stroke| stroke.len() * std::mem::size_of::<[f32; 2]>())
                    .sum::<usize>()
        })
        .sum::<usize>()
        + snapshot
            .drawing
            .strokes
            .iter()
            .map(|stroke| stroke.len() * std::mem::size_of::<[f32; 2]>())
            .sum::<usize>()
        + snapshot.drawing.connections.len() * std::mem::size_of::<BoardConnection>()
}

#[derive(Clone, Default)]
pub(crate) struct BoardClipboard {
    pub(crate) stickers: Vec<Sticker>,
    pub(crate) connections: Vec<BoardConnection>,
}

#[derive(Deserialize)]
pub(crate) struct DrawingResponse {
    pub(crate) image_data: Option<String>,
}

#[derive(Deserialize)]
pub(crate) struct LoginResponse {
    pub(crate) token: String,
}

#[derive(Clone)]
pub(crate) struct RemoteSession {
    pub(crate) base_url: String,
    pub(crate) token: String,
}

pub(crate) enum RemoteUpdate {
    Projects(Vec<Project>),
    Stickers(Vec<Sticker>),
    Drawing(DrawingData),
    Comments {
        sticker_id: String,
        comments: Vec<NoteComment>,
    },
}

pub(crate) struct RemoteWorkspace {
    pub(crate) session: RemoteSession,
    pub(crate) projects: Vec<Project>,
}

pub(crate) enum UiEvent {
    Peers(Result<Vec<Peer>, String>),
    Lan(Result<String, String>),
    LanStopped(Result<(), String>),
    Connected(Result<RemoteWorkspace, String>),
    ProjectLoaded {
        project_id: String,
        result: Result<(Vec<Sticker>, DrawingData), String>,
    },
    LocalProjectLoaded {
        project_id: String,
        result: Result<(Vec<Sticker>, DrawingData), String>,
    },
    ExportComplete(Result<PathBuf, String>),
    CommentsLoaded {
        sticker_id: String,
        result: Result<Vec<NoteComment>, String>,
    },
    CommentAdded {
        sticker_id: String,
        result: Result<NoteComment, String>,
    },
}

pub(crate) struct StickyApp {
    pub(crate) state: AppState,
    pub(crate) runtime: Handle,
    pub(crate) app_logo_texture: egui::TextureHandle,
    pub(crate) undo_icon_texture: egui::TextureHandle,
    pub(crate) redo_icon_texture: egui::TextureHandle,
    pub(crate) marker_bulb_texture: egui::TextureHandle,
    pub(crate) locked_badge_texture: egui::TextureHandle,
    pub(crate) minimalist_style_texture: egui::TextureHandle,
    pub(crate) terminal_style_texture: egui::TextureHandle,
    pub(crate) toolbar_export_separator_x: Option<f32>,
    pub(crate) comment_author: String,
    pub(crate) saved_comment_author: String,
    pub(crate) comment_author_id: String,
    pub(crate) comment_dialog_sticker: Option<(String, String)>,
    pub(crate) note_comments: Vec<NoteComment>,
    pub(crate) comment_preview_cache: HashMap<String, Vec<NoteComment>>,
    pub(crate) comment_preview_errors: HashMap<String, String>,
    pub(crate) comment_preview_loading: HashSet<String>,
    pub(crate) comment_preview_refreshed_at: HashMap<String, std::time::Instant>,
    pub(crate) comment_read_cache: HashMap<String, HashSet<String>>,
    pub(crate) comment_read_errors: HashMap<String, String>,
    pub(crate) comment_draft: String,
    pub(crate) comments_loading: bool,
    pub(crate) comment_submit_pending: bool,
    pub(crate) comment_refreshed_at: Option<std::time::Instant>,
    pub(crate) comment_watch: Arc<Mutex<Option<String>>>,
    pub(crate) authenticated: bool,
    pub(crate) password: String,
    pub(crate) session_project_password: Option<String>,
    pub(crate) pending_project_id: Option<String>,
    pub(crate) project_name: String,
    pub(crate) project_details_id: Option<String>,
    pub(crate) project_description_draft: String,
    pub(crate) show_project_creator: bool,
    pub(crate) show_room_creator: bool,
    pub(crate) room_name: String,
    pub(crate) room_password: String,
    pub(crate) room_project_id: Option<String>,
    pub(crate) room_project_creation_pending: bool,
    pub(crate) share_after_room_setup: bool,
    pub(crate) dashboard_join_open: bool,
    pub(crate) editing_project: Option<String>,
    pub(crate) pending_project_delete: Option<Project>,
    pub(crate) projects: Vec<Project>,
    pub(crate) project_summaries: Vec<ProjectSummary>,
    pub(crate) project_summaries_dirty: bool,
    pub(crate) selected_project: Option<String>,
    pub(crate) stickers: Vec<Sticker>,
    pub(crate) selected_stickers: HashSet<String>,
    pub(crate) text_selections: HashMap<String, (usize, usize)>,
    pub(crate) positioned_text_selections: HashMap<(String, usize), (usize, usize)>,
    pub(crate) active_positioned_text: Option<(String, usize)>,
    pub(crate) positioned_text_drag: Option<(String, usize)>,
    pub(crate) active_positioned_text_drag: Option<TextDragState>,
    pub(crate) active_text_drag: Option<TextDragState>,
    pub(crate) text_move_mode: bool,
    pub(crate) pending_edits: HashSet<String>,
    pub(crate) search_query: String,
    pub(crate) undo_stack: Vec<BoardSnapshot>,
    pub(crate) redo_stack: Vec<BoardSnapshot>,
    pub(crate) clipboard: BoardClipboard,
    pub(crate) export_path: Option<PathBuf>,
    pub(crate) export_restore_view: Option<(f32, egui::Vec2)>,
    pub(crate) export_selection_only: bool,
    pub(crate) export_screenshot_requested: bool,
    pub(crate) inspector_layers: bool,
    pub(crate) history: Vec<String>,
    pub(crate) workspace_view: WorkspaceView,
    pub(crate) drawing_mode: bool,
    pub(crate) drawing_sticker: Option<String>,
    pub(crate) strokes: Vec<Vec<[f32; 2]>>,
    pub(crate) connections: Vec<BoardConnection>,
    pub(crate) current_arrow: Option<([f32; 2], [f32; 2])>,
    pub(crate) current_stroke: Vec<[f32; 2]>,
    pub(crate) current_sticker_stroke: Vec<[f32; 2]>,
    pub(crate) dark_theme: bool,
    pub(crate) language: crate::UiLanguage,
    pub(crate) auth_preview_tab: usize,
    pub(crate) auth_preview_changed_at: std::time::Instant,
    pub(crate) auth_preview_initialized: bool,
    pub(crate) show_grid: bool,
    pub(crate) show_minimap: bool,
    pub(crate) eraser_mode: bool,
    pub(crate) eraser_gesture_changed: bool,
    pub(crate) note_arrow_mode: Option<String>,
    pub(crate) pending_note_arrow: Option<(String, [f32; 2], [f32; 2])>,
    pub(crate) connector_mode: bool,
    pub(crate) connecting_from: Option<String>,
    pub(crate) view_offset: egui::Vec2,
    pub(crate) pan_active: bool,
    pub(crate) pan_velocity: egui::Vec2,
    pub(crate) zoom: f32,
    pub(crate) render_zoom: f32,
    pub(crate) zoom_animation: Option<(f32, std::time::Instant)>,
    pub(crate) note_arrow_style: StickerArrowStyle,
    pub(crate) zoom_anchor: Option<(egui::Pos2, egui::Vec2)>,
    pub(crate) show_password: bool,
    pub(crate) auth_error: Option<String>,
    pub(crate) database_unlocked: bool,
    pub(crate) database_exists: bool,
    pub(crate) database_unlock_error: Option<String>,
    pub(crate) changing_database_password: bool,
    pub(crate) new_database_password: String,
    pub(crate) confirm_database_password: String,
    pub(crate) database_unlock_task: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub(crate) database_unlock_started_at: Option<std::time::Instant>,
    pub(crate) database_unlock_screen_started_at: Option<std::time::Instant>,
    pub(crate) database_unlock_transition_started_at: Option<std::time::Instant>,
    pub(crate) create_new_password_clicked_at: Option<std::time::Instant>,
    pub(crate) login_transition_started_at: Option<std::time::Instant>,
    pub(crate) login_password_dot_count: usize,
    pub(crate) startup_at: std::time::Instant,
    pub(crate) loading: Option<String>,
    pub(crate) loading_project: bool,
    pub(crate) message: Option<(String, std::time::Instant)>,
    pub(crate) lan_address: Option<String>,
    pub(crate) peers: Vec<Peer>,
    pub(crate) joining_peer: Option<Peer>,
    pub(crate) manual_peer_address: String,
    pub(crate) peer_password: String,
    pub(crate) entry_screen: EntryScreen,
    pub(crate) editing_sticker: Option<String>,
    pub(crate) active_drag: Option<String>,
    pub(crate) active_resize: Option<String>,
    pub(crate) drag_velocity: egui::Vec2,
    pub(crate) drag_wobble_phase: f32,
    pub(crate) settle_effect: Option<(String, std::time::Instant, egui::Vec2, f32)>,
    pub(crate) sticker_appear_effect: Option<(String, std::time::Instant)>,
    pub(crate) remote: Option<RemoteSession>,
    pub(crate) local_projects: Vec<Project>,
    pub(crate) local_project_id: Option<String>,
    pub(crate) local_stickers: Vec<Sticker>,
    pub(crate) remote_updates_tx: std::sync::mpsc::Sender<RemoteUpdate>,
    pub(crate) remote_updates_rx: std::sync::mpsc::Receiver<RemoteUpdate>,
    pub(crate) ui_events_tx: std::sync::mpsc::Sender<UiEvent>,
    pub(crate) ui_events_rx: std::sync::mpsc::Receiver<UiEvent>,
    pub(crate) websocket_task: Option<JoinHandle<()>>,
    pub(crate) egui_ctx: Option<egui::Context>,
    pub(crate) sticker_textures: HashMap<String, Result<egui::TextureHandle, String>>,
}
