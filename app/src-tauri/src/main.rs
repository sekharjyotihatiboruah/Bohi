#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use bahi_core::{post, reports, Voucher};
use rusqlite::{params, Connection};
use std::sync::Mutex;
use tauri::{Manager, State};

type Db<'a> = State<'a, Mutex<Connection>>;
type R<T> = Result<T, String>;
fn s(e: impl std::fmt::Display) -> String { e.to_string() }

/// Exact rupee text to paise.
fn paise(t: &str) -> R<i64> {
    let (r, p) = t.trim().split_once('.').unwrap_or((t.trim(), ""));
    if r.len() + p.len() == 0 || r.len() > 12 || p.len() > 2 || !(r.to_owned() + p).bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("'{t}' is not a valid amount"));
    }
    format!("{r}{p:0<2}").parse().map_err(s)
}

#[tauri::command]
fn company(db: Db) -> R<Option<(i64, String)>> {
    use rusqlite::OptionalExtension;
    db.lock().map_err(s)?.query_row("SELECT id,name FROM company ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(s)
}
#[tauri::command]
fn add_company(db: Db, name: String) -> R<()> {
    if name.trim().is_empty() { return Err("Enter a company name".into()); }
    db.lock().map_err(s)?.execute("INSERT INTO company(name,fy_start) VALUES(?1,'2026-04-01')", [name.trim()]).map_err(s)?;
    Ok(())
}
#[tauri::command]
fn add_ledger(db: Db, company: i64, name: String) -> R<()> {
    if name.trim().is_empty() { return Err("Enter a ledger name".into()); }
    db.lock().map_err(s)?.execute("INSERT INTO ledger(company_id,name,grp) VALUES(?1,?2,'Suspense Account')", params![company, name.trim()]).map_err(s)?;
    Ok(())
}
#[tauri::command]
fn ledgers(db: Db, company: i64) -> R<Vec<String>> {
    let db = db.lock().map_err(s)?;
    let mut q = db.prepare("SELECT name FROM ledger WHERE company_id=?1 ORDER BY name").map_err(s)?;
    let rows = q.query_map([company], |r| r.get(0)).map_err(s)?;
    rows.collect::<Result<_, _>>().map_err(s)
}
#[tauri::command]
fn save(db: Db, company: i64, kind: String, date: String, request_id: String, lines: Vec<(String, String, String)>) -> R<i64> {
    let mut db = db.lock().map_err(s)?;
    let mut out = Vec::new();
    for (name, dr, cr) in &lines {
        let id: i64 = db.query_row("SELECT id FROM ledger WHERE company_id=?1 AND name=?2", params![company, name], |r| r.get(0))
            .map_err(|_| format!("Ledger '{name}' does not exist"))?;
        let amount = match (dr.is_empty(), cr.is_empty()) {
            (false, true) => paise(dr)?,
            (true, false) => -paise(cr)?,
            _ => return Err(format!("Enter either debit or credit for {name}")),
        };
        out.push((id, amount, None));
    }
    post(&mut db, &Voucher { company, kind: &kind, date: &date, request_id: &request_id, lines: out, stock: vec![] }).map_err(s)
}
#[tauri::command]
fn day_book(db: Db, company: i64) -> R<Vec<(i64, String, String, i64)>> {
    reports::day_book(&*db.lock().map_err(s)?, company, "0000-01-01", "9999-12-31").map_err(s)
}
#[tauri::command]
fn voucher(db: Db, company: i64, id: i64) -> R<Vec<(String, i64)>> {
    let db = db.lock().map_err(s)?;
    reports::voucher(&db, company, id).map_err(s)?.into_iter().map(|(l, a)| {
        Ok((db.query_row("SELECT name FROM ledger WHERE id=?1", [l], |r| r.get(0)).map_err(s)?, a))
    }).collect()
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let path = dir.join("bahi.db");
            let db = bahi_core::open(path.to_str().ok_or("bad data path")?).map_err(|e| e.to_string())?;
            app.manage(Mutex::new(db));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![company, add_company, add_ledger, ledgers, save, day_book, voucher])
        .run(tauri::generate_context!())
        .expect("failed to start");
}
