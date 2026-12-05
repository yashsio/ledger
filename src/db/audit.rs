use super::{Database, Result};

/// One entry in the append-only audit trail.
#[derive(Debug, Clone)]
pub struct AuditEntry {
    pub id: i64,
    pub entity: String,
    pub entity_id: Option<i64>,
    pub action: String,
    pub details: String,
    pub created_at: String,
}

impl Database {
    /// Record a change outside of an existing transaction.
    pub fn log_audit(
        &self,
        entity: &str,
        entity_id: Option<i64>,
        action: &str,
        details: &str,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO audit_log (entity, entity_id, action, details)
             VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![entity, entity_id, action, details],
        )?;
        Ok(())
    }

    /// Most recent audit entries, newest first.
    pub fn recent_audit(&self, limit: usize) -> Result<Vec<AuditEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, entity, entity_id, action, details, created_at
             FROM audit_log ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(AuditEntry {
                id: row.get(0)?,
                entity: row.get(1)?,
                entity_id: row.get(2)?,
                action: row.get(3)?,
                details: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?;
        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }
        Ok(entries)
    }
}

/// Record an audit entry inside an already-open transaction, so the change and
/// its history commit or roll back together.
pub(crate) fn log_tx(
    tx: &rusqlite::Transaction<'_>,
    entity: &str,
    entity_id: Option<i64>,
    action: &str,
    details: &str,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO audit_log (entity, entity_id, action, details)
         VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![entity, entity_id, action, details],
    )?;
    Ok(())
}
