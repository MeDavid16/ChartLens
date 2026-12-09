//! Local SQLite storage: analysis history and the paid-AI spend ledger.
use crate::ai::chain::SpendLedger;
use crate::report::Report;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;

pub struct Store(Mutex<Connection>);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct HistoryItem { pub id: String, pub created_at: String, pub ticker: Option<String>, pub classification: String, pub score: Option<u8> }

type R<T> = Result<T, String>;
fn e(x: impl std::fmt::Display) -> String { x.to_string() }

impl Store {
    pub fn open(path: &Path) -> R<Store> {
        if let Some(p) = path.parent() { std::fs::create_dir_all(p).map_err(e)?; }
        let c = Connection::open(path).map_err(e)?;
        c.execute_batch("
            PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS history (id TEXT PRIMARY KEY, created_at TEXT NOT NULL, ticker TEXT,
                classification TEXT NOT NULL, score INTEGER, report TEXT NOT NULL, image BLOB NOT NULL);
            CREATE TABLE IF NOT EXISTS spend (day TEXT NOT NULL, provider TEXT NOT NULL, usd REAL NOT NULL);
        ").map_err(e)?;
        Ok(Store(Mutex::new(c)))
    }

    pub fn save_report(&self, r: &Report, png: &[u8]) -> R<()> {
        let json = serde_json::to_string(r).map_err(e)?;
        self.0.lock().unwrap().execute(
            "INSERT OR REPLACE INTO history (id, created_at, ticker, classification, score, report, image) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![r.id, r.created_at, r.ticker.as_ref().map(|t| t.value.clone()), r.score.classification.label(), r.score.score, json, png],
        ).map_err(e)?;
        Ok(())
    }

    pub fn list(&self, limit: u32) -> R<Vec<HistoryItem>> {
        let c = self.0.lock().unwrap();
        let mut st = c.prepare("SELECT id, created_at, ticker, classification, score FROM history ORDER BY created_at DESC LIMIT ?1").map_err(e)?;
        let rows = st.query_map([limit], |r| Ok(HistoryItem { id: r.get(0)?, created_at: r.get(1)?, ticker: r.get(2)?, classification: r.get(3)?, score: r.get(4)? })).map_err(e)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(e)
    }

    pub fn load(&self, id: &str) -> R<Option<(Report, Vec<u8>)>> {
        let c = self.0.lock().unwrap();
        let row: Option<(String, Vec<u8>)> = c.query_row("SELECT report, image FROM history WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(e)?;
        match row { Some((j, img)) => Ok(Some((serde_json::from_str(&j).map_err(e)?, img))), None => Ok(None) }
    }

    pub fn delete(&self, id: &str) -> R<()> { self.0.lock().unwrap().execute("DELETE FROM history WHERE id = ?1", [id]).map_err(e)?; Ok(()) }

    pub fn delete_all(&self) -> R<()> {
        let c = self.0.lock().unwrap();
        c.execute("DELETE FROM history", []).map_err(e)?;
        c.execute_batch("VACUUM;").map_err(e)?;
        Ok(())
    }

    pub fn record_on(&self, day: &str, provider: &str, usd: f64) -> R<()> {
        self.0.lock().unwrap().execute("INSERT INTO spend (day, provider, usd) VALUES (?1,?2,?3)", params![day, provider, usd]).map_err(e)?;
        Ok(())
    }

    pub fn spent_on(&self, day: &str) -> R<f64> {
        self.0.lock().unwrap().query_row("SELECT COALESCE(SUM(usd), 0) FROM spend WHERE day = ?1", [day], |r| r.get(0)).map_err(e)
    }
}

fn today() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }

impl SpendLedger for Store {
    /// On a storage error, report the cap as already reached by returning +∞, so paid calls stop.
    fn spent_today(&self) -> f64 { self.spent_on(&today()).unwrap_or(f64::INFINITY) }
    fn record(&self, provider: &str, usd: f64) { let _ = self.record_on(&today(), provider, usd); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::chain::SpendLedger;

    fn report() -> Report {
        let q = crate::imaging::ImageQuality { sharpness: 0.9, contrast: 0.8, score: 0.86 };
        crate::report::assemble(crate::scoring::testdata::uptrend(), vec![], &q, crate::report::Mode::Quick, "Test")
    }

    #[test]
    fn history_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(&dir.path().join("c.db")).unwrap();
        let r = report();
        st.save_report(&r, b"png").unwrap();
        let list = st.list(10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, r.id);
        assert_eq!(list[0].score, r.score.score);
        let (back, png) = st.load(&r.id).unwrap().unwrap();
        assert_eq!(back, r);
        assert_eq!(png, b"png");
        st.delete(&r.id).unwrap();
        assert!(st.load(&r.id).unwrap().is_none());
    }

    #[test]
    fn delete_all_empties() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(&dir.path().join("c.db")).unwrap();
        st.save_report(&report(), b"a").unwrap();
        st.save_report(&report(), b"b").unwrap();
        st.delete_all().unwrap();
        assert!(st.list(10).unwrap().is_empty());
    }

    #[test]
    fn spend_resets_by_day() {
        let dir = tempfile::tempdir().unwrap();
        let st = Store::open(&dir.path().join("c.db")).unwrap();
        st.record_on("2026-12-08", "Claude", 0.40).unwrap();
        st.record_on("2026-12-09", "Claude", 0.10).unwrap();
        st.record_on("2026-12-09", "Claude", 0.05).unwrap();
        assert!((st.spent_on("2026-12-09").unwrap() - 0.15).abs() < 1e-9);
        assert_eq!(st.spent_on("2026-12-10").unwrap(), 0.0);
        st.record("Claude", 0.02);
        assert!(st.spent_today() >= 0.02);
    }
}
