use crate::*;
use serde::{Deserialize, Serialize};

static DATABASE_KEYS: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, String>>,
> = std::sync::OnceLock::new();

fn database_keys() -> &'static std::sync::Mutex<std::collections::HashMap<PathBuf, String>> {
    DATABASE_KEYS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

pub(crate) fn set_database_key(path: &Path, password: &str) -> Result<(), String> {
    database_keys()
        .lock()
        .map_err(|error| error.to_string())?
        .insert(path.to_path_buf(), password.to_owned());
    Ok(())
}

fn clear_database_key(path: &Path) {
    if let Ok(mut keys) = database_keys().lock() {
        keys.remove(path);
    }
}

fn remove_file_if_exists(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

fn database_key(path: &Path) -> Result<Option<String>, String> {
    database_keys()
        .lock()
        .map_err(|error| error.to_string())
        .map(|keys| keys.get(path).cloned())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UiPreferences {
    pub(crate) style: UiStyle,
    pub(crate) dark_theme: bool,
    pub(crate) luma_glass_effects_enabled: bool,
}

#[derive(Deserialize, Serialize)]
struct StoredUiPreferences {
    style: String,
    dark_theme: bool,
    #[serde(default = "default_luma_glass_effects_enabled")]
    luma_glass_effects_enabled: bool,
}

fn default_luma_glass_effects_enabled() -> bool {
    true
}

fn ui_preferences_file(database_path: &Path) -> PathBuf {
    database_path.with_file_name("ui-preferences.json")
}

pub(crate) fn load_ui_preferences_file(
    database_path: &Path,
) -> Result<Option<UiPreferences>, String> {
    let path = ui_preferences_file(database_path);
    let contents = match std::fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let stored: StoredUiPreferences =
        serde_json::from_str(&contents).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(Some(UiPreferences {
        style: UiStyle::from_code(&stored.style),
        dark_theme: stored.dark_theme,
        luma_glass_effects_enabled: stored.luma_glass_effects_enabled,
    }))
}

pub(crate) fn save_ui_preferences_file(
    database_path: &Path,
    style: UiStyle,
    dark_theme: bool,
    luma_glass_effects_enabled: bool,
) -> Result<(), String> {
    let path = ui_preferences_file(database_path);
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let contents = serde_json::to_vec(&StoredUiPreferences {
        style: style.code().to_owned(),
        dark_theme,
        luma_glass_effects_enabled,
    })
    .map_err(|error| error.to_string())?;
    std::fs::write(&path, contents).map_err(|error| format!("{}: {error}", path.display()))
}

pub(crate) fn open_database_connection(path: &Path) -> Result<Connection, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    if let Some(key) = database_key(path)? {
        connection
            .pragma_update(None, "key", key)
            .map_err(|error| error.to_string())?;
        connection
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| error.to_string())?;
    }
    Ok(connection)
}

pub(crate) fn initialize_database(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let connection = open_database_connection(path)?;
    connection
        .execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;
             CREATE TABLE IF NOT EXISTS projects (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 description TEXT NOT NULL DEFAULT '',
                 created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS stickers (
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
                 updated_at INTEGER NOT NULL,
                 strokes TEXT NOT NULL DEFAULT '[]',
                 image_data TEXT,
                 locked INTEGER NOT NULL DEFAULT 0,
                 marker TEXT NOT NULL DEFAULT 'none',
                 marker_text TEXT NOT NULL DEFAULT '',
                 marker_icon TEXT NOT NULL DEFAULT '!',
                 text_styles TEXT NOT NULL DEFAULT '[]',
                 note_arrows TEXT NOT NULL DEFAULT '[]',
                 positioned_text TEXT NOT NULL DEFAULT '[]'
             );
             CREATE TABLE IF NOT EXISTS drawings (
                 project_id TEXT PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
                 image_data TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS note_comments (
                 id TEXT PRIMARY KEY,
                 sticker_id TEXT NOT NULL REFERENCES stickers(id) ON DELETE CASCADE,
                 author_id TEXT NOT NULL DEFAULT '',
                 author TEXT NOT NULL,
                 body TEXT NOT NULL,
                 created_at INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS note_comments_by_sticker
                 ON note_comments (sticker_id, created_at, id);
             CREATE TABLE IF NOT EXISTS comment_read_receipts (
                 reader_id TEXT NOT NULL,
                 sticker_id TEXT NOT NULL,
                 comment_id TEXT NOT NULL,
                 PRIMARY KEY (reader_id, comment_id)
             );
             CREATE INDEX IF NOT EXISTS comment_read_receipts_by_sticker
                 ON comment_read_receipts (reader_id, sticker_id);
             CREATE TABLE IF NOT EXISTS project_preferences (
                 project_id TEXT PRIMARY KEY,
                 is_favorite INTEGER NOT NULL DEFAULT 0,
                 last_opened_at INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS app_settings (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );",
        )
        .map_err(|e| e.to_string())?;
    let project_columns = {
        let mut statement = connection
            .prepare("PRAGMA table_info(projects)")
            .map_err(|e| e.to_string())?;
        statement
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };
    if !project_columns.iter().any(|column| column == "description") {
        connection
            .execute(
                "ALTER TABLE projects ADD COLUMN description TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    let columns = {
        let mut statement = connection
            .prepare("PRAGMA table_info(stickers)")
            .map_err(|e| e.to_string())?;
        statement
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };
    if !columns.iter().any(|column| column == "strokes") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN strokes TEXT NOT NULL DEFAULT '[]'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "image_data") {
        connection
            .execute("ALTER TABLE stickers ADD COLUMN image_data TEXT", [])
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "locked") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN locked INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "marker") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN marker TEXT NOT NULL DEFAULT 'none'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "marker_text") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN marker_text TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "marker_icon") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN marker_icon TEXT NOT NULL DEFAULT '!'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "text_styles") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN text_styles TEXT NOT NULL DEFAULT '[]'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "note_arrows") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN note_arrows TEXT NOT NULL DEFAULT '[]'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    if !columns.iter().any(|column| column == "positioned_text") {
        connection
            .execute(
                "ALTER TABLE stickers ADD COLUMN positioned_text TEXT NOT NULL DEFAULT '[]'",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    let comment_columns = {
        let mut statement = connection
            .prepare("PRAGMA table_info(note_comments)")
            .map_err(|e| e.to_string())?;
        statement
            .query_map([], |row| row.get::<_, String>(1))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?
    };
    if !comment_columns.iter().any(|column| column == "author_id") {
        connection
            .execute(
                "ALTER TABLE note_comments ADD COLUMN author_id TEXT NOT NULL DEFAULT ''",
                [],
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn load_ui_language_db(path: &Path) -> Result<UiLanguage, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let language = connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='ui_language'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    Ok(language
        .as_deref()
        .map(UiLanguage::from_code)
        .unwrap_or(UiLanguage::English))
}

pub(crate) fn load_ui_style_db(path: &Path) -> Result<UiStyle, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let style = connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='ui_style'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    Ok(style
        .as_deref()
        .map(UiStyle::from_code)
        .unwrap_or(UiStyle::Minimalist))
}

pub(crate) fn load_local_password_hash_db(path: &Path) -> Result<Option<String>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='local_password_hash'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| error.to_string())
}

pub(crate) fn save_local_password_hash_db(path: &Path, hash: &str) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO app_settings (key, value) VALUES ('local_password_hash', ?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [hash],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn create_local_password_hash(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| error.to_string())
}

fn verify_local_password_hash(password: &str, hash: &str) -> Result<(), String> {
    let parsed = PasswordHash::new(hash).map_err(|error| error.to_string())?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| "Неверный пароль.".to_owned())
}

fn load_plaintext_password_hash(path: &Path) -> Result<Option<String>, String> {
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    let settings_exist = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='app_settings')",
            [],
            |row| row.get::<_, bool>(0),
        )
        .map_err(|error| error.to_string())?;
    if !settings_exist {
        return Ok(None);
    }
    connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='local_password_hash'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| error.to_string())
}

pub(crate) fn unlock_database(path: &Path, password: &str) -> Result<String, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let legacy_path = path.with_extension("sqlite3.unencrypted");
    if !path.exists() && legacy_path.exists() {
        std::fs::rename(&legacy_path, path).map_err(|error| {
            format!(
                "Не удалось восстановить исходную базу {}: {error}",
                legacy_path.display()
            )
        })?;
    }

    if !path.exists()
        || std::fs::metadata(path)
            .map_err(|error| error.to_string())?
            .len()
            == 0
    {
        set_database_key(path, password)?;
        let result = (|| {
            initialize_database(path)?;
            let hash = create_local_password_hash(password)?;
            save_local_password_hash_db(path, &hash)?;
            Ok(hash)
        })();
        return match result {
            Ok(hash) => Ok(hash),
            Err(error) => {
                clear_database_key(path);
                for sidecar in [
                    path.with_extension("sqlite3-wal"),
                    path.with_extension("sqlite3-shm"),
                ] {
                    if let Err(cleanup_error) = remove_file_if_exists(&sidecar) {
                        return Err(format!(
                            "{error}; failed to remove partial database: {cleanup_error}"
                        ));
                    }
                }
                if let Err(cleanup_error) = remove_file_if_exists(path) {
                    return Err(format!(
                        "{error}; failed to remove partial database: {cleanup_error}"
                    ));
                }
                Err(error)
            }
        };
    }

    let mut header = [0; 16];
    let mut file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    use std::io::Read;
    let header_len = file.read(&mut header).map_err(|error| error.to_string())?;
    let is_plaintext = header_len == header.len() && &header == b"SQLite format 3\0";

    if is_plaintext {
        let existing_hash = load_plaintext_password_hash(path)?;
        if let Some(hash) = existing_hash.as_deref() {
            verify_local_password_hash(password, hash)?;
        }
        initialize_database(path)?;
        let hash = match existing_hash {
            Some(hash) => hash,
            None => {
                let hash = create_local_password_hash(password)?;
                save_local_password_hash_db(path, &hash)?;
                hash
            }
        };
        if load_local_password_hash_db(path)?.is_none() {
            save_local_password_hash_db(path, &hash)?;
        }
        encrypt_legacy_database(path, password)?;
        set_database_key(path, password)?;
        initialize_database(path)?;
        return Ok(hash);
    }

    set_database_key(path, password)?;
    let result: Result<String, String> = (|| {
        let connection = open_database_connection(path)?;
        drop(connection);
        let existing_hash = load_local_password_hash_db(path)?;
        if let Some(hash) = existing_hash {
            verify_local_password_hash(password, &hash)?;
            Ok(hash)
        } else {
            let hash = create_local_password_hash(password)?;
            save_local_password_hash_db(path, &hash)?;
            Ok(hash)
        }
    })();
    if result.is_err() {
        clear_database_key(path);
    }
    let hash = result.map_err(|error| {
        let error_lower = error.to_ascii_lowercase();
        if error_lower.contains("not a database") || error_lower.contains("encrypted") {
            "Неверный пароль или повреждённый файл базы данных.".to_owned()
        } else {
            error
        }
    })?;
    initialize_database(path)?;
    remove_plaintext_migration_copy(path)?;
    Ok(hash)
}

pub(crate) fn change_local_database_password(
    path: &Path,
    current_password: &str,
    new_password: &str,
) -> Result<String, String> {
    if new_password.trim().len() < 8 {
        return Err("Новый пароль должен содержать не менее 8 символов.".to_owned());
    }
    unlock_database(path, current_password)?;
    let new_hash = create_local_password_hash(new_password)?;
    let temporary_path = path.with_extension(format!("rekey-{}.tmp", Uuid::new_v4()));
    let backup_path = path.with_extension(format!("old-{}.encrypted", Uuid::new_v4()));
    let export_result = (|| {
        let source = open_database_connection(path)?;
        let (busy, log_pages, checkpointed_pages) = source
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|error| error.to_string())?;
        if busy != 0 || log_pages != checkpointed_pages {
            return Err("Не удалось безопасно подготовить хранилище к смене пароля.".to_owned());
        }
        let temporary_name = temporary_path.to_string_lossy().into_owned();
        source
            .execute(
                "ATTACH DATABASE ?1 AS rekeyed KEY ?2",
                params![temporary_name, new_password],
            )
            .map_err(|error| error.to_string())?;
        source
            .query_row("SELECT sqlcipher_export('rekeyed')", [], |_| Ok(()))
            .map_err(|error| error.to_string())?;
        source
            .execute_batch("DETACH DATABASE rekeyed")
            .map_err(|error| error.to_string())?;
        drop(source);

        let temporary = Connection::open(&temporary_path).map_err(|error| error.to_string())?;
        temporary
            .pragma_update(None, "key", new_password)
            .map_err(|error| error.to_string())?;
        temporary
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| error.to_string())?;
        let updated = temporary
            .execute(
                "UPDATE app_settings SET value=?1 WHERE key='local_password_hash'",
                [&new_hash],
            )
            .map_err(|error| error.to_string())?;
        if updated != 1 {
            return Err("Не удалось обновить проверку пароля хранилища.".to_owned());
        }
        let (busy, log_pages, checkpointed_pages) = temporary
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|error| error.to_string())?;
        if busy != 0 || log_pages != checkpointed_pages {
            return Err("Не удалось завершить подготовку нового хранилища.".to_owned());
        }
        drop(temporary);
        Ok(())
    })();

    if let Err(error) = export_result {
        for sidecar in [
            temporary_path.with_extension("tmp-wal"),
            temporary_path.with_extension("tmp-shm"),
            temporary_path.clone(),
        ] {
            if let Err(cleanup_error) = remove_file_if_exists(&sidecar) {
                return Err(format!(
                    "{error}; не удалось удалить временный файл {}: {cleanup_error}",
                    sidecar.display()
                ));
            }
        }
        return Err(error);
    }

    for sidecar in [
        temporary_path.with_extension("tmp-wal"),
        temporary_path.with_extension("tmp-shm"),
        path.with_extension("sqlite3-wal"),
        path.with_extension("sqlite3-shm"),
    ] {
        if let Err(error) = remove_file_if_exists(&sidecar) {
            for temporary_file in [
                temporary_path.with_extension("tmp-wal"),
                temporary_path.with_extension("tmp-shm"),
                temporary_path.clone(),
            ] {
                if let Err(cleanup_error) = remove_file_if_exists(&temporary_file) {
                    return Err(format!(
                        "Не удалось безопасно подготовить файлы хранилища к замене: {error}; не удалось удалить временный файл {}: {cleanup_error}",
                        temporary_file.display()
                    ));
                }
            }
            return Err(format!(
                "Не удалось безопасно подготовить файлы хранилища к замене: {error}"
            ));
        }
    }

    if let Err(error) = std::fs::rename(path, &backup_path) {
        for temporary_file in [
            temporary_path.with_extension("tmp-wal"),
            temporary_path.with_extension("tmp-shm"),
            temporary_path.clone(),
        ] {
            if let Err(cleanup_error) = remove_file_if_exists(&temporary_file) {
                return Err(format!(
                    "{error}; не удалось удалить временный файл {}: {cleanup_error}",
                    temporary_file.display()
                ));
            }
        }
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::rename(&temporary_path, path) {
        let restore_error = std::fs::rename(&backup_path, path).err();
        let cleanup_error = [
            temporary_path.with_extension("tmp-wal"),
            temporary_path.with_extension("tmp-shm"),
            temporary_path,
        ]
        .into_iter()
        .find_map(|temporary_file| {
            remove_file_if_exists(&temporary_file)
                .err()
                .map(|error| format!("{}: {error}", temporary_file.display()))
        });
        return Err(match restore_error {
            Some(restore_error) => {
                format!(
                    "{error}; additionally failed restoring original database: {restore_error}; temporary cleanup: {}",
                    cleanup_error.unwrap_or_else(|| "successful".to_owned())
                )
            }
            None => format!(
                "{error}; temporary cleanup: {}",
                cleanup_error.unwrap_or_else(|| "successful".to_owned())
            ),
        });
    }

    if let Err(error) = set_database_key(path, new_password) {
        let remove_error = remove_file_if_exists(path).err();
        let restore_error = std::fs::rename(&backup_path, path).err();
        let key_error = set_database_key(path, current_password).err();
        return Err(format!(
            "Не удалось переключить ключ после смены пароля: {error}; восстановление исходного хранилища: удалить новую базу: {}; вернуть резервную копию: {}; восстановить ключ: {}",
            remove_error.map_or_else(|| "успешно".to_owned(), |error| error),
            restore_error.map_or_else(|| "успешно".to_owned(), |error| error.to_string()),
            key_error.map_or_else(|| "успешно".to_owned(), |error| error),
        ));
    }
    let validation = open_database_connection(path).and_then(|connection| {
        let stored_hash = connection
            .query_row(
                "SELECT value FROM app_settings WHERE key='local_password_hash'",
                [],
                |row| row.get::<_, String>(0),
            )
            .map_err(|error| error.to_string())?;
        if stored_hash == new_hash {
            Ok(())
        } else {
            Err("Новая проверка пароля не совпадает с сохранённой.".to_owned())
        }
    });
    if let Err(error) = validation {
        clear_database_key(path);
        let remove_error = remove_file_if_exists(path).err();
        let restore_error = std::fs::rename(&backup_path, path).err();
        let key_error = set_database_key(path, current_password).err();
        return Err(format!(
            "{error}; восстановление исходного хранилища: удалить новую базу: {}; вернуть резервную копию: {}; восстановить ключ: {}",
            remove_error.map_or_else(|| "успешно".to_owned(), |error| error),
            restore_error.map_or_else(|| "успешно".to_owned(), |error| error.to_string()),
            key_error.map_or_else(|| "успешно".to_owned(), |error| error),
        ));
    }

    remove_file_if_exists(&backup_path).map_err(|error| {
        format!(
            "Пароль изменён, но не удалось удалить зашифрованную резервную копию {}: {error}",
            backup_path.display()
        )
    })?;
    Ok(new_hash)
}

fn remove_plaintext_migration_copy(path: &Path) -> Result<(), String> {
    let legacy_path = path.with_extension("sqlite3.unencrypted");
    if !legacy_path.exists() {
        return Ok(());
    }
    let mut header = [0; 16];
    let mut file = std::fs::File::open(&legacy_path).map_err(|error| error.to_string())?;
    use std::io::Read;
    let header_len = file.read(&mut header).map_err(|error| error.to_string())?;
    if header_len == header.len() && &header == b"SQLite format 3\0" {
        std::fs::remove_file(&legacy_path).map_err(|error| {
            format!(
                "Не удалось удалить незашифрованную копию базы {}: {error}",
                legacy_path.display()
            )
        })?;
    }
    Ok(())
}

fn encrypt_legacy_database(path: &Path, password: &str) -> Result<(), String> {
    let temporary_path = path.with_extension(format!("encrypted-{}.tmp", Uuid::new_v4()));
    let legacy_path = path.with_extension("sqlite3.unencrypted");
    if legacy_path.exists() {
        return Err(format!(
            "Найдена незашифрованная копия базы: {}",
            legacy_path.display()
        ));
    }

    let export_result = (|| {
        let source = Connection::open(path).map_err(|error| error.to_string())?;
        let (busy, log_pages, checkpointed_pages) = source
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|error| error.to_string())?;
        if busy != 0 || log_pages != checkpointed_pages {
            return Err("Не удалось безопасно подготовить базу к шифрованию.".to_owned());
        }
        let temporary_name = temporary_path.to_string_lossy().into_owned();
        source
            .execute(
                "ATTACH DATABASE ?1 AS encrypted KEY ?2",
                params![temporary_name, password],
            )
            .map_err(|error| error.to_string())?;
        source
            .query_row("SELECT sqlcipher_export('encrypted')", [], |_| Ok(()))
            .map_err(|error| error.to_string())?;
        source
            .execute_batch("DETACH DATABASE encrypted")
            .map_err(|error| error.to_string())?;
        drop(source);

        for sidecar in [
            path.with_extension("sqlite3-wal"),
            path.with_extension("sqlite3-shm"),
        ] {
            match std::fs::remove_file(sidecar) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        std::fs::rename(path, &legacy_path).map_err(|error| error.to_string())?;
        if let Err(error) = std::fs::rename(&temporary_path, path) {
            let restore_error = std::fs::rename(&legacy_path, path).err();
            return Err(match restore_error {
                Some(restore_error) => {
                    format!(
                        "{error}; additionally failed restoring original database: {restore_error}"
                    )
                }
                None => error.to_string(),
            });
        }
        std::fs::remove_file(&legacy_path).map_err(|error| {
            format!(
                "База зашифрована, но не удалось удалить старую незашифрованную копию {}: {error}",
                legacy_path.display()
            )
        })?;
        Ok(())
    })();

    match export_result {
        Ok(()) => Ok(()),
        Err(error) => {
            for path in [
                temporary_path.with_extension("tmp-wal"),
                temporary_path.with_extension("tmp-shm"),
                temporary_path,
            ] {
                if let Err(cleanup_error) = remove_file_if_exists(&path) {
                    return Err(format!(
                        "{error}; failed to remove temporary encrypted database {}: {cleanup_error}",
                        path.display()
                    ));
                }
            }
            Err(error)
        }
    }
}

pub(crate) fn create_database_backup(source_path: &Path, backup_path: &Path) -> Result<(), String> {
    if backup_path.exists() {
        return Err("Файл с таким именем уже существует.".to_owned());
    }
    let password =
        database_key(source_path)?.ok_or_else(|| "Хранилище ещё не разблокировано.".to_owned())?;
    set_database_key(backup_path, &password)?;
    let result = (|| {
        if let Some(parent) = backup_path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(backup_path)
            .map_err(|error| error.to_string())?;
        let source = open_database_connection(source_path)?;
        let mut destination = Connection::open(backup_path).map_err(|error| error.to_string())?;
        destination
            .pragma_update(None, "key", &password)
            .map_err(|error| error.to_string())?;
        destination
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| error.to_string())?;
        let backup = rusqlite::backup::Backup::new(&source, &mut destination)
            .map_err(|error| error.to_string())?;
        backup
            .run_to_completion(16, std::time::Duration::from_millis(100), None)
            .map_err(|error| error.to_string())?;
        drop(backup);
        drop(destination);
        Ok(())
    })();
    clear_database_key(backup_path);
    match result {
        Ok(()) => Ok(()),
        Err(error) => {
            for path in [
                backup_path.with_extension("sqlite3-wal"),
                backup_path.with_extension("sqlite3-shm"),
                backup_path.to_path_buf(),
            ] {
                if let Err(cleanup_error) = remove_file_if_exists(&path) {
                    return Err(format!(
                        "{error}; failed to remove incomplete backup {}: {cleanup_error}",
                        path.display()
                    ));
                }
            }
            Err(error)
        }
    }
}

pub(crate) fn save_ui_language_db(path: &Path, language: UiLanguage) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO app_settings (key, value) VALUES ('ui_language', ?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [language.code()],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn save_ui_style_db(path: &Path, style: UiStyle) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO app_settings (key, value) VALUES ('ui_style', ?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [style.code()],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn load_comment_author_db(path: &Path) -> Result<String, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='comment_author'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map(|name| name.unwrap_or_default())
        .map_err(|error| error.to_string())
}

pub(crate) fn load_or_create_comment_author_id_db(path: &Path) -> Result<String, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let existing = connection
        .query_row(
            "SELECT value FROM app_settings WHERE key='comment_author_id'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    if let Some(author_id) = existing.filter(|id| !id.trim().is_empty()) {
        return Ok(author_id);
    }
    let author_id = Uuid::new_v4().to_string();
    connection
        .execute(
            "INSERT INTO app_settings (key, value) VALUES ('comment_author_id', ?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [&author_id],
        )
        .map_err(|error| error.to_string())?;
    Ok(author_id)
}

pub(crate) fn save_comment_author_db(path: &Path, author: &str) -> Result<(), String> {
    let author = author.trim();
    if author.chars().count() > 60 {
        return Err("Имя автора не должно превышать 60 символов.".to_owned());
    }
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO app_settings (key, value) VALUES ('comment_author', ?1)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [author],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn load_project_comment_authors_db(
    path: &Path,
    project_id: &str,
) -> Result<Vec<CommentAuthor>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare(
            "SELECT DISTINCT nc.author_id, nc.author
             FROM note_comments nc
             JOIN stickers s ON s.id = nc.sticker_id
             WHERE s.project_id = ?1",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([project_id], |row| {
            Ok(CommentAuthor {
                author_id: row.get(0)?,
                name: row.get(1)?,
            })
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

pub(crate) fn load_note_comments_db(
    path: &Path,
    sticker_id: &str,
) -> Result<Vec<NoteComment>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare(
            "SELECT id, sticker_id, author_id, author, body, created_at
             FROM note_comments WHERE sticker_id = ?1 ORDER BY created_at, id",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([sticker_id], |row| {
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
}

pub(crate) fn load_comment_read_ids_db(
    path: &Path,
    reader_id: &str,
    sticker_id: &str,
) -> Result<HashSet<String>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare(
            "SELECT comment_id FROM comment_read_receipts
             WHERE reader_id = ?1 AND sticker_id = ?2",
        )
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map(params![reader_id, sticker_id], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<HashSet<_>, _>>()
        .map_err(|error| error.to_string())
}

pub(crate) fn mark_note_comments_read_db(
    path: &Path,
    reader_id: &str,
    sticker_id: &str,
    comment_ids: &[String],
) -> Result<(), String> {
    let mut connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    for comment_id in comment_ids {
        transaction
            .execute(
                "INSERT OR IGNORE INTO comment_read_receipts
                 (reader_id, sticker_id, comment_id) VALUES (?1, ?2, ?3)",
                params![reader_id, sticker_id, comment_id],
            )
            .map_err(|error| error.to_string())?;
    }
    transaction.commit().map_err(|error| error.to_string())
}

pub(crate) fn add_note_comment_db(
    path: &Path,
    sticker_id: &str,
    author_id: &str,
    author: &str,
    body: &str,
) -> Result<NoteComment, String> {
    let mut connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|error| error.to_string())?;
    let transaction = connection
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(|error| error.to_string())?;
    let project_id: Option<String> = transaction
        .query_row(
            "SELECT project_id FROM stickers WHERE id = ?1",
            [sticker_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    let project_id = project_id.ok_or_else(|| "Стикер не найден.".to_owned())?;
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
    let normalized_author = normalize_comment_author(author);
    if authors.iter().any(|existing| {
        existing.author_id != author_id
            && normalize_comment_author(&existing.name) == normalized_author
    }) {
        return Err(DUPLICATE_COMMENT_AUTHOR_ERROR.to_owned());
    }
    let comment = NoteComment {
        id: Uuid::new_v4().to_string(),
        sticker_id: sticker_id.to_owned(),
        author_id: author_id.to_owned(),
        author: author.trim().to_owned(),
        body: body.trim().to_owned(),
        created_at: now(),
    };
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
    Ok(comment)
}

pub(crate) fn load_projects_db(path: &Path) -> Result<Vec<Project>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT id, name, description, created_at FROM projects ORDER BY created_at")
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

pub(crate) fn load_project_summaries_db(path: &Path) -> Result<Vec<ProjectSummary>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let preferences = load_project_preferences_db(path)?;
    let projects = load_projects_db(path)?;
    let mut summaries = Vec::with_capacity(projects.len());
    for project in projects {
        let count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM stickers WHERE project_id=?1",
                [&project.id],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        let preview = {
            let mut statement = connection
                .prepare(
                    "SELECT title, color, shape, x, y, width, height FROM stickers
                     WHERE project_id=?1 ORDER BY updated_at DESC LIMIT 5",
                )
                .map_err(|error| error.to_string())?;
            let rows = statement
                .query_map([&project.id], |row| {
                    Ok(ProjectPreviewSticker {
                        title: row.get(0)?,
                        color: row.get(1)?,
                        shape: row.get(2)?,
                        x: row.get(3)?,
                        y: row.get(4)?,
                        width: row.get(5)?,
                        height: row.get(6)?,
                    })
                })
                .map_err(|error| error.to_string())?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };
        let (is_favorite, last_opened_at) =
            preferences.get(&project.id).copied().unwrap_or((false, 0));
        summaries.push(ProjectSummary {
            project,
            sticker_count: Some(count as usize),
            preview,
            is_favorite,
            last_opened_at,
        });
    }
    Ok(summaries)
}

pub(crate) fn load_project_preferences_db(
    path: &Path,
) -> Result<HashMap<String, (bool, i64)>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT project_id, is_favorite, last_opened_at FROM project_preferences")
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get::<_, bool>(1)?, row.get::<_, i64>(2)?),
            ))
        })
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<HashMap<_, _>, _>>()
        .map_err(|error| error.to_string())
}

pub(crate) fn update_project_opened_db(
    path: &Path,
    project_id: &str,
    opened_at: i64,
) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO project_preferences (project_id, last_opened_at) VALUES (?1, ?2)
             ON CONFLICT(project_id) DO UPDATE SET last_opened_at=excluded.last_opened_at",
            params![project_id, opened_at],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn set_project_favorite_db(
    path: &Path,
    project_id: &str,
    is_favorite: bool,
) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO project_preferences (project_id, is_favorite) VALUES (?1, ?2)
             ON CONFLICT(project_id) DO UPDATE SET is_favorite=excluded.is_favorite",
            params![project_id, is_favorite],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn load_stickers_db(path: &Path, project_id: &str) -> Result<Vec<Sticker>, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let mut statement = connection
        .prepare("SELECT id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at, strokes, image_data, locked, marker, marker_text, marker_icon, text_styles, note_arrows, positioned_text FROM stickers WHERE project_id=?1 ORDER BY updated_at")
        .map_err(|error| error.to_string())?;
    let rows = statement
        .query_map([project_id], sticker_from_row)
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

pub(crate) fn create_project_db(path: &Path, project: &Project) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO projects (id, name, description, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                project.id,
                project.name,
                project.description,
                project.created_at
            ],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn rename_project_db(
    path: &Path,
    project_id: &str,
    name: &str,
) -> Result<Project, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let changed = connection
        .execute(
            "UPDATE projects SET name=?1 WHERE id=?2",
            params![name, project_id],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Проект не найден.".to_owned());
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
        .map_err(|error| error.to_string())
}

pub(crate) fn update_project_description_db(
    path: &Path,
    project_id: &str,
    description: &str,
) -> Result<Project, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let changed = connection
        .execute(
            "UPDATE projects SET description=?1 WHERE id=?2",
            params![description, project_id],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Проект не найден.".to_owned());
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
        .map_err(|error| error.to_string())
}

pub(crate) fn delete_project_db(path: &Path, project_id: &str) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|error| error.to_string())?;
    let changed = connection
        .execute("DELETE FROM projects WHERE id=?1", [project_id])
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Проект не найден.".to_owned());
    }
    Ok(())
}

pub(crate) fn create_sticker_db(path: &Path, sticker: &Sticker) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let strokes = serde_json::to_string(&sticker.strokes).map_err(|error| error.to_string())?;
    let positioned_text =
        serde_json::to_string(&sticker.positioned_text).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO stickers (id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at, strokes, image_data, locked, marker, marker_text, marker_icon, text_styles, note_arrows, positioned_text) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
            params![sticker.id, sticker.project_id, sticker.title, sticker.body, sticker.color, sticker.shape, sticker.x, sticker.y, sticker.width, sticker.height, sticker.group_name, sticker.updated_at, strokes, sticker.image_data, sticker.locked, sticker.marker, sticker.marker_text, sticker.marker_icon, serde_json::to_string(&sticker.text_styles).map_err(|error| error.to_string())?, serde_json::to_string(&sticker.note_arrows).map_err(|error| error.to_string())?, positioned_text],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn save_sticker_db(path: &Path, sticker: &Sticker) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let strokes = serde_json::to_string(&sticker.strokes).map_err(|error| error.to_string())?;
    let positioned_text =
        serde_json::to_string(&sticker.positioned_text).map_err(|error| error.to_string())?;
    let changed = connection
        .execute(
            "UPDATE stickers SET title=?1, body=?2, color=?3, shape=?4, x=?5, y=?6, width=?7, height=?8, group_name=?9, updated_at=?10, strokes=?11, image_data=?12, locked=?13, marker=?14, marker_text=?15, marker_icon=?16, text_styles=?17, note_arrows=?18, positioned_text=?19 WHERE id=?20",
            params![sticker.title, sticker.body, sticker.color, sticker.shape, sticker.x, sticker.y, sticker.width, sticker.height, sticker.group_name, sticker.updated_at, strokes, sticker.image_data, sticker.locked, sticker.marker, sticker.marker_text, sticker.marker_icon, serde_json::to_string(&sticker.text_styles).map_err(|error| error.to_string())?, serde_json::to_string(&sticker.note_arrows).map_err(|error| error.to_string())?, positioned_text, sticker.id],
        )
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Стикер не найден.".to_owned());
    }
    Ok(())
}

pub(crate) fn sticker_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Sticker> {
    let strokes_json: String = row.get(12)?;
    let strokes = serde_json::from_str(&strokes_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(12, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let text_styles_json: String = row.get(18)?;
    let text_styles = serde_json::from_str(&text_styles_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(18, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let note_arrows_json: String = row.get(19)?;
    let note_arrows = serde_json::from_str(&note_arrows_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(19, rusqlite::types::Type::Text, Box::new(error))
    })?;
    let positioned_text_json: String = row.get(20)?;
    let positioned_text = serde_json::from_str(&positioned_text_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(20, rusqlite::types::Type::Text, Box::new(error))
    })?;
    Ok(Sticker {
        id: row.get(0)?,
        project_id: row.get(1)?,
        title: row.get(2)?,
        body: row.get(3)?,
        color: row.get(4)?,
        shape: row.get(5)?,
        x: row.get(6)?,
        y: row.get(7)?,
        width: row.get(8)?,
        height: row.get(9)?,
        group_name: row.get(10)?,
        updated_at: row.get(11)?,
        strokes,
        image_data: row.get(13)?,
        locked: row.get(14)?,
        marker: row.get(15)?,
        marker_text: row.get(16)?,
        marker_icon: row.get(17)?,
        text_styles,
        note_arrows,
        positioned_text,
    })
}

pub(crate) fn delete_sticker_db(path: &Path, id: &str) -> Result<(), String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|error| error.to_string())?;
    let changed = connection
        .execute("DELETE FROM stickers WHERE id=?1", [id])
        .map_err(|error| error.to_string())?;
    if changed == 0 {
        return Err("Стикер не найден.".to_owned());
    }
    Ok(())
}

pub(crate) fn load_drawing_db(path: &Path, project_id: &str) -> Result<Vec<Vec<[f32; 2]>>, String> {
    load_drawing_data_db(path, project_id).map(|drawing| drawing.strokes)
}

pub(crate) fn load_drawing_data_db(path: &Path, project_id: &str) -> Result<DrawingData, String> {
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let data: Option<String> = connection
        .query_row(
            "SELECT image_data FROM drawings WHERE project_id=?1",
            [project_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    match data {
        Some(data) => serde_json::from_str::<DrawingData>(&data)
            .map_err(|error| format!("Не удалось прочитать рисунок: {error}")),
        None => Ok(DrawingData::default()),
    }
}

pub(crate) fn save_drawing_db(
    path: &Path,
    project_id: &str,
    drawing: &DrawingData,
) -> Result<(), String> {
    let data = serde_json::to_string(drawing).map_err(|error| error.to_string())?;
    let connection = open_database_connection(path).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO drawings (project_id, image_data) VALUES (?1, ?2) ON CONFLICT(project_id) DO UPDATE SET image_data=excluded.image_data",
            params![project_id, data],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

pub(crate) fn restore_board_db(
    path: &Path,
    project_id: &str,
    stickers: &[Sticker],
    drawing: &DrawingData,
) -> Result<(), String> {
    let mut connection = open_database_connection(path).map_err(|error| error.to_string())?;
    let transaction = connection
        .transaction()
        .map_err(|error| error.to_string())?;
    transaction
        .execute("DELETE FROM stickers WHERE project_id=?1", [project_id])
        .map_err(|error| error.to_string())?;
    for sticker in stickers {
        if sticker.project_id != project_id {
            return Err("Стикер принадлежит другому проекту.".to_owned());
        }
        let strokes = serde_json::to_string(&sticker.strokes).map_err(|error| error.to_string())?;
        let text_styles =
            serde_json::to_string(&sticker.text_styles).map_err(|error| error.to_string())?;
        let note_arrows =
            serde_json::to_string(&sticker.note_arrows).map_err(|error| error.to_string())?;
        let positioned_text =
            serde_json::to_string(&sticker.positioned_text).map_err(|error| error.to_string())?;
        transaction
            .execute(
                "INSERT INTO stickers (id, project_id, title, body, color, shape, x, y, width, height, group_name, updated_at, strokes, image_data, locked, marker, marker_text, marker_icon, text_styles, note_arrows, positioned_text) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
                params![sticker.id, sticker.project_id, sticker.title, sticker.body, sticker.color, sticker.shape, sticker.x, sticker.y, sticker.width, sticker.height, sticker.group_name, sticker.updated_at, strokes, sticker.image_data, sticker.locked, sticker.marker, sticker.marker_text, sticker.marker_icon, text_styles, note_arrows, positioned_text],
            )
            .map_err(|error| error.to_string())?;
    }
    let image_data = serde_json::to_string(drawing).map_err(|error| error.to_string())?;
    transaction
        .execute(
            "INSERT INTO drawings (project_id, image_data) VALUES (?1, ?2) ON CONFLICT(project_id) DO UPDATE SET image_data=excluded.image_data",
            params![project_id, image_data],
        )
        .map_err(|error| error.to_string())?;
    transaction.commit().map_err(|error| error.to_string())
}
