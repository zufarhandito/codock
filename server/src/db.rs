//! SQLite WAL persistence for `codock-server`.
//!
//! PRIVACY GUARANTEE:
//! There is intentionally NO `chat_messages` table! All custom room chat messages live
//! strictly in RAM inside `hub.rs` and are destroyed the instant a room empties/closes.
//! SQLite only stores lightweight player profiles (with future-ready `tier` for Supporter Pass)
//! and future-ready Fishing Derby tournament tables.

use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::Mutex;

pub struct ServerDb {
    conn: Mutex<Connection>,
}

impl ServerDb {
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS players (
                player_id TEXT PRIMARY KEY,
                auth_provider TEXT NOT NULL DEFAULT 'guest',
                nickname TEXT NOT NULL,
                tier TEXT NOT NULL DEFAULT 'free',
                tier_expires_at INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                last_seen_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tournaments (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                mode TEXT NOT NULL,
                tackle_class TEXT NOT NULL DEFAULT 'equalized',
                biome_id TEXT NOT NULL,
                target_fish_id TEXT,
                starts_at INTEGER NOT NULL,
                ends_at INTEGER NOT NULL,
                status TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tournament_entries (
                tournament_id TEXT NOT NULL,
                player_id TEXT NOT NULL,
                nickname TEXT NOT NULL,
                best_weight_g INTEGER NOT NULL DEFAULT 0,
                total_weight_g INTEGER NOT NULL DEFAULT 0,
                catch_count INTEGER NOT NULL DEFAULT 0,
                last_catch_at INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (tournament_id, player_id)
            );
            ",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Upsert a connecting player and return their effective tier (`"free"` or `"supporter"`).
    pub fn upsert_player(
        &self,
        player_id: &str,
        auth_provider: &str,
        nickname: &str,
        now_unix: i64,
    ) -> String {
        let Ok(conn) = self.conn.lock() else {
            return "free".to_string();
        };
        let _ = conn.execute(
            "INSERT INTO players (player_id, auth_provider, nickname, tier, tier_expires_at, created_at, last_seen_at)
             VALUES (?1, ?2, ?3, 'free', 0, ?4, ?4)
             ON CONFLICT(player_id) DO UPDATE SET
               auth_provider = excluded.auth_provider,
               nickname = excluded.nickname,
               last_seen_at = excluded.last_seen_at",
            params![player_id, auth_provider, nickname, now_unix],
        );

        let row: Result<(String, i64), _> = conn.query_row(
            "SELECT tier, tier_expires_at FROM players WHERE player_id = ?1",
            params![player_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        );
        match row {
            Ok((tier, exp)) if tier == "supporter" && (exp == 0 || exp > now_unix) => {
                "supporter".to_string()
            }
            _ => "free".to_string(),
        }
    }

    pub fn total_registered_players(&self) -> usize {
        let Ok(conn) = self.conn.lock() else {
            return 0;
        };
        conn.query_row("SELECT COUNT(*) FROM players", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
            .max(0) as usize
    }
}
