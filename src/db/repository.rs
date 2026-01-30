use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::sync::{Arc, Mutex};

use crate::config::Config;
use crate::domain::{
    AddSourceParams, CreateItemParams, DomainError, Item, ItemState, ListItemsParams, Source,
    SourceType, StateTransition, UpdateItemParams,
};

use super::migrations;

/// Database repository for managing knowledge base data
pub struct Repository {
    conn: Arc<Mutex<Connection>>,
    config: Config,
}

impl Repository {
    /// Create a new repository with the given configuration
    pub fn new(config: Config) -> Result<Self, DomainError> {
        // Ensure storage directory exists
        config.init_storage().map_err(|e| DomainError::Config {
            message: format!("Failed to initialize storage: {}", e),
        })?;

        let db_path = config.database_path();
        let conn = Connection::open(&db_path)?;

        // Enable foreign keys
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;

        // Run migrations
        migrations::run_migrations(&conn)?;

        Ok(Repository {
            conn: Arc::new(Mutex::new(conn)),
            config,
        })
    }

    /// Create an in-memory repository for testing
    #[cfg(test)]
    pub fn in_memory() -> Result<Self, DomainError> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        migrations::run_migrations(&conn)?;

        Ok(Repository {
            conn: Arc::new(Mutex::new(conn)),
            config: Config::default(),
        })
    }

    /// Get the configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    // ========== Item Operations ==========

    /// Create a new item
    pub fn create_item(&self, params: CreateItemParams) -> Result<Item, DomainError> {
        let conn = self.conn.lock().unwrap();

        // Get next ID number
        let max_num: i32 = conn
            .query_row(
                "SELECT COALESCE(MAX(CAST(SUBSTR(id, 4) AS INTEGER)), 0) FROM items",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let id = Item::generate_id(max_num + 1);
        let tags_json = serde_json::to_string(&params.tags).unwrap_or_else(|_| "[]".to_string());
        let now = Utc::now();

        conn.execute(
            "INSERT INTO items (id, topic, state, notes, tags, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                id,
                params.topic,
                ItemState::ResearchNeeded.as_str(),
                params.notes,
                tags_json,
                now.to_rfc3339(),
                now.to_rfc3339(),
            ],
        )?;

        Ok(Item {
            id,
            topic: params.topic,
            state: ItemState::ResearchNeeded,
            confidence_score: None,
            notes: params.notes,
            tags: params.tags,
            assigned_to: None,
            created_at: now,
            updated_at: now,
        })
    }

    /// Get an item by ID
    pub fn get_item(&self, id: &str) -> Result<Item, DomainError> {
        let conn = self.conn.lock().unwrap();

        conn.query_row(
            "SELECT id, topic, state, confidence_score, notes, tags, assigned_to, created_at, updated_at
             FROM items WHERE id = ?",
            [id],
            |row| {
                Ok(Item {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    state: ItemState::from_str(&row.get::<_, String>(2)?).unwrap_or(ItemState::ResearchNeeded),
                    confidence_score: row.get(3)?,
                    notes: row.get(4)?,
                    tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    assigned_to: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            },
        )
        .optional()?
        .ok_or_else(|| DomainError::ItemNotFound { id: id.to_string() })
    }

    /// List items with optional filters
    pub fn list_items(&self, params: ListItemsParams) -> Result<Vec<Item>, DomainError> {
        let conn = self.conn.lock().unwrap();

        let mut sql = String::from(
            "SELECT id, topic, state, confidence_score, notes, tags, assigned_to, created_at, updated_at
             FROM items WHERE 1=1",
        );
        let mut bind_values: Vec<String> = vec![];

        if let Some(state) = &params.state {
            sql.push_str(" AND state = ?");
            bind_values.push(state.as_str().to_string());
        }

        if let Some(tag) = &params.tag {
            sql.push_str(" AND tags LIKE ?");
            bind_values.push(format!("%\"{}\"%" , tag));
        }

        sql.push_str(" ORDER BY created_at DESC");

        if let Some(limit) = params.limit {
            sql.push_str(&format!(" LIMIT {}", limit));
        }

        if let Some(offset) = params.offset {
            sql.push_str(&format!(" OFFSET {}", offset));
        }

        let mut stmt = conn.prepare(&sql)?;

        let items = stmt
            .query_map(
                rusqlite::params_from_iter(bind_values.iter()),
                |row| {
                    Ok(Item {
                        id: row.get(0)?,
                        topic: row.get(1)?,
                        state: ItemState::from_str(&row.get::<_, String>(2)?)
                            .unwrap_or(ItemState::ResearchNeeded),
                        confidence_score: row.get(3)?,
                        notes: row.get(4)?,
                        tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                        assigned_to: row.get(6)?,
                        created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                            .map(|dt| dt.with_timezone(&Utc))
                            .unwrap_or_else(|_| Utc::now()),
                        updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                            .map(|dt| dt.with_timezone(&Utc))
                            .unwrap_or_else(|_| Utc::now()),
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }

    /// Update an item's metadata (not state)
    pub fn update_item(&self, id: &str, params: UpdateItemParams) -> Result<Item, DomainError> {
        // First verify item exists
        let existing = self.get_item(id)?;

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();

        let topic = params.topic.unwrap_or(existing.topic);
        let tags = params.tags.unwrap_or(existing.tags);
        let notes = params.notes.or(existing.notes);
        let tags_json = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".to_string());

        conn.execute(
            "UPDATE items SET topic = ?, tags = ?, notes = ?, updated_at = ? WHERE id = ?",
            params![topic, tags_json, notes, now.to_rfc3339(), id],
        )?;

        drop(conn);
        self.get_item(id)
    }

    /// Transition an item to a new state
    pub fn transition_item(
        &self,
        id: &str,
        to_state: ItemState,
        agent_id: Option<&str>,
        notes: Option<&str>,
    ) -> Result<Item, DomainError> {
        let item = self.get_item(id)?;

        // Validate transition
        if !item.state.can_transition_to(to_state) {
            return Err(DomainError::InvalidStateTransition {
                from: item.state,
                to: to_state,
                allowed: item.state.valid_transitions().to_vec(),
            });
        }

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();

        // Update item state
        conn.execute(
            "UPDATE items SET state = ?, updated_at = ? WHERE id = ?",
            params![to_state.as_str(), now.to_rfc3339(), id],
        )?;

        // Record transition
        conn.execute(
            "INSERT INTO transitions (item_id, from_state, to_state, timestamp, agent_id, notes)
             VALUES (?, ?, ?, ?, ?, ?)",
            params![
                id,
                item.state.as_str(),
                to_state.as_str(),
                now.to_rfc3339(),
                agent_id,
                notes,
            ],
        )?;

        drop(conn);
        self.get_item(id)
    }

    /// Assign an item to an agent
    pub fn assign_item(&self, id: &str, agent_id: &str) -> Result<Item, DomainError> {
        let item = self.get_item(id)?;

        // Check if already assigned to someone else
        if let Some(ref current) = item.assigned_to {
            if current != agent_id {
                return Err(DomainError::ItemAlreadyAssigned {
                    id: id.to_string(),
                    assigned_to: current.clone(),
                });
            }
        }

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();

        conn.execute(
            "UPDATE items SET assigned_to = ?, updated_at = ? WHERE id = ?",
            params![agent_id, now.to_rfc3339(), id],
        )?;

        drop(conn);
        self.get_item(id)
    }

    /// Unassign an item
    pub fn unassign_item(&self, id: &str) -> Result<Item, DomainError> {
        let _item = self.get_item(id)?;

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();

        conn.execute(
            "UPDATE items SET assigned_to = NULL, updated_at = ? WHERE id = ?",
            params![now.to_rfc3339(), id],
        )?;

        drop(conn);
        self.get_item(id)
    }

    /// Set confidence score on an item
    pub fn set_confidence_score(&self, id: &str, score: i32) -> Result<Item, DomainError> {
        let _item = self.get_item(id)?;

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();

        conn.execute(
            "UPDATE items SET confidence_score = ?, updated_at = ? WHERE id = ?",
            params![score, now.to_rfc3339(), id],
        )?;

        drop(conn);
        self.get_item(id)
    }

    // ========== Source Operations ==========

    /// Add a source to an item
    pub fn add_source(&self, item_id: &str, params: AddSourceParams) -> Result<Source, DomainError> {
        // Verify item exists
        let _item = self.get_item(item_id)?;

        let conn = self.conn.lock().unwrap();
        let now = Utc::now();
        let today = Utc::now().date_naive();
        let published_date = params.parsed_published_date();

        conn.execute(
            "INSERT INTO sources (item_id, url, title, source_type, author_org, published_date, accessed_date, notes, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            rusqlite::params![
                item_id,
                &params.url,
                &params.title,
                params.source_type.as_str(),
                &params.author_org,
                published_date.map(|d| d.to_string()),
                today.to_string(),
                &params.notes,
                now.to_rfc3339(),
            ],
        )?;

        let id = conn.last_insert_rowid();

        Ok(Source {
            id,
            item_id: item_id.to_string(),
            url: params.url,
            title: params.title,
            source_type: params.source_type,
            author_org: params.author_org,
            published_date,
            accessed_date: Some(today),
            authority_score: None,
            notes: params.notes,
            created_at: now,
        })
    }

    /// Get sources for an item
    pub fn get_sources(&self, item_id: &str) -> Result<Vec<Source>, DomainError> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, item_id, url, title, source_type, author_org, published_date, accessed_date, authority_score, notes, created_at
             FROM sources WHERE item_id = ? ORDER BY created_at",
        )?;

        let sources = stmt
            .query_map([item_id], |row| {
                Ok(Source {
                    id: row.get(0)?,
                    item_id: row.get(1)?,
                    url: row.get(2)?,
                    title: row.get(3)?,
                    source_type: SourceType::from_str(&row.get::<_, String>(4)?)
                        .unwrap_or(SourceType::Other),
                    author_org: row.get(5)?,
                    published_date: row
                        .get::<_, Option<String>>(6)?
                        .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()),
                    accessed_date: row
                        .get::<_, Option<String>>(7)?
                        .and_then(|s| NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()),
                    authority_score: row.get(8)?,
                    notes: row.get(9)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(10)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(sources)
    }

    /// Set authority score on a source
    pub fn set_source_authority(&self, source_id: i64, score: i32) -> Result<(), DomainError> {
        let conn = self.conn.lock().unwrap();

        let updated = conn.execute(
            "UPDATE sources SET authority_score = ? WHERE id = ?",
            params![score, source_id],
        )?;

        if updated == 0 {
            return Err(DomainError::SourceNotFound { id: source_id });
        }

        Ok(())
    }

    // ========== Transition History ==========

    /// Get transition history for an item
    pub fn get_transitions(&self, item_id: &str) -> Result<Vec<StateTransition>, DomainError> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT from_state, to_state, timestamp, agent_id, notes
             FROM transitions WHERE item_id = ? ORDER BY timestamp",
        )?;

        let transitions = stmt
            .query_map([item_id], |row| {
                Ok(StateTransition {
                    from_state: ItemState::from_str(&row.get::<_, String>(0)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    to_state: ItemState::from_str(&row.get::<_, String>(1)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    timestamp: DateTime::parse_from_rfc3339(&row.get::<_, String>(2)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    agent_id: row.get(3)?,
                    notes: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(transitions)
    }

    // ========== Pipeline Operations ==========

    /// Get counts by state
    pub fn get_state_counts(&self) -> Result<Vec<(ItemState, i32)>, DomainError> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT state, COUNT(*) FROM items GROUP BY state ORDER BY state",
        )?;

        let counts = stmt
            .query_map([], |row| {
                let state_str: String = row.get(0)?;
                let count: i32 = row.get(1)?;
                Ok((
                    ItemState::from_str(&state_str).unwrap_or(ItemState::ResearchNeeded),
                    count,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(counts)
    }

    /// Get items that have been in their current state longer than the stale threshold
    pub fn get_stale_items(&self) -> Result<Vec<Item>, DomainError> {
        let threshold_days = self.config.stale_threshold_days;
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, topic, state, confidence_score, notes, tags, assigned_to, created_at, updated_at
             FROM items
             WHERE state NOT IN ('published', 'rejected')
             AND julianday('now') - julianday(updated_at) > ?
             ORDER BY updated_at",
        )?;

        let items = stmt
            .query_map([threshold_days], |row| {
                Ok(Item {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    state: ItemState::from_str(&row.get::<_, String>(2)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    confidence_score: row.get(3)?,
                    notes: row.get(4)?,
                    tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    assigned_to: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }

    /// Get next available item for a stage (unassigned, in the right state)
    pub fn get_next_work(&self, stage: &str) -> Result<Option<Item>, DomainError> {
        let target_state = match stage {
            "research" => ItemState::ResearchNeeded,
            "vetting" => ItemState::ResearchComplete,
            "refinement" => ItemState::VettingComplete,
            _ => {
                return Err(DomainError::InvalidInput {
                    field: "stage".to_string(),
                    message: format!(
                        "Invalid stage '{}'. Must be 'research', 'vetting', or 'refinement'",
                        stage
                    ),
                })
            }
        };

        let conn = self.conn.lock().unwrap();

        conn.query_row(
            "SELECT id, topic, state, confidence_score, notes, tags, assigned_to, created_at, updated_at
             FROM items
             WHERE state = ? AND assigned_to IS NULL
             ORDER BY created_at
             LIMIT 1",
            [target_state.as_str()],
            |row| {
                Ok(Item {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    state: ItemState::from_str(&row.get::<_, String>(2)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    confidence_score: row.get(3)?,
                    notes: row.get(4)?,
                    tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    assigned_to: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            },
        )
        .optional()
        .map_err(Into::into)
    }

    // ========== Search ==========

    /// Full-text search on items
    pub fn search_items(&self, query: &str) -> Result<Vec<Item>, DomainError> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT i.id, i.topic, i.state, i.confidence_score, i.notes, i.tags, i.assigned_to, i.created_at, i.updated_at
             FROM items i
             JOIN items_fts fts ON i.rowid = fts.rowid
             WHERE items_fts MATCH ?
             ORDER BY rank",
        )?;

        let items = stmt
            .query_map([query], |row| {
                Ok(Item {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    state: ItemState::from_str(&row.get::<_, String>(2)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    confidence_score: row.get(3)?,
                    notes: row.get(4)?,
                    tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    assigned_to: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }

    /// Find items with shared tags
    pub fn get_related_items(&self, item_id: &str, limit: i32) -> Result<Vec<Item>, DomainError> {
        let item = self.get_item(item_id)?;

        if item.tags.is_empty() {
            return Ok(vec![]);
        }

        let conn = self.conn.lock().unwrap();

        // Find items that share any tag with the given item
        let tag_patterns: Vec<String> = item.tags.iter().map(|t| format!("%\"{}\"%" , t)).collect();

        let placeholders: Vec<&str> = tag_patterns.iter().map(|_| "tags LIKE ?").collect();
        let sql = format!(
            "SELECT id, topic, state, confidence_score, notes, tags, assigned_to, created_at, updated_at
             FROM items
             WHERE id != ? AND ({})
             ORDER BY created_at DESC
             LIMIT ?",
            placeholders.join(" OR ")
        );

        let mut stmt = conn.prepare(&sql)?;

        let mut params: Vec<String> = vec![item_id.to_string()];
        params.extend(tag_patterns);
        params.push(limit.to_string());

        let items = stmt
            .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                Ok(Item {
                    id: row.get(0)?,
                    topic: row.get(1)?,
                    state: ItemState::from_str(&row.get::<_, String>(2)?)
                        .unwrap_or(ItemState::ResearchNeeded),
                    confidence_score: row.get(3)?,
                    notes: row.get(4)?,
                    tags: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                    assigned_to: row.get(6)?,
                    created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(7)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                    updated_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(8)?)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now()),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_get_item() {
        let repo = Repository::in_memory().unwrap();

        let item = repo
            .create_item(CreateItemParams {
                topic: "Test Topic".to_string(),
                tags: vec!["test".to_string()],
                notes: Some("Test notes".to_string()),
            })
            .unwrap();

        assert_eq!(item.id, "KB-001");
        assert_eq!(item.topic, "Test Topic");
        assert_eq!(item.state, ItemState::ResearchNeeded);

        let fetched = repo.get_item(&item.id).unwrap();
        assert_eq!(fetched.topic, item.topic);
    }

    #[test]
    fn test_list_items() {
        let repo = Repository::in_memory().unwrap();

        repo.create_item(CreateItemParams {
            topic: "Topic 1".to_string(),
            tags: vec!["a".to_string()],
            notes: None,
        })
        .unwrap();

        repo.create_item(CreateItemParams {
            topic: "Topic 2".to_string(),
            tags: vec!["b".to_string()],
            notes: None,
        })
        .unwrap();

        let all = repo.list_items(ListItemsParams::default()).unwrap();
        assert_eq!(all.len(), 2);

        let filtered = repo
            .list_items(ListItemsParams {
                tag: Some("a".to_string()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].topic, "Topic 1");
    }

    #[test]
    fn test_transition_item() {
        let repo = Repository::in_memory().unwrap();

        let item = repo
            .create_item(CreateItemParams {
                topic: "Test".to_string(),
                tags: vec![],
                notes: None,
            })
            .unwrap();

        // Valid transition
        let updated = repo
            .transition_item(&item.id, ItemState::ResearchInProgress, Some("agent-1"), None)
            .unwrap();
        assert_eq!(updated.state, ItemState::ResearchInProgress);

        // Invalid transition
        let result = repo.transition_item(&item.id, ItemState::Published, None, None);
        assert!(result.is_err());
    }

    #[test]
    fn test_sources() {
        let repo = Repository::in_memory().unwrap();

        let item = repo
            .create_item(CreateItemParams {
                topic: "Test".to_string(),
                tags: vec![],
                notes: None,
            })
            .unwrap();

        let source = repo
            .add_source(
                &item.id,
                AddSourceParams {
                    url: "https://example.com".to_string(),
                    title: "Example".to_string(),
                    source_type: SourceType::Blog,
                    author_org: Some("Example Corp".to_string()),
                    published_date: Some("2024-01-01".to_string()),
                    notes: None,
                },
            )
            .unwrap();

        assert_eq!(source.url, "https://example.com");

        let sources = repo.get_sources(&item.id).unwrap();
        assert_eq!(sources.len(), 1);
    }
}
