use rusqlite::Connection;

/// Database schema version
const SCHEMA_VERSION: i32 = 1;

/// Run all pending migrations
pub fn run_migrations(conn: &Connection) -> rusqlite::Result<()> {
    // Create migrations table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    let current_version: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    if current_version < 1 {
        migrate_v1(conn)?;
    }

    Ok(())
}

/// Migration v1: Initial schema
fn migrate_v1(conn: &Connection) -> rusqlite::Result<()> {
    // Items table - core registry
    conn.execute(
        "CREATE TABLE IF NOT EXISTS items (
            id TEXT PRIMARY KEY,
            topic TEXT NOT NULL,
            state TEXT NOT NULL DEFAULT 'research-needed',
            confidence_score INTEGER,
            notes TEXT,
            tags TEXT NOT NULL DEFAULT '[]',
            assigned_to TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Index on state for filtering
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_items_state ON items(state)",
        [],
    )?;

    // Sources table - URL sources linked to items
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sources (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
            url TEXT NOT NULL,
            title TEXT NOT NULL,
            source_type TEXT NOT NULL DEFAULT 'other',
            author_org TEXT,
            published_date TEXT,
            accessed_date TEXT,
            authority_score INTEGER,
            notes TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Index on item_id for lookups
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_sources_item_id ON sources(item_id)",
        [],
    )?;

    // Transitions table - audit log of all state changes
    conn.execute(
        "CREATE TABLE IF NOT EXISTS transitions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id TEXT NOT NULL REFERENCES items(id) ON DELETE CASCADE,
            from_state TEXT NOT NULL,
            to_state TEXT NOT NULL,
            timestamp TEXT NOT NULL DEFAULT (datetime('now')),
            agent_id TEXT,
            notes TEXT
        )",
        [],
    )?;

    // Index on item_id for history lookups
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_transitions_item_id ON transitions(item_id)",
        [],
    )?;

    // Full-text search on items
    conn.execute(
        "CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
            id,
            topic,
            notes,
            tags,
            content='items',
            content_rowid='rowid'
        )",
        [],
    )?;

    // Triggers to keep FTS in sync
    conn.execute(
        "CREATE TRIGGER IF NOT EXISTS items_ai AFTER INSERT ON items BEGIN
            INSERT INTO items_fts(rowid, id, topic, notes, tags)
            VALUES (new.rowid, new.id, new.topic, new.notes, new.tags);
        END",
        [],
    )?;

    conn.execute(
        "CREATE TRIGGER IF NOT EXISTS items_ad AFTER DELETE ON items BEGIN
            INSERT INTO items_fts(items_fts, rowid, id, topic, notes, tags)
            VALUES ('delete', old.rowid, old.id, old.topic, old.notes, old.tags);
        END",
        [],
    )?;

    conn.execute(
        "CREATE TRIGGER IF NOT EXISTS items_au AFTER UPDATE ON items BEGIN
            INSERT INTO items_fts(items_fts, rowid, id, topic, notes, tags)
            VALUES ('delete', old.rowid, old.id, old.topic, old.notes, old.tags);
            INSERT INTO items_fts(rowid, id, topic, notes, tags)
            VALUES (new.rowid, new.id, new.topic, new.notes, new.tags);
        END",
        [],
    )?;

    // Record migration
    conn.execute(
        "INSERT INTO schema_migrations (version) VALUES (?)",
        [SCHEMA_VERSION],
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migrations() {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();

        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert!(tables.contains(&"items".to_string()));
        assert!(tables.contains(&"sources".to_string()));
        assert!(tables.contains(&"transitions".to_string()));
        assert!(tables.contains(&"schema_migrations".to_string()));
    }

    #[test]
    fn test_migrations_idempotent() {
        let conn = Connection::open_in_memory().unwrap();

        // Run migrations twice
        run_migrations(&conn).unwrap();
        run_migrations(&conn).unwrap();

        // Should still work
        let version: i32 = conn
            .query_row(
                "SELECT MAX(version) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }
}
