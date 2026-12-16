use crate::*;

fn create_test_project(database: &std::path::Path) -> Project {
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name: "Test board".to_owned(),
        description: String::new(),
        created_at: now(),
    };
    create_project_db(database, &project).expect("create test project");
    project
}

fn wait_for_project_load(app: &mut StickyApp, runtime: &tokio::runtime::Runtime) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.loading.is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "local project load did not finish"
        );
        runtime.block_on(async {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        });
        app.process_ui_events();
    }
}

fn wait_for_database_unlock(app: &mut StickyApp) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.database_unlock_task.is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "local storage unlock did not finish"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        app.poll_database_unlock_task();
    }
}

fn test_sticker() -> Sticker {
    Sticker {
        id: "sticker".into(),
        project_id: "project".into(),
        title: String::new(),
        body: String::new(),
        color: "#FFFFFF".into(),
        shape: "rounded".into(),
        x: 100.0,
        y: 200.0,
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
fn interface_language_is_saved_and_defaults_to_english() {
    let database = std::env::temp_dir().join(format!("sticky-language-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    assert_eq!(
        load_ui_language_db(&database).expect("load default language"),
        UiLanguage::English
    );

    save_ui_language_db(&database, UiLanguage::Russian).expect("save language");
    assert_eq!(
        load_ui_language_db(&database).expect("load saved language"),
        UiLanguage::Russian
    );

    let _ = std::fs::remove_file(&database);
}

#[test]
fn interface_style_is_saved_and_defaults_to_minimalist() {
    let database = std::env::temp_dir().join(format!("sticky-style-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    assert_eq!(
        load_ui_style_db(&database).expect("load default style"),
        UiStyle::Minimalist
    );

    for style in [UiStyle::Terminal, UiStyle::Minimalist, UiStyle::LumaGlass] {
        save_ui_style_db(&database, style).expect("save interface style");
        assert_eq!(
            load_ui_style_db(&database).expect("load saved style"),
            style
        );
    }
    let connection = rusqlite::Connection::open(&database).expect("open style database");
    connection
        .execute(
            "INSERT OR REPLACE INTO app_settings(key, value) VALUES ('ui_style', 'material3')",
            [],
        )
        .expect("save legacy style value");
    assert_eq!(
        load_ui_style_db(&database).expect("load legacy style"),
        UiStyle::Minimalist
    );
    drop(connection);

    let _ = std::fs::remove_file(&database);
}

#[test]
fn style_selector_icons_are_embedded_square_images() {
    for icon in [
        include_bytes!("../assets/style_minimalist.png").as_slice(),
        include_bytes!("../assets/style_terminal.png").as_slice(),
    ] {
        let image = image::load_from_memory(icon).expect("decode style icon");
        assert_eq!(image.width(), image.height());
    }
}

#[test]
fn appearance_preferences_persist_before_database_unlock() {
    let directory = std::env::temp_dir().join(format!("sticky-ui-preferences-{}", Uuid::new_v4()));
    let database = directory.join("sticky.sqlite3");
    assert_eq!(
        load_ui_preferences_file(&database).expect("load missing preferences"),
        None
    );

    save_ui_preferences_file(&database, UiStyle::LumaGlass, false, false)
        .expect("save appearance preferences");
    assert_eq!(
        load_ui_preferences_file(&database).expect("load saved preferences"),
        Some(UiPreferences {
            style: UiStyle::LumaGlass,
            dark_theme: false,
            luma_glass_effects_enabled: false,
        })
    );

    std::fs::write(
        database.with_file_name("ui-preferences.json"),
        br#"{"style":"luma_glass","dark_theme":true}"#,
    )
    .expect("write preferences from an older version");
    let legacy_preferences = load_ui_preferences_file(&database).expect("load older preferences");
    assert_eq!(
        legacy_preferences.map(|preferences| preferences.luma_glass_effects_enabled),
        Some(true)
    );

    std::fs::remove_file(directory.join("ui-preferences.json")).expect("remove preferences file");
    std::fs::remove_dir(&directory).expect("remove preferences test directory");
}

#[test]
fn note_comments_persist_and_are_removed_with_their_sticker() {
    let database = std::env::temp_dir().join(format!("sticky-comments-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let mut sticker = test_sticker();
    sticker.project_id = project.id;
    create_sticker_db(&database, &sticker).expect("create sticker");

    save_comment_author_db(&database, "  Amir  ").expect("save author");
    assert_eq!(
        load_comment_author_db(&database).expect("load author"),
        "Amir"
    );
    let author_id = load_or_create_comment_author_id_db(&database).expect("load author id");
    assert_eq!(
        load_or_create_comment_author_id_db(&database).expect("load stable author id"),
        author_id
    );
    let comment = add_note_comment_db(
        &database,
        &sticker.id,
        &author_id,
        "Amir",
        "A useful thought",
    )
    .expect("add comment");
    assert_eq!(
        load_note_comments_db(&database, &sticker.id).expect("load comments"),
        vec![comment]
    );
    assert_eq!(
        add_note_comment_db(
            &database,
            &sticker.id,
            "another-device",
            " amir ",
            "duplicate"
        ),
        Err(DUPLICATE_COMMENT_AUTHOR_ERROR.to_owned())
    );
    add_note_comment_db(&database, &sticker.id, &author_id, "Amir", "A follow-up")
        .expect("same author can comment again");

    delete_sticker_db(&database, &sticker.id).expect("delete sticker");
    assert!(
        load_note_comments_db(&database, &sticker.id)
            .expect("load comments after delete")
            .is_empty()
    );

    let _ = std::fs::remove_file(database);
}

#[test]
fn comment_read_receipts_persist_and_count_only_unread_comments_from_others() {
    let database =
        std::env::temp_dir().join(format!("sticky-comment-reads-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let mut sticker = test_sticker();
    sticker.project_id = project.id;
    create_sticker_db(&database, &sticker).expect("create sticker");

    let read_comment = add_note_comment_db(
        &database,
        &sticker.id,
        "other-1",
        "Other One",
        "Already read",
    )
    .expect("add read comment");
    let own_comment = add_note_comment_db(&database, &sticker.id, "reader", "Reader", "My comment")
        .expect("add own comment");
    add_note_comment_db(
        &database,
        &sticker.id,
        "other-2",
        "Other Two",
        "Still unread",
    )
    .expect("add unread comment");

    mark_note_comments_read_db(
        &database,
        "reader",
        &sticker.id,
        &[read_comment.id.clone(), own_comment.id.clone()],
    )
    .expect("mark comments read");
    let read_ids =
        load_comment_read_ids_db(&database, "reader", &sticker.id).expect("load read receipts");
    let comments = load_note_comments_db(&database, &sticker.id).expect("load comments");

    assert_eq!(unread_note_comment_count(&comments, "reader", &read_ids), 1);

    let _ = std::fs::remove_file(database);
}

#[test]
fn local_project_password_is_reused_only_for_current_session() {
    let database =
        std::env::temp_dir().join(format!("sticky-local-dashboard-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize local dashboard database");
    let project = create_test_project(&database);
    let second_project = create_test_project(&database);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("create test runtime");
    let (updates, _) = tokio::sync::broadcast::channel(8);
    let state = AppState {
        inner: std::sync::Arc::new(Inner {
            database: database.clone(),
            database_ready: std::sync::atomic::AtomicBool::new(false),
            password_hash: std::sync::RwLock::new(None),
            room_password_hash: std::sync::RwLock::new(None),
            shared_room: std::sync::RwLock::new(None),
            tokens: std::sync::Mutex::new(std::collections::HashSet::new()),
            updates,
            lan_enabled: std::sync::atomic::AtomicBool::new(false),
            mdns: std::sync::Mutex::new(None),
            server_task: std::sync::Mutex::new(None),
        }),
    };
    let egui_ctx = egui::Context::default();
    let app_logo_texture = egui_ctx.load_texture(
        "test-sticky-logo",
        egui::ColorImage::filled([1, 1], egui::Color32::WHITE),
        egui::TextureOptions::LINEAR,
    );
    let history_icon_texture = egui_ctx.load_texture(
        "test-history-icon",
        egui::ColorImage::filled([1, 1], egui::Color32::WHITE),
        egui::TextureOptions::LINEAR,
    );
    let mut app = StickyApp::new(
        state,
        runtime.handle().clone(),
        app_logo_texture,
        history_icon_texture.clone(),
        history_icon_texture.clone(),
        history_icon_texture.clone(),
        history_icon_texture.clone(),
        history_icon_texture.clone(),
        history_icon_texture,
    );
    assert!(!app.database_unlocked);
    app.password = "project-pass-123".to_owned();
    app.unlock_local_storage();
    wait_for_database_unlock(&mut app);
    assert!(app.database_unlocked);
    assert!(app.authenticated);
    assert!(matches!(app.workspace_view, WorkspaceView::Projects));
    assert_eq!(app.projects.len(), 2);
    assert!(!app.show_room_creator);
    assert!(
        app.state
            .inner
            .room_password_hash
            .read()
            .expect("read room password")
            .is_none()
    );
    assert_eq!(
        app.state
            .inner
            .password_hash
            .read()
            .expect("read local projects password")
            .as_ref(),
        Some(
            &load_local_password_hash_db(&database)
                .expect("load startup password")
                .expect("startup password is configured")
        )
    );
    app.open_dashboard_project(project.id.clone());
    assert!(!app.authenticated);
    assert_eq!(app.pending_project_id.as_deref(), Some(project.id.as_str()));
    app.password = "project-pass-123".to_owned();
    app.authenticate();
    assert!(app.authenticated);
    wait_for_project_load(&mut app, &runtime);
    assert_eq!(
        app.session_project_password.as_deref(),
        Some("project-pass-123")
    );
    assert!(matches!(app.workspace_view, WorkspaceView::Board));
    assert!(app.pending_project_id.is_none());
    assert!(!app.show_room_creator);
    assert!(app.lan_address.is_none());
    assert!(
        !app.state
            .inner
            .lan_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    );
    let project_password_hash = app
        .state
        .inner
        .password_hash
        .read()
        .expect("read project password")
        .clone()
        .expect("project password is configured");
    assert_eq!(
        load_local_password_hash_db(&database).expect("load persisted project password"),
        Some(project_password_hash.clone())
    );
    app.prepare_shared_room_for_project(&project.id)
        .expect("reuse project password for the room");
    assert!(
        app.state
            .inner
            .room_password_hash
            .read()
            .expect("read configured room password")
            .as_ref()
            == Some(&project_password_hash)
    );
    assert_eq!(
        app.state
            .inner
            .shared_room
            .read()
            .expect("read configured room")
            .as_ref()
            .map(|room| room.project_id.as_str()),
        Some(project.id.as_str())
    );
    app.exit_project();
    assert!(matches!(app.workspace_view, WorkspaceView::Projects));
    app.open_dashboard_project(second_project.id.clone());
    assert!(!app.authenticated);
    assert_eq!(app.password, "project-pass-123");
    app.authenticate();
    assert!(app.authenticated);
    wait_for_project_load(&mut app, &runtime);
    assert_eq!(
        app.selected_project.as_deref(),
        Some(second_project.id.as_str())
    );
    app.exit_project();
    let (restart_updates, _) = tokio::sync::broadcast::channel(8);
    let restarted_state = AppState {
        inner: std::sync::Arc::new(Inner {
            database: database.clone(),
            database_ready: std::sync::atomic::AtomicBool::new(false),
            password_hash: std::sync::RwLock::new(None),
            room_password_hash: std::sync::RwLock::new(None),
            shared_room: std::sync::RwLock::new(None),
            tokens: std::sync::Mutex::new(std::collections::HashSet::new()),
            updates: restart_updates,
            lan_enabled: std::sync::atomic::AtomicBool::new(false),
            mdns: std::sync::Mutex::new(None),
            server_task: std::sync::Mutex::new(None),
        }),
    };
    let mut restarted_app = StickyApp::new(
        restarted_state,
        runtime.handle().clone(),
        app.app_logo_texture.clone(),
        app.undo_icon_texture.clone(),
        app.redo_icon_texture.clone(),
        app.marker_bulb_texture.clone(),
        app.locked_badge_texture.clone(),
        app.minimalist_style_texture.clone(),
        app.terminal_style_texture.clone(),
    );
    assert!(!restarted_app.database_unlocked);
    assert!(restarted_app.authenticated);
    assert!(restarted_app.session_project_password.is_none());
    restarted_app.password = "project-pass-123".to_owned();
    restarted_app.unlock_local_storage();
    wait_for_database_unlock(&mut restarted_app);
    assert!(restarted_app.database_unlocked);
    assert_eq!(
        restarted_app
            .state
            .inner
            .password_hash
            .read()
            .expect("read password after restart")
            .as_ref(),
        Some(&project_password_hash)
    );
    restarted_app.open_dashboard_project(second_project.id.clone());
    assert!(!restarted_app.authenticated);
    restarted_app.password = "wrong-project-pass".to_owned();
    restarted_app.authenticate();
    assert!(!restarted_app.authenticated);
    assert!(restarted_app.auth_error.is_some());
    restarted_app.password = "project-pass-123".to_owned();
    restarted_app.authenticate();
    assert!(restarted_app.authenticated);
    wait_for_project_load(&mut restarted_app, &runtime);
    assert_eq!(
        restarted_app.selected_project.as_deref(),
        Some(second_project.id.as_str())
    );
    drop(restarted_app);

    let workspace = RemoteWorkspace {
        session: RemoteSession {
            base_url: "http://127.0.0.1:43651".to_owned(),
            token: "session-token".to_owned(),
        },
        projects: Vec::new(),
    };
    assert!(
        app.ui_events_tx
            .send(UiEvent::Connected(Ok(workspace)))
            .is_ok()
    );

    app.process_ui_events();
    assert!(app.authenticated);
    assert!(app.remote.is_some());

    app.leave_remote();
    assert!(app.authenticated);
    assert!(matches!(app.workspace_view, WorkspaceView::Projects));
    assert!(app.remote.is_none());
    drop(app);
    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn shared_room_limits_project_access_to_its_selected_board() {
    let (updates, _) = tokio::sync::broadcast::channel(8);
    let state = AppState {
        inner: std::sync::Arc::new(Inner {
            database: std::path::PathBuf::new(),
            database_ready: std::sync::atomic::AtomicBool::new(true),
            password_hash: std::sync::RwLock::new(None),
            room_password_hash: std::sync::RwLock::new(None),
            shared_room: std::sync::RwLock::new(Some(SharedRoom {
                name: "Team ideas".to_owned(),
                project_id: "shared-project".to_owned(),
            })),
            tokens: std::sync::Mutex::new(std::collections::HashSet::new()),
            updates,
            lan_enabled: std::sync::atomic::AtomicBool::new(false),
            mdns: std::sync::Mutex::new(None),
            server_task: std::sync::Mutex::new(None),
        }),
    };

    assert!(network::ensure_shared_project(&state, "shared-project").is_ok());
    let response = network::ensure_shared_project(&state, "private-project")
        .expect_err("other projects must not be visible in the room");
    assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);

    state
        .inner
        .lan_enabled
        .store(true, std::sync::atomic::Ordering::Relaxed);
    state
        .inner
        .tokens
        .lock()
        .expect("lock session tokens")
        .insert("connected-client".to_owned());
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("create test runtime");
    runtime
        .block_on(network::disable_lan_for_state(state.clone()))
        .expect("stop shared room");
    assert!(
        !state
            .inner
            .lan_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    );
    assert!(
        state
            .inner
            .tokens
            .lock()
            .expect("lock stopped session tokens")
            .is_empty()
    );
}

#[test]
fn radmin_vpn_address_is_preferred_and_share_url_can_be_entered_directly() {
    let physical_ip = "192.168.1.10".parse().expect("parse physical IPv4");
    let radmin_ip = "26.45.12.8"
        .parse::<std::net::IpAddr>()
        .expect("parse Radmin IPv4");
    let radmin_ipv4 = "26.45.12.8"
        .parse::<std::net::Ipv4Addr>()
        .expect("parse Radmin IPv4");
    assert_eq!(
        preferred_lan_ipv4_address([physical_ip, radmin_ip]),
        Some(radmin_ip)
    );
    assert_eq!(parse_peer_ipv4_address(" 26.45.12.8 "), Some(radmin_ipv4));
    assert_eq!(
        parse_peer_ipv4_address("http://26.45.12.8:43651"),
        Some(radmin_ipv4)
    );
    assert_eq!(parse_peer_ipv4_address("http://26.45.12.8:1234"), None);
}

#[test]
fn resizing_from_top_left_keeps_opposite_corner_fixed() {
    let mut sticker = test_sticker();
    resize_sticker(&mut sticker, egui::vec2(-20.0, -30.0), -1.0, -1.0);
    assert_eq!((sticker.x, sticker.y), (80.0, 170.0));
    assert_eq!((sticker.width, sticker.height), (260.0, 230.0));
}

#[test]
fn resizing_respects_minimum_dimensions() {
    let mut sticker = test_sticker();
    resize_sticker(&mut sticker, egui::vec2(200.0, 200.0), -1.0, -1.0);
    assert_eq!((sticker.width, sticker.height), (160.0, 150.0));
    assert_eq!((sticker.x, sticker.y), (180.0, 250.0));
}

#[test]
fn restoring_board_snapshot_replaces_stickers_and_drawing_atomically() {
    let database = std::env::temp_dir().join(format!("sticky-undo-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = Project {
        id: "project".into(),
        name: "Test".into(),
        description: String::new(),
        created_at: 0,
    };
    create_project_db(&database, &project).expect("create project");
    let mut existing = test_sticker();
    existing.id = "existing".into();
    existing.project_id = project.id.clone();
    create_sticker_db(&database, &existing).expect("create existing sticker");

    let mut restored = test_sticker();
    restored.id = "restored".into();
    restored.project_id = project.id.clone();
    let drawing = DrawingData {
        strokes: vec![vec![[1.0, 2.0], [3.0, 4.0]]],
        connections: vec![BoardConnection {
            from_sticker: restored.id.clone(),
            to_sticker: "second".into(),
        }],
    };
    let mut second = test_sticker();
    second.id = "second".into();
    second.project_id = project.id.clone();
    restore_board_db(
        &database,
        &project.id,
        &[restored.clone(), second],
        &drawing,
    )
    .expect("restore board");

    let loaded = load_stickers_db(&database, &project.id).expect("read restored stickers");
    assert_eq!(
        loaded
            .iter()
            .map(|sticker| sticker.id.as_str())
            .collect::<Vec<_>>(),
        ["restored", "second"]
    );
    assert_eq!(
        load_drawing_data_db(&database, &project.id)
            .expect("read restored drawing")
            .strokes,
        drawing.strokes
    );

    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn project_preferences_persist_favorites_and_recent_access() {
    let database = std::env::temp_dir().join(format!(
        "sticky-project-preferences-{}.sqlite3",
        Uuid::new_v4()
    ));
    initialize_database(&database).expect("initialize database");
    set_project_favorite_db(&database, "remote-project", true).expect("set favorite");
    update_project_opened_db(&database, "remote-project", 1234).expect("update access time");
    let preferences = load_project_preferences_db(&database).expect("read preferences");
    assert_eq!(preferences.get("remote-project"), Some(&(true, 1234)));

    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn old_lan_sticker_payloads_without_id_remain_compatible() {
    let input: StickerInput = serde_json::from_str(
        r##"{
            "project_id":"project","title":"","body":"","color":"#fff",
            "shape":"square","x":0,"y":0,"width":220,"height":220,
            "group_name":""
        }"##,
    )
    .expect("deserialize legacy payload");
    assert_eq!(input.id, None);
    assert_eq!(input.marker, "none");
    assert_eq!(input.marker_text, "");
    assert_eq!(input.marker_icon, "!");
    assert!(input.text_styles.is_empty());
    assert!(input.positioned_text.is_empty());
    assert!(input.note_arrows.is_empty());
}

#[test]
fn dark_theme_uses_dark_surfaces_and_text_colors() {
    let previous = UI_DARK_THEME.swap(false, Ordering::Relaxed);
    let light_background = ui_app_background();
    let light_surface = ui_surface_container_high();
    let light_text = ui_on_surface();
    let light_sticker = sticker_display_color("#F6CED5");

    UI_DARK_THEME.store(true, Ordering::Relaxed);
    assert_ne!(ui_app_background(), light_background);
    assert_ne!(ui_surface_container_high(), light_surface);
    assert_ne!(ui_on_surface(), light_text);
    assert_ne!(ui_wall_surface(), light_surface);
    assert_eq!(light_sticker, egui::Color32::from_rgb(246, 206, 213));
    assert!(
        [
            sticker_display_color("#F6CED5").r(),
            sticker_display_color("#F6CED5").g(),
            sticker_display_color("#F6CED5").b()
        ]
        .iter()
        .all(|channel| *channel < 128)
    );

    UI_DARK_THEME.store(previous, Ordering::Relaxed);
}

#[test]
fn color_blending_preserves_boundary_values() {
    let from = egui::Color32::from_rgb(10, 20, 30);
    let to = egui::Color32::from_rgb(210, 220, 230);
    assert_eq!(ui_blend(from, to, 0.0), from);
    assert_eq!(ui_blend(from, to, 1.0), to);
}

#[test]
fn light_theme_gives_checkbox_boxes_visible_borders() {
    let context = egui::Context::default();
    context.set_theme(egui::Theme::Light);
    apply_visuals_for_style(&context, false, UiStyle::Terminal);
    let style = context.style_of(egui::Theme::Light);
    let checkbox_border = style.visuals.widgets.inactive.bg_stroke;
    assert!(checkbox_border.width > 0.0);
    assert_ne!(checkbox_border.color, egui::Color32::TRANSPARENT);
}

#[test]
fn minimalist_type_scale_uses_regular_body_and_medium_labels() {
    let context = egui::Context::default();
    apply_visuals_for_style(&context, false, UiStyle::Minimalist);
    let style = context.style_of(egui::Theme::Light);
    let regular = egui::FontFamily::Name("Sticky Sans".into());
    let medium = egui::FontFamily::Name("Sticky Medium".into());

    for role in ["DisplayLarge", "HeadlineMedium", "TitleLarge", "BodyMedium"] {
        assert_eq!(
            style.text_styles[&ui_text_style(role)].family,
            regular,
            "{role} should use the regular font"
        );
    }
    for role in [egui::TextStyle::Heading, egui::TextStyle::Small] {
        assert_eq!(
            style.text_styles[&role].family, regular,
            "{role:?} should use the regular font"
        );
    }
    for role in ["TitleMedium", "LabelLarge"] {
        assert_eq!(
            style.text_styles[&ui_text_style(role)].family,
            medium,
            "{role} should use the medium font"
        );
    }
}

#[test]
fn terminal_style_uses_monochrome_surfaces_and_monospace_type() {
    for (dark, palette) in [
        (false, ui_palette_for(UiStyle::Terminal, false)),
        (true, ui_palette_for(UiStyle::Terminal, true)),
    ] {
        assert_eq!(
            palette.surface,
            if dark {
                egui::Color32::from_rgb(10, 10, 10)
            } else {
                egui::Color32::WHITE
            }
        );
        assert_eq!(
            palette.on_surface,
            if dark {
                egui::Color32::from_rgb(245, 245, 245)
            } else {
                egui::Color32::from_rgb(17, 17, 17)
            }
        );
        for color in [
            palette.primary,
            palette.secondary,
            palette.tertiary,
            palette.on_surface,
            palette.on_surface_variant,
            palette.outline,
            palette.outline_variant,
        ] {
            assert_eq!(color.r(), color.g());
            assert_eq!(color.g(), color.b());
        }
    }

    let context = egui::Context::default();
    context.set_theme(egui::Theme::Dark);
    apply_visuals_for_style(&context, true, UiStyle::Terminal);
    let style = context.style_of(egui::Theme::Dark);
    let monospace = egui::FontFamily::Name("Sticky Mono".into());
    for role in ["DisplayLarge", "TitleMedium", "BodyMedium", "LabelLarge"] {
        assert_eq!(style.text_styles[&ui_text_style(role)].family, monospace);
    }
    assert_eq!(
        style.visuals.panel_fill,
        egui::Color32::from_rgb(10, 10, 10)
    );
    assert_eq!(
        style.visuals.widgets.inactive.corner_radius,
        egui::CornerRadius::same(2)
    );
}

#[test]
fn minimalist_style_uses_neutral_colors_and_subtle_controls() {
    for dark in [false, true] {
        let palette = ui_palette_for(UiStyle::Minimalist, dark);
        if dark {
            assert_eq!(palette.background, egui::Color32::from_rgb(8, 8, 8));
            assert_eq!(palette.surface, egui::Color32::from_rgb(13, 13, 13));
            assert!(
                palette.surface_container_highest.r() <= 40,
                "Minimalist dark surfaces should stay close to black"
            );
            assert_ne!(
                palette.surface,
                ui_palette_for(UiStyle::Terminal, true).surface,
                "Minimalist dark surfaces should remain visually distinct from Terminal"
            );
        }
        for color in [
            palette.primary,
            palette.secondary,
            palette.tertiary,
            palette.surface,
            palette.surface_container,
            palette.surface_container_high,
            palette.on_surface,
            palette.on_surface_variant,
            palette.outline,
            palette.outline_variant,
            palette.error,
        ] {
            assert_eq!(color.r(), color.g());
            assert_eq!(color.g(), color.b());
        }
    }

    let context = egui::Context::default();
    context.set_theme(egui::Theme::Light);
    apply_visuals_for_style(&context, false, UiStyle::Minimalist);
    let style = context.style_of(egui::Theme::Light);
    let sans = egui::FontFamily::Name("Sticky Sans".into());
    assert_eq!(style.text_styles[&ui_text_style("BodyMedium")].family, sans);
    assert_eq!(
        style.visuals.widgets.inactive.corner_radius,
        egui::CornerRadius::same(8)
    );
    assert_eq!(style.spacing.interact_size, egui::vec2(36.0, 36.0));
}

#[test]
fn luma_glass_palette_is_translucent_and_distinct_in_both_modes() {
    for dark in [false, true] {
        let palette = ui_palette_for(UiStyle::LumaGlass, dark);
        assert!(palette.surface.a() < 255);
        assert!(palette.surface_container_high.a() < 255);
        assert_ne!(
            palette.background,
            ui_palette_for(UiStyle::Minimalist, dark).background
        );
    }

    let context = egui::Context::default();
    apply_visuals_for_style(&context, true, UiStyle::LumaGlass);
    let style = context.style_of(egui::Theme::Dark);
    assert_eq!(
        style.visuals.widgets.inactive.corner_radius,
        egui::CornerRadius::same(12)
    );
    assert_eq!(
        style.visuals.window_corner_radius,
        egui::CornerRadius::same(16)
    );
}

#[test]
fn terminal_stickers_are_square_while_minimalist_keeps_saved_shapes() {
    let size = egui::vec2(160.0, 90.0);
    for shape in ["square", "rounded", "round", "circle"] {
        assert_eq!(
            ui::board::sticker_corner_target(shape, size, true, false),
            0.0,
            "{shape} should render square in Terminal"
        );
    }
    assert_eq!(
        ui::board::sticker_corner_target("circle", size, false, false),
        45.0
    );
    assert_eq!(
        ui::board::sticker_corner_target("round", size, false, false),
        30.0
    );
    assert_eq!(
        ui::board::sticker_corner_target("rounded", size, false, false),
        22.0
    );
}

#[test]
fn terminal_project_columns_fit_compact_and_wide_rows() {
    let spacing = 8.0;
    for width in [268.0, 320.0, 419.0, 420.0, 559.0, 699.0, 700.0, 1024.0] {
        let columns = ui::projects::terminal_project_list_columns(width, spacing);
        let gaps = spacing * if columns.compact { 2.0 } else { 3.0 };
        let total = columns.name_width
            + columns.notes_width
            + columns.updated_width
            + columns.actions_width
            + gaps;
        assert!(
            total <= width + f32::EPSILON,
            "columns overlap at width {width}: {total}"
        );
        assert!(columns.name_width >= 32.0);
    }
}

#[test]
fn canvas_pan_inertia_moves_view_and_slows_smoothly() {
    let initial_offset = egui::vec2(4.0, 7.0);
    let initial_velocity = egui::vec2(600.0, -300.0);
    let (first_offset, first_velocity) =
        pan_inertia_step(initial_offset, initial_velocity, 1.5, 1.0 / 60.0);
    assert!(first_offset.x < initial_offset.x);
    assert!(first_offset.y > initial_offset.y);
    assert!(first_velocity.length() < initial_velocity.length());

    let mut offset = first_offset;
    let mut velocity = first_velocity;
    for _ in 0..240 {
        (offset, velocity) = pan_inertia_step(offset, velocity, 1.5, 1.0 / 60.0);
        if velocity == egui::Vec2::ZERO {
            break;
        }
    }

    assert!((offset - initial_offset).length() > (first_offset - initial_offset).length());
    assert_eq!(velocity, egui::Vec2::ZERO);
}

#[test]
fn zoom_keeps_the_world_point_under_the_pointer_fixed() {
    let view_offset = egui::vec2(-140.0, 72.0);
    let canvas_origin = egui::pos2(184.0, 96.0);
    let pointer = egui::pos2(526.0, 318.0);
    let old_zoom = 0.8;
    let new_zoom = 1.1;
    let screen_offset = pointer - canvas_origin;
    let world_before = view_offset + screen_offset / old_zoom;
    let new_offset =
        zoom_offset_at_pointer(view_offset, canvas_origin, pointer, old_zoom, new_zoom);
    let world_after = new_offset + screen_offset / new_zoom;

    assert!((world_before - world_after).length() < 0.001);
}

#[test]
fn wall_grid_lines_keep_their_world_phase_while_panning() {
    let canvas_origin = 120.0;
    let view_offset = -47.25;
    let zoom = 0.8;
    let index = first_visible_wall_grid_index(view_offset);
    let initial_screen_x = wall_grid_screen_position(canvas_origin, view_offset, zoom, index);
    let pan = 28.75;
    let moved_screen_x = wall_grid_screen_position(canvas_origin, view_offset + pan, zoom, index);

    assert!(initial_screen_x >= canvas_origin);
    assert!(initial_screen_x < canvas_origin + 22.0 * zoom);
    assert!((moved_screen_x - initial_screen_x + pan * zoom).abs() < 0.001);
    assert_eq!(index.rem_euclid(5), 3);
}

#[test]
fn zoom_values_snap_to_five_percent_steps() {
    assert_eq!(snap_zoom_to_step(0.749), 0.75);
    assert_eq!(snap_zoom_to_step(0.776), 0.8);
    assert_eq!(snap_zoom_to_step(0.399), 0.4);
    assert_eq!(snap_zoom_to_step(1.751), 1.75);
    assert_eq!(snap_zoom_to_step(0.5), 0.5);
    assert_eq!(snap_zoom_to_step(2.0), 1.75);
}

#[test]
fn zoom_animation_uses_ease_out_curve() {
    assert_eq!(ease_out_cubic(0.0), 0.0);
    assert_eq!(ease_out_cubic(0.5), 0.875);
    assert_eq!(ease_out_cubic(1.0), 1.0);
}

#[test]
fn legacy_note_arrows_default_to_straight_style() {
    let arrow: StickerArrow = serde_json::from_str(r#"{"start":[0.0,0.0],"end":[1.0,1.0]}"#)
        .expect("deserialize legacy note arrow");
    assert_eq!(arrow.style, StickerArrowStyle::Straight);
}

#[test]
fn canvas_eraser_splits_only_the_touched_part_of_a_stroke() {
    let mut strokes = vec![
        vec![
            [0.0, 0.0],
            [5.0, 0.0],
            [10.0, 0.0],
            [15.0, 0.0],
            [20.0, 0.0],
        ],
        vec![[40.0, 40.0], [50.0, 50.0]],
    ];
    let eraser = egui::vec2(10.0, 0.0);
    assert!(wall_strokes_hit(&strokes, eraser, 2.0));
    assert!(erase_wall_strokes(&mut strokes, eraser, 2.0));
    assert_eq!(
        strokes,
        vec![
            vec![[0.0, 0.0], [5.0, 0.0]],
            vec![[15.0, 0.0], [20.0, 0.0]],
            vec![[40.0, 40.0], [50.0, 50.0]],
        ]
    );
    assert!(!wall_strokes_hit(&strokes, eraser, 2.0));
}

#[test]
fn extracting_selected_text_for_free_placement_removes_text_and_preserves_styles() {
    let mut text = "keep moved here".to_owned();
    let mut styles = vec![StickerTextStyle {
        start: 5,
        end: 10,
        bold: true,
        underline: true,
        ..StickerTextStyle::default()
    }];

    let (moved_text, moved_styles) =
        extract_text_range(&mut text, &mut styles, 5, 10).expect("extract selected text");

    assert_eq!(text, "keep  here");
    assert_eq!(styles, Vec::<StickerTextStyle>::new());
    assert_eq!(moved_text, "moved");
    assert_eq!(
        moved_styles,
        vec![StickerTextStyle {
            start: 0,
            end: 5,
            bold: true,
            underline: true,
            ..StickerTextStyle::default()
        }]
    );

    let mut whole_body = "нет".to_owned();
    let (moved_text, moved_styles) =
        extract_text_range(&mut whole_body, &mut Vec::new(), 0, 3).expect("extract entire body");
    assert!(whole_body.is_empty());
    assert_eq!(moved_text, "нет");
    assert!(moved_styles.is_empty());
}

#[test]
fn positioned_text_can_be_restored_to_the_editor_with_styles() {
    let mut text = "existing".to_owned();
    let mut styles = vec![StickerTextStyle {
        start: 0,
        end: 8,
        bold: true,
        ..StickerTextStyle::default()
    }];
    let block = StickerTextBlock {
        text: "moved".to_owned(),
        styles: vec![StickerTextStyle {
            start: 0,
            end: 3,
            highlight: true,
            ..StickerTextStyle::default()
        }],
        x: 0.25,
        y: 0.5,
    };

    append_positioned_text_to_body(&mut text, &mut styles, &block);

    assert_eq!(text, "existing\nmoved");
    assert_eq!(
        styles,
        vec![
            StickerTextStyle {
                start: 0,
                end: 8,
                bold: true,
                ..StickerTextStyle::default()
            },
            StickerTextStyle {
                start: 9,
                end: 12,
                highlight: true,
                ..StickerTextStyle::default()
            },
        ]
    );
}

#[test]
fn dragging_a_selected_positioned_text_range_creates_a_new_styled_block() {
    let mut sticker = test_sticker();
    sticker.positioned_text.push(StickerTextBlock {
        text: "keep move".to_owned(),
        styles: vec![StickerTextStyle {
            start: 5,
            end: 9,
            underline: true,
            ..StickerTextStyle::default()
        }],
        x: 0.1,
        y: 0.2,
    });

    assert!(move_positioned_text_range(
        &mut sticker,
        0,
        5,
        9,
        [0.7, 0.8]
    ));

    assert_eq!(sticker.positioned_text.len(), 2);
    assert_eq!(sticker.positioned_text[0].text, "keep ");
    assert_eq!(sticker.positioned_text[1].text, "move");
    assert_eq!(sticker.positioned_text[1].x, 0.7);
    assert_eq!(sticker.positioned_text[1].y, 0.8);
    assert_eq!(
        sticker.positioned_text[1].styles,
        vec![StickerTextStyle {
            start: 0,
            end: 4,
            underline: true,
            ..StickerTextStyle::default()
        }]
    );
}

#[test]
fn text_selection_is_preserved_when_focus_moves_to_properties() {
    let mut selections = HashMap::from([("sticker".to_owned(), (4, 9))]);

    update_text_selection(&mut selections, "sticker", false, Some((0, 0)));
    assert_eq!(selections.get("sticker"), Some(&(4, 9)));

    update_text_selection(&mut selections, "sticker", true, Some((8, 3)));
    assert_eq!(selections.get("sticker"), Some(&(3, 8)));
}

#[test]
fn selected_text_drag_requires_a_half_second_hold_then_releases_at_target() {
    let started = std::time::Instant::now();
    let mut drag = None;
    let pointer = egui::pos2(40.0, 20.0);
    assert!(matches!(
        update_text_drag(
            &mut drag,
            "sticker",
            Some((3, 8)),
            Some(pointer),
            true,
            Some(5),
            true,
            true,
            false,
            started,
        ),
        TextDragUpdate::Waiting
    ));
    assert!(matches!(
        update_text_drag(
            &mut drag,
            "sticker",
            Some((0, 0)),
            Some(pointer),
            true,
            Some(5),
            false,
            true,
            false,
            started + std::time::Duration::from_millis(499),
        ),
        TextDragUpdate::Waiting
    ));
    assert!(matches!(
        update_text_drag(
            &mut drag,
            "sticker",
            Some((0, 0)),
            Some(pointer),
            true,
            Some(5),
            false,
            true,
            false,
            started + std::time::Duration::from_millis(500),
        ),
        TextDragUpdate::Active {
            start: 3,
            end: 8,
            ..
        }
    ));
    assert!(matches!(
        update_text_drag(
            &mut drag,
            "sticker",
            Some((0, 0)),
            Some(egui::pos2(80.0, 20.0)),
            true,
            Some(12),
            false,
            true,
            false,
            started + std::time::Duration::from_millis(550),
        ),
        TextDragUpdate::Active {
            start: 3,
            end: 8,
            ..
        }
    ));
    assert!(matches!(
        update_text_drag(
            &mut drag,
            "sticker",
            Some((0, 0)),
            Some(egui::pos2(100.0, 20.0)),
            true,
            Some(16),
            false,
            false,
            true,
            started + std::time::Duration::from_millis(600),
        ),
        TextDragUpdate::Released {
            start: 3,
            end: 8,
            ..
        }
    ));
    assert!(drag.is_none());

    let mut cross_note_drag = None;
    update_text_drag(
        &mut cross_note_drag,
        "source",
        Some((1, 4)),
        Some(pointer),
        true,
        Some(2),
        true,
        true,
        false,
        started,
    );
    update_text_drag(
        &mut cross_note_drag,
        "source",
        None,
        Some(pointer),
        true,
        Some(2),
        false,
        true,
        false,
        started + std::time::Duration::from_millis(500),
    );
    assert!(matches!(
        update_text_drag(
            &mut cross_note_drag,
            "target",
            None,
            Some(egui::pos2(200.0, 40.0)),
            true,
            Some(6),
            false,
            false,
            true,
            started + std::time::Duration::from_millis(600),
        ),
        TextDragUpdate::Released {
            source_id,
            target_id,
            start: 1,
            end: 4,
            pointer: _,
        } if source_id == "source" && target_id == "target"
    ));
    assert!(cross_note_drag.is_none());
}

#[test]
fn selected_text_drag_can_release_on_a_sticker_outside_its_text_field() {
    let started = std::time::Instant::now();
    let mut drag = None;
    let pointer = egui::pos2(40.0, 20.0);
    update_text_drag_with_drop_target(
        &mut drag,
        "source",
        Some((3, 8)),
        Some(pointer),
        true,
        true,
        Some(5),
        true,
        true,
        false,
        started,
    );
    update_text_drag_with_drop_target(
        &mut drag,
        "source",
        None,
        Some(pointer),
        false,
        false,
        None,
        false,
        true,
        false,
        started + std::time::Duration::from_millis(500),
    );

    assert!(matches!(
        update_text_drag_with_drop_target(
            &mut drag,
            "target",
            None,
            Some(egui::pos2(200.0, 40.0)),
            false,
            true,
            None,
            false,
            false,
            true,
            started + std::time::Duration::from_millis(600),
        ),
        TextDragUpdate::Released {
            source_id,
            target_id,
            start: 3,
            end: 8,
            pointer: _,
        } if source_id == "source" && target_id == "target"
    ));
    assert!(drag.is_none());
}

#[test]
fn canvas_eraser_removes_touched_arrow_connection() {
    let mut from = test_sticker();
    from.id = "from".into();
    from.x = 100.0;
    from.y = 200.0;
    let mut to = test_sticker();
    to.id = "to".into();
    to.x = 600.0;
    to.y = 200.0;
    let stickers = vec![from, to];
    let mut connections = vec![BoardConnection {
        from_sticker: "from".into(),
        to_sticker: "to".into(),
    }];

    let eraser = egui::vec2(470.0, 342.9);
    assert!(arrow_connections_hit(&stickers, &connections, eraser, 10.0));
    assert!(erase_arrow_connections(
        &stickers,
        &mut connections,
        eraser,
        10.0
    ));
    assert!(connections.is_empty());

    let mut connections = vec![BoardConnection {
        from_sticker: "from".into(),
        to_sticker: "to".into(),
    }];
    assert!(arrow_connections_screen_hit(
        &stickers,
        &connections,
        eraser,
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
        egui::Vec2::ZERO,
        1.0,
    ));
    assert!(erase_arrow_connections_screen(
        &stickers,
        &mut connections,
        eraser,
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)),
        egui::Vec2::ZERO,
        1.0,
    ));
    assert!(connections.is_empty());
}

#[test]
fn free_arrow_strokes_have_a_head_and_reject_short_drags() {
    let paths = crate::ui::board::wall_arrow_strokes([0.0, 0.0], [100.0, 0.0])
        .expect("create arrow strokes");
    assert_eq!(paths[0], vec![[0.0, 0.0], [100.0, 0.0]]);
    assert_eq!(paths[1][0], [100.0, 0.0]);
    assert_eq!(paths[2][0], [100.0, 0.0]);
    assert!(paths[1][1][0] < 100.0);
    assert_ne!(paths[1][1][1], paths[2][1][1]);
    assert!(crate::ui::board::wall_arrow_strokes([0.0, 0.0], [4.0, 0.0]).is_none());
}

#[test]
fn idea_and_important_markers_keep_their_symbols() {
    assert_eq!(sticker_marker_symbol("idea", "★"), Some("💡"));
    assert_eq!(sticker_marker_symbol("idea", "!"), Some("💡"));
    assert_eq!(sticker_marker_symbol("important", "★"), Some("!"));
    assert!(valid_sticker_marker_icon("✦"));
}

#[test]
fn project_overview_and_management_use_existing_database_data() {
    let database = std::env::temp_dir().join(format!("sticky-projects-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let sticker = Sticker {
        id: Uuid::new_v4().to_string(),
        project_id: project.id.clone(),
        title: "Real preview".to_owned(),
        body: String::new(),
        color: "#C7E7CF".to_owned(),
        shape: "round".to_owned(),
        x: 24.0,
        y: 30.0,
        width: 230.0,
        height: 210.0,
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
    create_sticker_db(&database, &sticker).expect("create preview sticker");

    let summaries = load_project_summaries_db(&database).expect("load project summaries");
    assert_eq!(summaries[0].sticker_count, Some(1));
    assert_eq!(summaries[0].preview[0].title, "Real preview");

    let updated =
        update_project_description_db(&database, &project.id, "Collect ideas for a small garden")
            .expect("save project description");
    assert_eq!(updated.description, "Collect ideas for a small garden");

    let renamed = rename_project_db(&database, &project.id, "Новая доска").expect("rename project");
    assert_eq!(renamed.name, "Новая доска");
    assert_eq!(renamed.description, "Collect ideas for a small garden");
    assert_eq!(renamed.created_at, project.created_at);

    let drawing = DrawingData {
        strokes: vec![vec![[2.0, 3.0], [5.0, 8.0]]],
        connections: vec![BoardConnection {
            from_sticker: sticker.id,
            to_sticker: Uuid::new_v4().to_string(),
        }],
    };
    save_drawing_db(&database, &project.id, &drawing).expect("save project drawing");
    delete_project_db(&database, &project.id).expect("delete project");
    assert!(
        load_projects_db(&database)
            .expect("reload projects")
            .is_empty()
    );
    assert!(
        load_stickers_db(&database, &project.id)
            .expect("load cascaded stickers")
            .is_empty()
    );
    assert!(
        load_drawing_db(&database, &project.id)
            .expect("load cascaded drawing")
            .is_empty()
    );
    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn legacy_project_payloads_default_the_description() {
    let project: Project =
        serde_json::from_str(r#"{"id":"legacy","name":"Legacy project","created_at":1}"#)
            .expect("deserialize legacy project");
    assert_eq!(project.description, "");

    let input: ProjectInput =
        serde_json::from_str(r#"{"name":"Legacy project"}"#).expect("deserialize legacy input");
    assert_eq!(input.description, None);
}

#[test]
fn dragged_sticker_stretches_gently_along_motion() {
    let scale = sticker_drag_scale(egui::vec2(10.0, 0.0), std::f32::consts::FRAC_PI_2);
    assert!(scale.x > 1.0 && scale.x <= 1.06);
    assert!(scale.y < 1.0 && scale.y > 0.98);
    assert_eq!(
        sticker_drag_scale(egui::Vec2::ZERO, 0.0),
        egui::vec2(1.0, 1.0)
    );
    assert!(
        sticker_drag_wobble_offset(egui::vec2(6.0, 0.0), std::f32::consts::FRAC_PI_2).length()
            <= 1.6
    );
}

#[test]
fn initializes_an_empty_workspace_and_keeps_explicit_projects_between_connections() {
    let database = std::env::temp_dir().join(format!("sticky-test-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    assert!(
        load_projects_db(&database)
            .expect("load empty workspace")
            .is_empty()
    );
    create_test_project(&database);
    let connection = Connection::open(&database).expect("reopen database");
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .expect("count projects");
    assert_eq!(count, 1);
    drop(connection);
    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn persists_stickers_and_freehand_drawings() {
    let database = std::env::temp_dir().join(format!("sticky-content-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let sticker = Sticker {
        id: Uuid::new_v4().to_string(),
        project_id: project.id.clone(),
        title: "Test idea".to_owned(),
        body: "Saved text".to_owned(),
        color: "#d9e8d0".to_owned(),
        shape: "round".to_owned(),
        x: 24.0,
        y: 30.0,
        width: 230.0,
        height: 210.0,
        group_name: "UI".to_owned(),
        marker: "custom".to_owned(),
        marker_text: "Проверить срок".to_owned(),
        marker_icon: "✓".to_owned(),
        strokes: vec![vec![[4.0, 5.0], [8.0, 9.0]]],
        text_styles: vec![StickerTextStyle {
            start: 0,
            end: 5,
            bold: true,
            underline: true,
            highlight: false,
        }],
        positioned_text: vec![StickerTextBlock {
            text: "loose".to_owned(),
            styles: vec![StickerTextStyle {
                start: 0,
                end: 5,
                bold: true,
                ..StickerTextStyle::default()
            }],
            x: 0.3,
            y: 0.6,
        }],
        note_arrows: vec![StickerArrow {
            start: [0.1, 0.2],
            end: [0.8, 0.7],
            style: StickerArrowStyle::Soft,
        }],
        image_data: Some("cGhvdG8=".to_owned()),
        locked: true,
        updated_at: now(),
    };
    create_sticker_db(&database, &sticker).expect("create sticker");
    let mut edited = sticker.clone();
    edited.title = "Updated idea".to_owned();
    save_sticker_db(&database, &edited).expect("update sticker");
    let loaded = load_stickers_db(&database, &project.id).expect("load stickers");
    assert_eq!(loaded[0].title, "Updated idea");
    assert_eq!(loaded[0].strokes, edited.strokes);
    assert_eq!(loaded[0].image_data, edited.image_data);
    assert!(loaded[0].locked);
    assert_eq!(loaded[0].marker, "custom");
    assert_eq!(loaded[0].marker_text, "Проверить срок");
    assert_eq!(loaded[0].marker_icon, "✓");
    assert_eq!(loaded[0].text_styles, sticker.text_styles);
    assert_eq!(loaded[0].positioned_text, sticker.positioned_text);
    assert_eq!(loaded[0].note_arrows, sticker.note_arrows);
    let drawing = DrawingData {
        strokes: vec![vec![[1.0, 2.0], [3.0, 4.0]]],
        connections: vec![BoardConnection {
            from_sticker: "first".to_owned(),
            to_sticker: "second".to_owned(),
        }],
    };
    save_drawing_db(&database, &project.id, &drawing).expect("save drawing");
    assert_eq!(
        load_drawing_db(&database, &project.id).expect("load drawing"),
        drawing.strokes
    );
    assert_eq!(
        load_drawing_data_db(&database, &project.id)
            .expect("load drawing connections")
            .connections,
        drawing.connections
    );
    let legacy = serde_json::from_str::<DrawingData>(r#"{"strokes":[]}"#)
        .expect("read drawing without connections");
    assert!(legacy.connections.is_empty());
    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn encrypts_existing_database_and_creates_encrypted_manual_backup() {
    let database =
        std::env::temp_dir().join(format!("sticky-encryption-{}.sqlite3", Uuid::new_v4()));
    let backup = database.with_extension("backup.sqlite3");
    initialize_database(&database).expect("initialize legacy database");
    let project = create_test_project(&database);
    let password = "correct horse battery";
    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("hash project password")
        .to_string();
    save_local_password_hash_db(&database, &password_hash).expect("save legacy password hash");

    assert!(unlock_database(&database, "incorrect password").is_err());
    assert_eq!(
        &std::fs::read(&database).expect("read unchanged legacy database")[..16],
        b"SQLite format 3\0"
    );

    assert_eq!(
        unlock_database(&database, password).expect("unlock and encrypt legacy database"),
        password_hash
    );
    assert_ne!(
        &std::fs::read(&database).expect("read encrypted database")[..16],
        b"SQLite format 3\0"
    );
    assert_eq!(
        load_projects_db(&database).expect("read encrypted project")[0].id,
        project.id
    );

    create_database_backup(&database, &backup).expect("create encrypted backup");
    assert_ne!(
        &std::fs::read(&backup).expect("read encrypted backup")[..16],
        b"SQLite format 3\0"
    );
    assert!(unlock_database(&backup, "incorrect password").is_err());
    assert_eq!(
        unlock_database(&backup, password).expect("unlock encrypted backup"),
        password_hash
    );
    assert_eq!(
        load_projects_db(&backup).expect("read backed-up project")[0].id,
        project.id
    );

    for path in [&database, &backup] {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("sqlite3-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite3-shm"));
    }
}

#[test]
fn encrypted_database_migrates_projects_after_unlock() {
    let database = std::env::temp_dir().join(format!(
        "sticky-encrypted-migration-{}.sqlite3",
        Uuid::new_v4()
    ));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let password = "encrypted migration password";
    let password_hash = unlock_database(&database, password).expect("encrypt database");

    {
        let connection = open_database_connection(&database).expect("open encrypted database");
        connection
            .execute("ALTER TABLE projects DROP COLUMN description", [])
            .expect("restore the legacy project schema");
    }

    assert!(load_projects_db(&database).is_err());
    assert_eq!(
        unlock_database(&database, password).expect("unlock and migrate encrypted database"),
        password_hash
    );
    let projects = load_projects_db(&database).expect("read migrated project");
    assert_eq!(projects[0].id, project.id);
    assert_eq!(projects[0].description, "");

    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn changing_local_storage_password_preserves_projects() {
    let database =
        std::env::temp_dir().join(format!("sticky-password-change-{}.sqlite3", Uuid::new_v4()));
    initialize_database(&database).expect("initialize database");
    let project = create_test_project(&database);
    let old_password = "old-storage-password";
    let new_password = "new-storage-password";
    unlock_database(&database, old_password).expect("encrypt database with current password");

    let new_hash = change_local_database_password(&database, old_password, new_password)
        .expect("change database password");
    assert!(unlock_database(&database, old_password).is_err());
    assert_eq!(
        unlock_database(&database, new_password).expect("unlock with new password"),
        new_hash
    );
    assert_eq!(
        load_projects_db(&database)
            .expect("read preserved projects")
            .iter()
            .map(|project| project.id.as_str())
            .collect::<Vec<_>>(),
        vec![project.id.as_str()]
    );

    for path in [&database] {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("sqlite3-wal"));
        let _ = std::fs::remove_file(path.with_extension("sqlite3-shm"));
    }
}

#[test]
fn encodes_photos_as_small_decodable_sticker_images() {
    let image = image::DynamicImage::new_rgb8(24, 16);
    let mut png = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .expect("encode test image");

    let encoded = encode_sticker_photo(png.get_ref()).expect("compress photo");
    let jpeg = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("decode stored photo");
    let decoded = image::load_from_memory(&jpeg).expect("load stored photo");
    assert_eq!((decoded.width(), decoded.height()), (24, 16));
}

#[test]
fn expanded_photo_crop_fills_sticker_without_stretching() {
    let crop = photo_fill_uv(egui::vec2(16.0, 9.0), egui::vec2(4.0, 3.0));
    assert!((crop.left() - 0.125).abs() < 0.001);
    assert!((crop.right() - 0.875).abs() < 0.001);
    assert_eq!((crop.top(), crop.bottom()), (0.0, 1.0));
}

#[test]
fn expanded_photo_mode_preserves_the_original_sticker_shape() {
    let expanded = expanded_photo_shape("square");
    assert_eq!(expanded, "photo-expanded-square");
    assert!(is_photo_expanded(&expanded));
    assert_eq!(photo_base_shape(&expanded), "square");

    let text_overlay = expanded_photo_shape_with_text(&expanded, true);
    assert!(photo_keeps_text(&text_overlay));
    assert_eq!(photo_base_shape(&text_overlay), "square");
}

#[test]
fn migrates_existing_stickers_for_paper_drawings() {
    let database =
        std::env::temp_dir().join(format!("sticky-migration-{}.sqlite3", Uuid::new_v4()));
    let project_id = Uuid::new_v4().to_string();
    let sticker_id = Uuid::new_v4().to_string();
    let connection = Connection::open(&database).expect("create legacy database");
    connection
        .execute_batch(
            "CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE stickers (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                title TEXT NOT NULL DEFAULT '',
                body TEXT NOT NULL DEFAULT '',
                color TEXT NOT NULL DEFAULT '#fff0a8',
                shape TEXT NOT NULL DEFAULT 'square',
                x REAL NOT NULL DEFAULT 80,
                y REAL NOT NULL DEFAULT 80,
                width REAL NOT NULL DEFAULT 220,
                height REAL NOT NULL DEFAULT 220,
                group_name TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL
            );",
        )
        .expect("create legacy tables");
    connection
        .execute(
            "INSERT INTO projects (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![project_id, "Legacy", now()],
        )
        .expect("insert legacy project");
    connection
        .execute(
            "INSERT INTO stickers (id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at)
             VALUES (?1, ?2, '', '', '#FFE58F', 'square', 20, 20, 220, 220, '', ?3)",
            params![sticker_id, project_id, now()],
        )
        .expect("insert legacy sticker");
    drop(connection);

    initialize_database(&database).expect("migrate database");
    let migrated_projects = load_projects_db(&database).expect("load migrated projects");
    assert_eq!(migrated_projects[0].description, "");
    let loaded = load_stickers_db(&database, &project_id).expect("load migrated sticker");
    assert_eq!(loaded.len(), 1);
    assert!(loaded[0].strokes.is_empty());
    assert_eq!(loaded[0].image_data, None);
    assert!(!loaded[0].locked);
    assert_eq!(loaded[0].marker, "none");
    assert_eq!(loaded[0].marker_text, "");
    assert_eq!(loaded[0].marker_icon, "!");

    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}

#[test]
fn adds_photo_storage_to_existing_sticker_tables() {
    let database =
        std::env::temp_dir().join(format!("sticky-photo-migration-{}.sqlite3", Uuid::new_v4()));
    let connection = Connection::open(&database).expect("create existing database");
    connection
        .execute_batch(
            "CREATE TABLE projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE stickers (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                title TEXT NOT NULL DEFAULT '',
                body TEXT NOT NULL DEFAULT '',
                color TEXT NOT NULL DEFAULT '#fff0a8',
                shape TEXT NOT NULL DEFAULT 'square',
                x REAL NOT NULL DEFAULT 80,
                y REAL NOT NULL DEFAULT 80,
                width REAL NOT NULL DEFAULT 220,
                height REAL NOT NULL DEFAULT 220,
                group_name TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL,
                strokes TEXT NOT NULL DEFAULT '[]'
            );",
        )
        .expect("create existing tables");
    connection
        .execute(
            "INSERT INTO stickers (id, project_id, updated_at) VALUES ('photo-test', 'project', 0)",
            [],
        )
        .expect("insert existing sticker");
    drop(connection);

    initialize_database(&database).expect("add image column");
    let connection = Connection::open(&database).expect("reopen migrated database");
    let image_data: Option<String> = connection
        .query_row(
            "SELECT image_data FROM stickers WHERE id='photo-test'",
            [],
            |row| row.get(0),
        )
        .expect("read new image column");
    assert_eq!(image_data, None);
    let positioned_text: String = connection
        .query_row(
            "SELECT positioned_text FROM stickers WHERE id='photo-test'",
            [],
            |row| row.get(0),
        )
        .expect("read positioned text column");
    assert_eq!(positioned_text, "[]");

    let _ = std::fs::remove_file(&database);
    let _ = std::fs::remove_file(database.with_extension("sqlite3-wal"));
    let _ = std::fs::remove_file(database.with_extension("sqlite3-shm"));
}
