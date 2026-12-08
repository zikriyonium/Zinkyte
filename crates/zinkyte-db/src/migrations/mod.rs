use crate::client::ZikriyonClient;
use zinkyte_common::Result;

pub async fn init_control_plane_schema(db: &ZikriyonClient) -> Result<()> {
    let tables = [
        "CREATE TABLE IF NOT EXISTS zinkyte_domains (
            domain TEXT PRIMARY KEY,
            status TEXT NOT NULL,
            crawl_delay_ms INTEGER NOT NULL,
            trust_score REAL NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS zinkyte_tenants (
            tenant_id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            api_key_hash TEXT NOT NULL,
            rate_limit_rpm INTEGER NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS zinkyte_audit_log (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tenant_id TEXT NOT NULL,
            action TEXT NOT NULL,
            created_at_unix INTEGER NOT NULL
        )",
    ];

    for sql in tables {
        db.query(sql, vec![]).await?;
    }
    Ok(())
}
