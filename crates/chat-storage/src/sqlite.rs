use chat_core::{
    sanitize_csv_cell, AppSettings, ChatMessage, OverlayBounds, Platform, StatsSummary,
    TimelineBucket, TopUserStat,
};
use chrono::Utc;
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Clone)]
pub struct Storage {
    conn: Arc<Mutex<Connection>>,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        storage.configure_and_migrate(true)?;
        Ok(storage)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let storage = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        storage.configure_and_migrate(false)?;
        Ok(storage)
    }

    fn configure_and_migrate(&self, enable_wal: bool) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        if enable_wal {
            conn.pragma_update(None, "journal_mode", "WAL")?;
            conn.pragma_update(None, "synchronous", "NORMAL")?;
        }
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS settings_kv (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS messages (
                id TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                username TEXT NOT NULL,
                message TEXT NOT NULL,
                event_type TEXT NOT NULL,
                timestamp INTEGER NOT NULL,
                diamonds INTEGER NOT NULL DEFAULT 0,
                bits INTEGER NOT NULL DEFAULT 0,
                payload_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_messages_ts ON messages(timestamp DESC);
            CREATE INDEX IF NOT EXISTS idx_messages_platform_ts ON messages(platform, timestamp DESC);
            "#,
        )?;
        Ok(())
    }

    pub fn load_settings(&self) -> Result<AppSettings, StorageError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT value_json FROM settings_kv WHERE key = 'app_settings'")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let json_str: String = row.get(0)?;
            let parsed: AppSettings = serde_json::from_str(&json_str)?;
            Ok(parsed.validated())
        } else {
            Ok(AppSettings::default())
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<AppSettings, StorageError> {
        let clean = settings.clone().validated();
        let json_str = serde_json::to_string(&clean)?;
        let now = Utc::now().timestamp_millis();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO settings_kv(key, value_json, updated_at) VALUES ('app_settings', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![json_str, now],
        )?;
        Ok(clean)
    }

    pub fn load_bounds(&self) -> Result<OverlayBounds, StorageError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT value_json FROM settings_kv WHERE key = 'overlay_bounds'")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let json_str: String = row.get(0)?;
            let parsed: OverlayBounds = serde_json::from_str(&json_str)?;
            Ok(parsed)
        } else {
            Ok(OverlayBounds::default())
        }
    }

    pub fn save_bounds(&self, bounds: &OverlayBounds) -> Result<(), StorageError> {
        let json_str = serde_json::to_string(bounds)?;
        let now = Utc::now().timestamp_millis();
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO settings_kv(key, value_json, updated_at) VALUES ('overlay_bounds', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![json_str, now],
        )?;
        Ok(())
    }

    pub fn insert_message(&self, msg: &ChatMessage) -> Result<(), StorageError> {
        let payload_json = serde_json::to_string(msg)?;
        let diamonds = msg
            .extra
            .as_ref()
            .and_then(|e| e.diamond_count)
            .unwrap_or(0) as i64;
        let bits = msg.extra.as_ref().and_then(|e| e.bits).unwrap_or(0) as i64;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO messages
             (id, platform, username, message, event_type, timestamp, diamonds, bits, payload_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                msg.id,
                msg.platform.as_str(),
                msg.username,
                msg.message,
                msg.event_type.as_str(),
                msg.timestamp,
                diamonds,
                bits,
                payload_json
            ],
        )?;
        Ok(())
    }

    pub fn query_recent_messages(&self, limit: usize) -> Result<Vec<ChatMessage>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT payload_json FROM messages ORDER BY timestamp DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            if let Ok(msg) = serde_json::from_str::<ChatMessage>(&r?) {
                out.push(msg);
            }
        }
        out.reverse();
        Ok(out)
    }

    pub fn query_messages_since(&self, since_ms: i64) -> Result<Vec<ChatMessage>, StorageError> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT payload_json FROM messages WHERE timestamp >= ?1 ORDER BY timestamp ASC",
        )?;
        let rows = stmt.query_map(params![since_ms], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            if let Ok(msg) = serde_json::from_str::<ChatMessage>(&r?) {
                out.push(msg);
            }
        }
        Ok(out)
    }

    pub fn query_stats(&self, window_minutes: u32, now_ms: i64) -> Result<StatsSummary, StorageError> {
        let window_mins = window_minutes.max(1);
        let since_ms = now_ms - (window_mins as i64) * 60_000;
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT platform, username, event_type, timestamp, diamonds, bits
             FROM messages WHERE timestamp >= ?1 ORDER BY timestamp ASC",
        )?;

        let mut platform_counts: HashMap<String, usize> = HashMap::new();
        let mut event_counts: HashMap<String, usize> = HashMap::new();
        let mut user_counts: HashMap<(String, String), usize> = HashMap::new();
        let mut unique_set: HashSet<(String, String)> = HashSet::new();
        let mut bucket_counts: HashMap<i64, usize> = HashMap::new();
        let mut total_messages = 0usize;
        let mut total_diamonds = 0u64;
        let mut total_bits = 0u64;

        let rows = stmt.query_map(params![since_ms], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, i64>(5)?,
            ))
        })?;

        for row in rows {
            let (platform, username, event_type, ts, diamonds, bits) = row?;
            total_messages += 1;
            *platform_counts.entry(platform.clone()).or_insert(0) += 1;
            *event_counts.entry(event_type).or_insert(0) += 1;
            let key = (platform, username);
            unique_set.insert(key.clone());
            *user_counts.entry(key).or_insert(0) += 1;
            total_diamonds = total_diamonds.saturating_add(diamonds.max(0) as u64);
            total_bits = total_bits.saturating_add(bits.max(0) as u64);
            let minute_bucket = (ts / 60_000) * 60_000;
            *bucket_counts.entry(minute_bucket).or_insert(0) += 1;
        }

        let mut top_users: Vec<TopUserStat> = user_counts
            .into_iter()
            .filter_map(|((p, username), count)| {
                let platform = match p.as_str() {
                    "youtube" => Platform::YouTube,
                    "tiktok" => Platform::TikTok,
                    "twitch" => Platform::Twitch,
                    "kick" => Platform::Kick,
                    _ => return None,
                };
                Some(TopUserStat {
                    platform,
                    username,
                    count,
                })
            })
            .collect();
        top_users.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.username.cmp(&b.username)));
        top_users.truncate(10);

        let mut timeline: Vec<TimelineBucket> = bucket_counts
            .into_iter()
            .map(|(minute_ts, count)| TimelineBucket { minute_ts, count })
            .collect();
        timeline.sort_by_key(|b| b.minute_ts);

        Ok(StatsSummary {
            window_minutes: window_mins,
            total_messages,
            mpm: (total_messages as f64) / (window_mins as f64),
            unique_users: unique_set.len(),
            platform_counts,
            event_counts,
            total_diamonds,
            total_bits,
            top_users,
            timeline,
        })
    }

    pub fn export_csv(&self, window_minutes: u32, now_ms: i64) -> Result<String, StorageError> {
        let since_ms = now_ms - (window_minutes.max(1) as i64) * 60_000;
        let messages = self.query_messages_since(since_ms)?;
        let mut lines = Vec::with_capacity(messages.len() + 1);
        lines.push("timestamp,platform,username,message,eventType".to_string());
        for m in messages {
            let iso = chrono::DateTime::from_timestamp_millis(m.timestamp)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_else(|| m.timestamp.to_string());
            lines.push(format!(
                "{},{},{},{},{}",
                sanitize_csv_cell(&iso),
                sanitize_csv_cell(m.platform.as_str()),
                sanitize_csv_cell(&m.username),
                sanitize_csv_cell(&m.message),
                sanitize_csv_cell(m.event_type.as_str()),
            ));
        }
        Ok(lines.join("\n"))
    }

    pub fn clear_messages(&self) -> Result<(), StorageError> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM messages", [])?;
        Ok(())
    }

    pub fn prune_older_than(&self, cutoff_ms: i64) -> Result<usize, StorageError> {
        let conn = self.conn.lock().unwrap();
        let deleted = conn.execute("DELETE FROM messages WHERE timestamp < ?1", params![cutoff_ms])?;
        Ok(deleted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chat_core::{ChatExtras, EventType};

    fn sample_msg(id: &str, platform: Platform, user: &str, text: &str, ts: i64) -> ChatMessage {
        ChatMessage {
            id: id.to_string(),
            platform,
            username: user.to_string(),
            avatar: String::new(),
            message: text.to_string(),
            timestamp: ts,
            badges: vec![],
            color: "#FFFFFF".to_string(),
            is_moderator: false,
            is_subscriber: false,
            is_verified: false,
            is_broadcaster: false,
            event_type: EventType::Chat,
            emotes: vec![],
            extra: None,
        }
    }

    #[test]
    fn settings_roundtrip_persists_and_validates() {
        let store = Storage::open_in_memory().unwrap();
        let settings = AppSettings {
            chat_width: 520,
            obs_server_port: 4040,
            ..Default::default()
        };
        store.save_settings(&settings).unwrap();

        let loaded = store.load_settings().unwrap();
        assert_eq!(loaded.chat_width, 520);
        assert_eq!(loaded.obs_server_port, 4040);
    }

    #[test]
    fn stats_and_csv_export_work_accurately_and_safely() {
        let store = Storage::open_in_memory().unwrap();
        let now = 1_700_000_000_000i64;
        let mut gift = sample_msg("1", Platform::TikTok, "=evilUser", "gg!", now - 10_000);
        gift.event_type = EventType::Gift;
        gift.extra = Some(ChatExtras {
            diamond_count: Some(99),
            ..Default::default()
        });
        store.insert_message(&gift).unwrap();
        store
            .insert_message(&sample_msg("2", Platform::Twitch, "alice:one", "+calc", now - 5_000))
            .unwrap();

        let stats = store.query_stats(5, now).unwrap();
        assert_eq!(stats.total_messages, 2);
        assert_eq!(stats.unique_users, 2);
        assert_eq!(stats.total_diamonds, 99);
        assert_eq!(stats.top_users.len(), 2);

        let csv = store.export_csv(5, now).unwrap();
        assert!(csv.contains("\"'=evilUser\""));
        assert!(csv.contains("\"'+calc\""));
    }
}
