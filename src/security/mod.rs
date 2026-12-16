use crate::*;

pub(crate) fn authorized(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(value) = headers.get("authorization").and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(token) = value.strip_prefix("Bearer ") else {
        return false;
    };
    state
        .inner
        .tokens
        .lock()
        .map(|tokens| tokens.contains(token))
        .unwrap_or(false)
}

fn active_password_hash(state: &AppState) -> Result<Option<String>, ()> {
    let sharing_room = state.inner.shared_room.read().map_err(|_| ())?.is_some();
    if sharing_room {
        return state
            .inner
            .room_password_hash
            .read()
            .map(|hash| hash.clone())
            .map_err(|_| ());
    }
    state
        .inner
        .password_hash
        .read()
        .map(|hash| hash.clone())
        .map_err(|_| ())
}

pub(crate) async fn session_status(State(state): State<AppState>) -> Json<serde_json::Value> {
    let configured = active_password_hash(&state)
        .map(|hash| hash.is_some())
        .unwrap_or(false);
    Json(serde_json::json!({
        "password_configured": configured,
        "lan_enabled": state.inner.lan_enabled.load(Ordering::Relaxed),
        "lan_port": LAN_PORT
    }))
}

pub(crate) async fn set_password(
    State(state): State<AppState>,
    Json(input): Json<PasswordInput>,
) -> Response {
    if !state.inner.database_ready.load(Ordering::Relaxed) {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Локальная база данных ещё заблокирована.",
        );
    }
    if input.password.trim().len() < 8 {
        return error(
            StatusCode::BAD_REQUEST,
            "Пароль должен содержать не менее 8 символов.",
        );
    }

    let sharing_room = match state.inner.shared_room.read() {
        Ok(room) => room.is_some(),
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка состояния сессии.",
            );
        }
    };
    let hash_lock = if sharing_room {
        &state.inner.room_password_hash
    } else {
        &state.inner.password_hash
    };
    match hash_lock.write() {
        Ok(mut hash) => {
            if hash.is_some() {
                return error(StatusCode::CONFLICT, "Пароль для этой сессии уже задан.");
            }
            let salt = SaltString::generate(&mut OsRng);
            let password_hash =
                match Argon2::default().hash_password(input.password.as_bytes(), &salt) {
                    Ok(hash) => hash.to_string(),
                    Err(_) => {
                        return error(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "Не удалось задать пароль.",
                        );
                    }
                };
            *hash = Some(password_hash);
        }
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка состояния сессии.",
            );
        }
    }
    issue_token(&state)
}

pub(crate) async fn login(
    State(state): State<AppState>,
    Json(input): Json<PasswordInput>,
) -> Response {
    if !state.inner.database_ready.load(Ordering::Relaxed) {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Локальная база данных ещё заблокирована.",
        );
    }
    let hash = match active_password_hash(&state) {
        Ok(hash) => hash,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Ошибка состояния сессии.",
            );
        }
    };
    let Some(hash) = hash else {
        return error(StatusCode::CONFLICT, "Сначала задайте пароль сессии.");
    };
    let parsed = match PasswordHash::new(&hash) {
        Ok(hash) => hash,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Ошибка проверки пароля."),
    };
    if Argon2::default()
        .verify_password(input.password.as_bytes(), &parsed)
        .is_err()
    {
        return error(StatusCode::UNAUTHORIZED, "Неверный пароль.");
    }
    issue_token(&state)
}

pub(crate) fn issue_token(state: &AppState) -> Response {
    let token = Uuid::new_v4().to_string();
    match state.inner.tokens.lock() {
        Ok(mut tokens) => {
            tokens.insert(token.clone());
            Json(serde_json::json!({ "token": token })).into_response()
        }
        Err(_) => error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Не удалось открыть сессию.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_room_password_does_not_replace_local_session_password() {
        let (updates, _) = tokio::sync::broadcast::channel(8);
        let state = AppState {
            inner: std::sync::Arc::new(Inner {
                database: std::path::PathBuf::new(),
                database_ready: std::sync::atomic::AtomicBool::new(true),
                password_hash: std::sync::RwLock::new(Some("local-hash".to_owned())),
                room_password_hash: std::sync::RwLock::new(Some("room-hash".to_owned())),
                shared_room: std::sync::RwLock::new(Some(SharedRoom {
                    name: "Team ideas".to_owned(),
                    project_id: "project".to_owned(),
                })),
                tokens: std::sync::Mutex::new(std::collections::HashSet::new()),
                updates,
                lan_enabled: std::sync::atomic::AtomicBool::new(false),
                mdns: std::sync::Mutex::new(None),
                server_task: std::sync::Mutex::new(None),
            }),
        };

        assert_eq!(
            active_password_hash(&state).expect("read room password"),
            Some("room-hash".to_owned())
        );
        assert_eq!(
            *state
                .inner
                .password_hash
                .read()
                .expect("read local password"),
            Some("local-hash".to_owned())
        );
    }
}
