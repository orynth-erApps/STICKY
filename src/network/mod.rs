use crate::*;

mod search;
use self::search::discover_peers;
pub(crate) use self::search::find_peers;

pub(crate) fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, message.into()).into_response()
}

pub(crate) async fn database<T, F>(state: AppState, operation: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(Connection) -> Result<T, String> + Send + 'static,
{
    if !state.inner.database_ready.load(Ordering::Relaxed) {
        return Err("Локальная база данных ещё заблокирована.".to_owned());
    }
    let path = state.inner.database.clone();
    tokio::task::spawn_blocking(move || {
        let connection = open_database_connection(&path)?;
        connection
            .execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .map_err(|e| e.to_string())?;
        operation(connection)
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(crate) fn ensure_shared_project(state: &AppState, project_id: &str) -> Result<(), Response> {
    let room = state.inner.shared_room.read().map_err(|lock_error| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Не удалось прочитать комнату: {lock_error}"),
        )
    })?;
    if room
        .as_ref()
        .is_some_and(|room| room.project_id != project_id)
    {
        return Err(error(StatusCode::NOT_FOUND, "Проект не найден."));
    }
    Ok(())
}

async fn ensure_sticker_access(state: &AppState, sticker_id: &str) -> Result<(), Response> {
    let sticker_id = sticker_id.to_owned();
    let project_id = database(state.clone(), move |connection| {
        connection
            .query_row(
                "SELECT project_id FROM stickers WHERE id = ?1",
                [sticker_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|database_error| error(StatusCode::INTERNAL_SERVER_ERROR, database_error))?
    .ok_or_else(|| error(StatusCode::NOT_FOUND, "Стикер не найден."))?;
    ensure_shared_project(state, &project_id)
}

pub(crate) async fn list_projects(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    let shared_project_id = match state.inner.shared_room.read() {
        Ok(room) => room.as_ref().map(|room| room.project_id.clone()),
        Err(lock_error) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Не удалось прочитать комнату: {lock_error}"),
            );
        }
    };
    match database(state, move |connection| {
        let mut statement = connection
            .prepare("SELECT id, name, description, created_at FROM projects ORDER BY created_at")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |row| {
                Ok(Project {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut projects = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        if let Some(shared_project_id) = shared_project_id {
            projects.retain(|project| project.id == shared_project_id);
        }
        Ok(Json(projects))
    })
    .await
    {
        Ok(projects) => projects.into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn create_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<ProjectInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    let sharing_room = match state.inner.shared_room.read() {
        Ok(room) => room.is_some(),
        Err(lock_error) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Не удалось прочитать комнату: {lock_error}"),
            );
        }
    };
    if sharing_room {
        return error(
            StatusCode::FORBIDDEN,
            "В общей комнате нельзя создавать новые проекты.",
        );
    }
    let name = input.name.trim().to_owned();
    let description = input.description.unwrap_or_default().trim().to_owned();
    if name.is_empty() || name.len() > 80 {
        return error(
            StatusCode::BAD_REQUEST,
            "Название проекта должно быть от 1 до 80 символов.",
        );
    }
    if description.chars().count() > 2000 {
        return error(
            StatusCode::BAD_REQUEST,
            "Описание проекта не должно превышать 2000 символов.",
        );
    }
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        created_at: now(),
    };
    let saved = project.clone();
    match database(state.clone(), move |connection| {
        connection
            .execute(
                "INSERT INTO projects (id, name, description, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![saved.id, saved.name, saved.description, saved.created_at],
            )
            .map_err(|e| e.to_string())?;
        Ok(saved)
    })
    .await
    {
        Ok(project) => {
            broadcast(&state, "projects");
            Json(project).into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn rename_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
    Json(input): Json<ProjectInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    let name = input.name.trim().to_owned();
    let description = input
        .description
        .map(|description| description.trim().to_owned());
    if name.is_empty() || name.len() > 80 {
        return error(
            StatusCode::BAD_REQUEST,
            "Название проекта должно быть от 1 до 80 символов.",
        );
    }
    if description
        .as_ref()
        .is_some_and(|description| description.chars().count() > 2000)
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Описание проекта не должно превышать 2000 символов.",
        );
    }
    match database(state.clone(), move |connection| {
        let changed = connection
            .execute(
                "UPDATE projects SET name=?1, description=COALESCE(?2, description) WHERE id=?3",
                params![name, description, project_id],
            )
            .map_err(|error| error.to_string())?;
        if changed == 0 {
            return Ok(None);
        }
        connection
            .query_row(
                "SELECT id, name, description, created_at FROM projects WHERE id=?1",
                [project_id],
                |row| {
                    Ok(Project {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        description: row.get(2)?,
                        created_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(Some(project)) => {
            broadcast(&state, "projects");
            Json(project).into_response()
        }
        Ok(None) => error(StatusCode::NOT_FOUND, "Проект не найден."),
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

pub(crate) async fn delete_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    let sharing_room = match state.inner.shared_room.read() {
        Ok(room) => room.is_some(),
        Err(lock_error) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Не удалось прочитать комнату: {lock_error}"),
            );
        }
    };
    if sharing_room {
        return error(
            StatusCode::FORBIDDEN,
            "В общей комнате нельзя удалять проект.",
        );
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    match database(state.clone(), move |connection| {
        connection
            .execute("DELETE FROM projects WHERE id=?1", [project_id])
            .map(|changed| changed > 0)
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(true) => {
            broadcast(&state, "projects");
            StatusCode::NO_CONTENT.into_response()
        }
        Ok(false) => error(StatusCode::NOT_FOUND, "Проект не найден."),
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

pub(crate) async fn list_stickers(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    match database(state, move |connection| {
        let mut statement = connection
            .prepare(
                "SELECT id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at, strokes, image_data, locked, marker, marker_text, marker_icon, text_styles, note_arrows, positioned_text
                 FROM stickers WHERE project_id = ?1 ORDER BY updated_at",
            )
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([project_id], sticker_from_row)
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map(Json)
            .map_err(|e| e.to_string())
    })
    .await
    {
        Ok(stickers) => stickers.into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn list_project_comment_authors(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    match database(state, move |connection| {
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1)",
                [&project_id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        if !exists {
            return Err("Проект не найден.".to_owned());
        }
        let mut statement = connection
            .prepare(
                "SELECT DISTINCT nc.author_id, nc.author
                 FROM note_comments nc
                 JOIN stickers s ON s.id = nc.sticker_id
                 WHERE s.project_id = ?1",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([&project_id], |row| {
                Ok(CommentAuthor {
                    author_id: row.get(0)?,
                    name: row.get(1)?,
                })
            })
            .map_err(|error| error.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(authors) => Json(authors).into_response(),
        Err(message) if message == "Проект не найден." => {
            error(StatusCode::NOT_FOUND, message)
        }
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

pub(crate) async fn list_note_comments(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(sticker_id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_sticker_access(&state, &sticker_id).await {
        return response;
    }
    match database(state, move |connection| {
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM stickers WHERE id = ?1)",
                [&sticker_id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        if !exists {
            return Err("Стикер не найден.".to_owned());
        }
        let mut statement = connection
            .prepare(
                "SELECT id, sticker_id, author_id, author, body, created_at
                 FROM note_comments WHERE sticker_id = ?1 ORDER BY created_at, id",
            )
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([&sticker_id], |row| {
                Ok(NoteComment {
                    id: row.get(0)?,
                    sticker_id: row.get(1)?,
                    author_id: row.get(2)?,
                    author: row.get(3)?,
                    body: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .map_err(|error| error.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(comments) => Json(comments).into_response(),
        Err(message) if message == "Стикер не найден." => {
            error(StatusCode::NOT_FOUND, message)
        }
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

pub(crate) async fn create_note_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(sticker_id): axum::extract::Path<String>,
    Json(input): Json<NoteCommentInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_sticker_access(&state, &sticker_id).await {
        return response;
    }
    let author = input.author.trim().to_owned();
    let body = input.body.trim().to_owned();
    let author_id = input.author_id.trim().to_owned();
    if author_id.is_empty()
        || author_id.len() > 80
        || author.is_empty()
        || author.chars().count() > 60
        || body.is_empty()
        || body.chars().count() > 4_000
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Имя или текст комментария некорректны.",
        );
    }
    let comment = NoteComment {
        id: Uuid::new_v4().to_string(),
        sticker_id: sticker_id.clone(),
        author_id,
        author,
        body,
        created_at: now(),
    };
    match database(state.clone(), move |connection| {
        let mut connection = connection;
        let transaction = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        let project_id: Option<String> = transaction
            .query_row(
                "SELECT project_id FROM stickers WHERE id = ?1",
                [&sticker_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        let Some(project_id) = project_id else {
            return Err("Стикер не найден.".to_owned());
        };
        let authors = {
            let mut statement = transaction
                .prepare(
                    "SELECT DISTINCT nc.author_id, nc.author
                     FROM note_comments nc
                     JOIN stickers s ON s.id = nc.sticker_id
                     WHERE s.project_id = ?1",
                )
                .map_err(|error| error.to_string())?;
            let rows = statement
                .query_map([&project_id], |row| {
                    Ok(CommentAuthor {
                        author_id: row.get(0)?,
                        name: row.get(1)?,
                    })
                })
                .map_err(|error| error.to_string())?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };
        let normalized_author = normalize_comment_author(&comment.author);
        if authors.iter().any(|existing| {
            existing.author_id != comment.author_id
                && normalize_comment_author(&existing.name) == normalized_author
        }) {
            return Err(DUPLICATE_COMMENT_AUTHOR_ERROR.to_owned());
        }
        transaction
            .execute(
                "INSERT INTO note_comments (id, sticker_id, author_id, author, body, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    comment.id,
                    comment.sticker_id,
                    comment.author_id,
                    comment.author,
                    comment.body,
                    comment.created_at
                ],
            )
            .map_err(|error| error.to_string())?;
        transaction.commit().map_err(|error| error.to_string())?;
        Ok((comment, project_id))
    })
    .await
    {
        Ok((comment, project_id)) => {
            broadcast(&state, &project_id);
            (StatusCode::CREATED, Json(comment)).into_response()
        }
        Err(message) if message == "Стикер не найден." => {
            error(StatusCode::NOT_FOUND, message)
        }
        Err(message) if message == DUPLICATE_COMMENT_AUTHOR_ERROR => {
            error(StatusCode::CONFLICT, message)
        }
        Err(message) => error(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

pub(crate) async fn create_sticker(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<StickerInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &input.project_id) {
        return response;
    }
    if input.title.len() > 120
        || input.body.len() > 10_000
        || input.marker_text.chars().count() > 80
        || input.text_styles.len() > 10_000
        || input.positioned_text.len() > 1_000
        || input.body.len()
            + input
                .positioned_text
                .iter()
                .map(|block| block.text.len())
                .sum::<usize>()
            > 10_000
        || input
            .positioned_text
            .iter()
            .map(|block| block.styles.len())
            .sum::<usize>()
            > 10_000
        || input.positioned_text.iter().any(|block| {
            !block.x.is_finite()
                || !block.y.is_finite()
                || !(0.0..=1.0).contains(&block.x)
                || !(0.0..=1.0).contains(&block.y)
        })
        || input.note_arrows.len() > 10_000
    {
        return error(StatusCode::BAD_REQUEST, "Слишком длинный текст стикера.");
    }
    if !valid_sticker_marker(&input.marker) || !valid_sticker_marker_icon(&input.marker_icon) {
        return error(StatusCode::BAD_REQUEST, "Метка заметки некорректна.");
    }
    if input
        .id
        .as_ref()
        .is_some_and(|id| id.trim().is_empty() || id.len() > 80)
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Идентификатор стикера некорректен.",
        );
    }
    if input
        .image_data
        .as_ref()
        .is_some_and(|image| image.len() > MAX_STICKER_IMAGE_DATA)
    {
        return error(StatusCode::BAD_REQUEST, "Фото превышает допустимый размер.");
    }
    let sticker = Sticker {
        id: input
            .id
            .clone()
            .unwrap_or_else(|| Uuid::new_v4().to_string()),
        project_id: input.project_id,
        title: input.title,
        body: input.body,
        color: input.color,
        shape: input.shape,
        x: input.x,
        y: input.y,
        width: input.width.clamp(160.0, 900.0),
        height: input.height.clamp(150.0, 900.0),
        group_name: input.group_name,
        marker: input.marker,
        marker_text: input.marker_text,
        marker_icon: input.marker_icon,
        strokes: input.strokes,
        text_styles: input.text_styles,
        positioned_text: input.positioned_text,
        note_arrows: input.note_arrows,
        image_data: input.image_data,
        locked: input.locked,
        updated_at: now(),
    };
    let saved = sticker.clone();
    let strokes = serde_json::to_string(&saved.strokes).map_err(|e| e.to_string());
    let strokes = match strokes {
        Ok(strokes) if strokes.len() <= 5_000_000 => strokes,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Рисунок превышает допустимый размер.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e),
    };
    let text_styles = match serde_json::to_string(&saved.text_styles) {
        Ok(styles) if styles.len() <= 1_000_000 => styles,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Форматирование текста слишком велико.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let note_arrows = match serde_json::to_string(&saved.note_arrows) {
        Ok(arrows) if arrows.len() <= 1_000_000 => arrows,
        Ok(_) => return error(StatusCode::BAD_REQUEST, "Слишком много стрелок в заметке."),
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let positioned_text = match serde_json::to_string(&saved.positioned_text) {
        Ok(blocks) if blocks.len() <= 1_000_000 => blocks,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Текстовые блоки заметки слишком велики.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    match database(state.clone(), move |connection| {
        connection
            .execute(
                "INSERT INTO stickers (id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at, strokes, image_data, locked, marker, marker_text, marker_icon, text_styles, note_arrows, positioned_text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
                params![
                    saved.id, saved.project_id, saved.title, saved.body, saved.color, saved.shape,
                    saved.x, saved.y, saved.width, saved.height, saved.group_name, saved.updated_at,
                    strokes, saved.image_data, saved.locked, saved.marker, saved.marker_text,
                    saved.marker_icon, text_styles, note_arrows, positioned_text
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(saved)
    })
    .await
    {
        Ok(sticker) => {
            broadcast(&state, &sticker.project_id);
            Json(sticker).into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn update_sticker(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
    Json(input): Json<StickerInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &input.project_id) {
        return response;
    }
    if input.title.len() > 120
        || input.body.len() > 10_000
        || input.marker_text.chars().count() > 80
        || input.text_styles.len() > 10_000
        || input.positioned_text.len() > 1_000
        || input.body.len()
            + input
                .positioned_text
                .iter()
                .map(|block| block.text.len())
                .sum::<usize>()
            > 10_000
        || input
            .positioned_text
            .iter()
            .map(|block| block.styles.len())
            .sum::<usize>()
            > 10_000
        || input.positioned_text.iter().any(|block| {
            !block.x.is_finite()
                || !block.y.is_finite()
                || !(0.0..=1.0).contains(&block.x)
                || !(0.0..=1.0).contains(&block.y)
        })
        || input.note_arrows.len() > 10_000
    {
        return error(StatusCode::BAD_REQUEST, "Слишком длинный текст стикера.");
    }
    if !valid_sticker_marker(&input.marker) || !valid_sticker_marker_icon(&input.marker_icon) {
        return error(StatusCode::BAD_REQUEST, "Метка заметки некорректна.");
    }
    if input
        .image_data
        .as_ref()
        .is_some_and(|image| image.len() > MAX_STICKER_IMAGE_DATA)
    {
        return error(StatusCode::BAD_REQUEST, "Фото превышает допустимый размер.");
    }
    let strokes = match serde_json::to_string(&input.strokes) {
        Ok(strokes) if strokes.len() <= 5_000_000 => strokes,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Рисунок превышает допустимый размер.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let updated_at = now();
    let text_styles = match serde_json::to_string(&input.text_styles) {
        Ok(styles) if styles.len() <= 1_000_000 => styles,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Форматирование текста слишком велико.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let note_arrows = match serde_json::to_string(&input.note_arrows) {
        Ok(arrows) if arrows.len() <= 1_000_000 => arrows,
        Ok(_) => return error(StatusCode::BAD_REQUEST, "Слишком много стрелок в заметке."),
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    let positioned_text = match serde_json::to_string(&input.positioned_text) {
        Ok(blocks) if blocks.len() <= 1_000_000 => blocks,
        Ok(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "Текстовые блоки заметки слишком велики.",
            );
        }
        Err(e) => return error(StatusCode::BAD_REQUEST, e.to_string()),
    };
    match database(state.clone(), move |connection| {
        let changed = connection
            .execute(
                "UPDATE stickers SET title=?1, body=?2, color=?3, shape=?4, x=?5, y=?6,
                 width=?7, height=?8, group_name=?9, strokes=?10, image_data=?11, locked=?12, updated_at=?13,
                 marker=?14, marker_text=?15, marker_icon=?16, text_styles=?17, note_arrows=?18, positioned_text=?19
                 WHERE id=?20 AND project_id=?21",
                params![
                    input.title,
                    input.body,
                    input.color,
                    input.shape,
                    input.x,
                    input.y,
                    input.width.clamp(160.0, 900.0),
                    input.height.clamp(150.0, 900.0),
                    input.group_name,
                    strokes,
                    input.image_data,
                    input.locked,
                    updated_at,
                    input.marker,
                    input.marker_text,
                    input.marker_icon,
                    text_styles,
                    note_arrows,
                    positioned_text,
                    id,
                    input.project_id
                ],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err("Стикер не найден.".to_owned());
        }
        Ok(input.project_id)
    })
    .await
    {
        Ok(project_id) => {
            broadcast(&state, &project_id);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) if e == "Стикер не найден." => error(StatusCode::NOT_FOUND, e),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn delete_sticker(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_sticker_access(&state, &id).await {
        return response;
    }
    match database(state.clone(), move |connection| {
        let project_id: Option<String> = connection
            .query_row(
                "SELECT project_id FROM stickers WHERE id = ?1",
                [&id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let changed = connection
            .execute("DELETE FROM stickers WHERE id = ?1", [&id])
            .map_err(|e| e.to_string())?;
        Ok((project_id, changed))
    })
    .await
    {
        Ok((Some(project_id), _)) => {
            broadcast(&state, &project_id);
            StatusCode::NO_CONTENT.into_response()
        }
        Ok((None, _)) => error(StatusCode::NOT_FOUND, "Стикер не найден."),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn get_drawing(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    match database(state, move |connection| {
        let drawing: Option<String> = connection
            .query_row(
                "SELECT image_data FROM drawings WHERE project_id = ?1",
                [project_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        Ok(drawing)
    })
    .await
    {
        Ok(drawing) => Json(serde_json::json!({ "image_data": drawing })).into_response(),
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

pub(crate) async fn save_drawing(
    State(state): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(project_id): axum::extract::Path<String>,
    Json(input): Json<DrawingInput>,
) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    if let Err(response) = ensure_shared_project(&state, &project_id) {
        return response;
    }
    if input.image_data.len() > 5_000_000 {
        return error(
            StatusCode::BAD_REQUEST,
            "Рисунок превышает допустимый размер.",
        );
    }
    let topic = project_id.clone();
    match database(state.clone(), move |connection| {
        connection
            .execute(
                "INSERT INTO drawings (project_id, image_data) VALUES (?1, ?2)
                 ON CONFLICT(project_id) DO UPDATE SET image_data = excluded.image_data",
                params![project_id, input.image_data],
            )
            .map_err(|e| e.to_string())
    })
    .await
    {
        Ok(_) => {
            broadcast(&state, &topic);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}
pub(crate) async fn fetch_remote_project(
    remote: RemoteSession,
    project_id: String,
) -> Result<(Vec<Sticker>, DrawingData), String> {
    let client = reqwest::Client::new();
    let stickers = client
        .get(format!(
            "{}/api/projects/{project_id}/stickers",
            remote.base_url
        ))
        .bearer_auth(&remote.token)
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<Vec<Sticker>>()
        .await
        .map_err(|error| error.to_string())?;
    let drawing = client
        .get(format!(
            "{}/api/projects/{project_id}/drawing",
            remote.base_url
        ))
        .bearer_auth(&remote.token)
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<DrawingResponse>()
        .await
        .map_err(|error| error.to_string())?;
    let drawing = drawing
        .image_data
        .map(|data| serde_json::from_str::<DrawingData>(&data).map_err(|error| error.to_string()))
        .transpose()?
        .unwrap_or(DrawingData {
            strokes: Vec::new(),
            connections: Vec::new(),
        });
    Ok((stickers, drawing))
}
pub(crate) async fn enable_lan(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&state, &headers) {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    match enable_lan_for_state(state).await {
        Ok(address) => {
            Json(serde_json::json!({ "enabled": true, "port": LAN_PORT, "address": address }))
                .into_response()
        }
        Err(e) => error(StatusCode::CONFLICT, e),
    }
}

pub(crate) fn preferred_lan_ipv4_address(
    addresses: impl IntoIterator<Item = std::net::IpAddr>,
) -> Option<std::net::IpAddr> {
    let addresses = addresses
        .into_iter()
        .filter(|address| matches!(address, std::net::IpAddr::V4(ip) if !ip.is_loopback()))
        .collect::<Vec<_>>();
    addresses
        .iter()
        .copied()
        .find(|address| matches!(address, std::net::IpAddr::V4(ip) if ip.octets()[0] == 26))
        .or_else(|| addresses.first().copied())
}

pub(crate) fn parse_peer_ipv4_address(input: &str) -> Option<std::net::Ipv4Addr> {
    let input = input.trim();
    let authority = input.strip_prefix("http://").unwrap_or(input);
    let authority = authority.split('/').next()?;
    let host = if let Some((host, port)) = authority.rsplit_once(':') {
        if port.parse::<u16>().ok()? != LAN_PORT {
            return None;
        }
        host
    } else {
        authority
    };
    host.parse().ok()
}

fn preferred_lan_ip() -> Result<std::net::IpAddr, String> {
    let addresses = if_addrs::get_if_addrs()
        .map_err(|error| format!("Не удалось определить адрес сети: {error}"))?
        .into_iter()
        .map(|interface| interface.ip());
    preferred_lan_ipv4_address(addresses)
        .ok_or_else(|| "Не найден сетевой интерфейс локальной сети.".to_owned())
}

pub(crate) async fn enable_lan_for_state(state: AppState) -> Result<String, String> {
    if state.inner.lan_enabled.load(Ordering::Relaxed) {
        return preferred_lan_ip().map(|address| address.to_string());
    }
    let has_shared_room = state
        .inner
        .shared_room
        .read()
        .map_err(|error| format!("Не удалось прочитать комнату: {error}"))?
        .is_some();
    if !has_shared_room {
        return Err("Сначала настройте общую комнату.".to_owned());
    }
    if state
        .inner
        .room_password_hash
        .read()
        .map_err(|error| format!("Не удалось проверить пароль комнаты: {error}"))?
        .is_none()
    {
        return Err("Сначала задайте пароль комнаты.".to_owned());
    }
    let daemon = ServiceDaemon::new().map_err(|e| format!("Не удалось запустить mDNS: {e}"))?;
    let lan_ip = preferred_lan_ip()?;
    let instance_id = Uuid::new_v4().simple().to_string();
    let room_name = state
        .inner
        .shared_room
        .read()
        .map_err(|error| format!("Не удалось прочитать комнату: {error}"))?
        .as_ref()
        .map(|room| room.name.clone());
    let room_slug = room_name
        .as_deref()
        .map(|name| {
            let mut slug = String::new();
            for character in name.chars().filter(|character| character.is_alphanumeric()) {
                if slug.len() + character.len_utf8() > 44 {
                    break;
                }
                slug.push(character);
            }
            if slug.is_empty() {
                "Sticky".to_owned()
            } else {
                slug
            }
        })
        .unwrap_or_else(|| "Sticky".to_owned());
    let instance_name = format!("{room_slug}-{}", &instance_id[..8]);
    let host_name = format!("{instance_name}.local.");
    let service = match ServiceInfo::new(
        "_sticky._tcp.local.",
        &instance_name,
        &host_name,
        lan_ip,
        LAN_PORT,
        &[("password_required", "true")][..],
    ) {
        Ok(service) => service,
        Err(e) => return Err(format!("Не удалось объявить Sticky в сети: {e}")),
    };
    daemon
        .register(service)
        .map_err(|e| format!("Не удалось объявить Sticky в сети: {e}"))?;
    let listener =
        match tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], LAN_PORT))).await {
            Ok(listener) => listener,
            Err(e) => return Err(format!("Не удалось открыть порт {LAN_PORT}: {e}")),
        };
    let router = api_router(state.clone());
    let server_task = tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, router).await {
            eprintln!("LAN-сервер остановлен: {e}");
        }
    });
    let mut server_task_slot = match state.inner.server_task.lock() {
        Ok(slot) => slot,
        Err(error) => {
            server_task.abort();
            let _ = daemon.shutdown();
            return Err(format!("Не удалось сохранить состояние сервера: {error}"));
        }
    };
    let mut mdns_slot = match state.inner.mdns.lock() {
        Ok(slot) => slot,
        Err(error) => {
            server_task.abort();
            let _ = daemon.shutdown();
            return Err(format!("Не удалось сохранить состояние mDNS: {error}"));
        }
    };
    *server_task_slot = Some(server_task);
    *mdns_slot = Some(daemon);
    state.inner.lan_enabled.store(true, Ordering::Relaxed);
    Ok(lan_ip.to_string())
}

pub(crate) async fn disable_lan_for_state(state: AppState) -> Result<(), String> {
    let server_task = state
        .inner
        .server_task
        .lock()
        .map_err(|error| format!("Не удалось остановить сервер: {error}"))?
        .take();
    if let Some(server_task) = server_task {
        server_task.abort();
        let _ = server_task.await;
    }

    let daemon = state
        .inner
        .mdns
        .lock()
        .map_err(|error| format!("Не удалось остановить mDNS: {error}"))?
        .take();
    if let Some(daemon) = daemon {
        daemon
            .shutdown()
            .map_err(|error| format!("Не удалось остановить mDNS: {error}"))?;
    }

    state
        .inner
        .tokens
        .lock()
        .map_err(|error| format!("Не удалось закрыть подключения: {error}"))?
        .clear();
    state.inner.lan_enabled.store(false, Ordering::Relaxed);
    Ok(())
}

pub(crate) async fn websocket(
    State(state): State<AppState>,
    Query(query): Query<TokenQuery>,
    ws: WebSocketUpgrade,
) -> Response {
    let valid = state
        .inner
        .tokens
        .lock()
        .map(|tokens| tokens.contains(&query.token))
        .unwrap_or(false);
    if !valid {
        return error(StatusCode::UNAUTHORIZED, "Сначала войдите в сессию.");
    }
    ws.on_upgrade(move |socket| websocket_session(socket, state))
        .into_response()
}

pub(crate) async fn websocket_session(mut socket: WebSocket, state: AppState) {
    let mut updates = state.inner.updates.subscribe();
    let shared_project_id = match state.inner.shared_room.read() {
        Ok(room) => room.as_ref().map(|room| room.project_id.clone()),
        Err(error) => {
            eprintln!("Не удалось прочитать комнату для WebSocket: {error}");
            return;
        }
    };
    loop {
        tokio::select! {
            message = socket.recv() => {
                match message {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
            update = updates.recv() => {
                match update {
                    Ok(payload) => {
                        if shared_project_id
                            .as_ref()
                            .is_some_and(|project_id| payload != "projects" && payload != *project_id)
                        {
                            continue;
                        }
                        if socket.send(Message::Text(payload.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        let _ = socket.send(Message::Text("refresh".into())).await;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }
}

pub(crate) fn api_router(state: AppState) -> Router {
    Router::new()
        .route("/api/session", get(session_status).post(set_password))
        .route("/api/login", post(login))
        .route("/api/projects", get(list_projects).post(create_project))
        .route(
            "/api/projects/{project_id}",
            put(rename_project).delete(delete_project),
        )
        .route("/api/projects/{project_id}/stickers", get(list_stickers))
        .route(
            "/api/projects/{project_id}/drawing",
            get(get_drawing).put(save_drawing),
        )
        .route(
            "/api/projects/{project_id}/comment-authors",
            get(list_project_comment_authors),
        )
        .route(
            "/api/stickers/{id}/comments",
            get(list_note_comments).post(create_note_comment),
        )
        .route("/api/peers", get(discover_peers))
        .route("/api/stickers", post(create_sticker))
        .route(
            "/api/stickers/{id}",
            axum::routing::put(update_sticker).delete(delete_sticker),
        )
        .route("/api/lan", post(enable_lan))
        .route("/ws", get(websocket))
        .with_state(state)
}
pub(crate) fn start_api_server(state: AppState) -> Result<Handle, String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("sticky-api".to_owned())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = sender.send(Err(error.to_string()));
                    return;
                }
            };
            let listener =
                match runtime.block_on(tokio::net::TcpListener::bind(("127.0.0.1", LOCAL_PORT))) {
                    Ok(listener) => listener,
                    Err(error) => {
                        let _ = sender.send(Err(format!(
                            "Не удалось открыть локальный порт {LOCAL_PORT}: {error}"
                        )));
                        return;
                    }
                };
            let _ = sender.send(Ok(runtime.handle().clone()));
            let router = api_router(state);
            if let Err(error) = runtime.block_on(async { axum::serve(listener, router).await }) {
                eprintln!("Sticky local API stopped: {error}");
            }
        })
        .map_err(|error| error.to_string())?;
    receiver.recv().map_err(|error| error.to_string())?
}
