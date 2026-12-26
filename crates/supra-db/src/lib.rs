use rusqlite::{Connection, Result};
use std::path::Path;
use uuid::Uuid;

pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?; }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS employees(
          id TEXT PRIMARY KEY, employee_code TEXT NOT NULL UNIQUE,
          full_name_ar TEXT NOT NULL, full_name_en TEXT NOT NULL DEFAULT '',
          department TEXT NOT NULL DEFAULT '', hire_date TEXT NOT NULL,
          status TEXT NOT NULL DEFAULT 'active', basic_salary_iqd INTEGER NOT NULL DEFAULT 0,
          created_at TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS audit_logs(
          id TEXT PRIMARY KEY, action TEXT NOT NULL, entity_type TEXT NOT NULL,
          entity_id TEXT, details TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL);
        CREATE INDEX IF NOT EXISTS idx_employees_status ON employees(status);")?;
    conn.execute("INSERT OR IGNORE INTO schema_migrations(version, applied_at) VALUES (1, ?1)", [chrono::Utc::now().to_rfc3339()])?;
    Ok(())
}

pub fn active_employee_count(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM employees WHERE status = 'active'", [], |r| r.get(0))
}

pub fn add_employee(conn: &Connection, code: &str, name_ar: &str, name_en: &str, department: &str, salary: i64) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    tx.execute("INSERT INTO employees(id, employee_code, full_name_ar, full_name_en, department, hire_date, basic_salary_iqd, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        (&id, code, name_ar, name_en, department, chrono::Utc::now().date_naive().to_string(), salary, &now))?;
    tx.execute("INSERT INTO audit_logs(id, action, entity_type, entity_id, details, created_at) VALUES (?1, 'create', 'employee', ?2, ?3, ?4)",
        (Uuid::new_v4().to_string(), &id, format!("employee_code={code}"), &now))?;
    tx.commit()
}
