//! Read-only reports, computed from openings and posted records.
//! Drill-down: trial_balance -> ledger -> voucher.
use crate::R;
use rusqlite::{params, Connection};

/// (voucher id, date, kind, total debit in paise)
pub fn day_book(db: &Connection, company: i64, from: &str, to: &str) -> R<Vec<(i64, String, String, i64)>> {
    let mut q = db.prepare("SELECT v.id,v.date,v.kind,SUM(MAX(p.amount,0)) FROM voucher v JOIN posting p ON p.voucher_id=v.id
        WHERE v.company_id=?1 AND v.date BETWEEN ?2 AND ?3 GROUP BY v.id ORDER BY v.date,v.id")?;
    let rows = q.query_map(params![company, from, to], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub struct TrialBalance {
    /// (ledger id, name, closing: +Dr -Cr)
    pub rows: Vec<(i64, String, i64)>,
    pub opening_stock: i64,
    /// Balancing figure when opening balances do not agree.
    pub opening_difference: i64,
}

pub fn trial_balance(db: &Connection, company: i64, as_of: &str) -> R<TrialBalance> {
    let mut q = db.prepare("SELECT l.id,l.name,l.opening+COALESCE((SELECT SUM(p.amount) FROM posting p JOIN voucher v ON v.id=p.voucher_id
        WHERE p.ledger_id=l.id AND v.date<=?2),0) FROM ledger l WHERE l.company_id=?1 ORDER BY l.name")?;
    let rows = q.query_map(params![company, as_of], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    let (opening_stock, ledgers): (i64, i64) = db.query_row(
        "SELECT (SELECT COALESCE(SUM(opening_value),0) FROM item WHERE company_id=?1),
                (SELECT COALESCE(SUM(opening),0) FROM ledger WHERE company_id=?1)",
        [company], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(TrialBalance { rows, opening_stock, opening_difference: -(opening_stock + ledgers) })
}

/// Balance brought forward, then (voucher id, date, amount, running balance).
pub fn ledger(db: &Connection, company: i64, ledger: i64, from: &str, to: &str) -> R<(i64, Vec<(i64, String, i64, i64)>)> {
    let brought: i64 = db.query_row("SELECT opening+COALESCE((SELECT SUM(p.amount) FROM posting p JOIN voucher v ON v.id=p.voucher_id
        WHERE p.ledger_id=l.id AND v.date<?3),0) FROM ledger l WHERE company_id=?1 AND id=?2",
        params![company, ledger, from], |r| r.get(0))?;
    let mut q = db.prepare("SELECT v.id,v.date,SUM(p.amount) FROM posting p JOIN voucher v ON v.id=p.voucher_id
        WHERE p.company_id=?1 AND p.ledger_id=?2 AND v.date BETWEEN ?3 AND ?4 GROUP BY v.id ORDER BY v.date,v.id")?;
    let mut run = brought;
    let rows = q.query_map(params![company, ledger, from, to], |r| {
        let amount: i64 = r.get(2)?;
        run += amount;
        Ok((r.get(0)?, r.get(1)?, amount, run))
    })?.collect::<Result<_, _>>()?;
    Ok((brought, rows))
}

/// Lines of one voucher: (ledger id, amount).
pub fn voucher(db: &Connection, company: i64, id: i64) -> R<Vec<(i64, i64)>> {
    let mut q = db.prepare("SELECT ledger_id,amount FROM posting WHERE company_id=?1 AND voucher_id=?2 ORDER BY id")?;
    let rows = q.query_map(params![company, id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}
