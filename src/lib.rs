use rusqlite::{params, Connection, OptionalExtension};

pub mod reports;

type R<T> = Result<T, Box<dyn std::error::Error>>;

pub fn open(path: &str) -> R<Connection> {
    let db = Connection::open(path)?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
    let v: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let all = [include_str!("../migrations/001_core.sql"), include_str!("../migrations/002_openings.sql")];
    if v as usize > all.len() { return Err("database is from a newer version".into()); }
    for (i, sql) in all.iter().enumerate().skip(v as usize) {
        db.execute_batch(&format!("BEGIN;{sql}PRAGMA user_version={};COMMIT;", i + 1))?;
    }
    Ok(db)
}

/// Stock line: purchases give the value; sales are costed at weighted average;
/// a return names the original sale voucher and re-enters at that sale's cost.
#[derive(Debug, Clone)]
pub enum Stock {
    Purchase { item: i64, qty: i64, value: i64 },
    Sale { item: i64, qty: i64 },
    SalesReturn { item: i64, qty: i64, sale: i64 },
}

#[derive(Debug, Clone)]
pub struct Voucher<'a> {
    pub company: i64,
    pub kind: &'a str,
    pub date: &'a str,
    pub request_id: &'a str,
    /// (ledger, paise: +Dr -Cr, bill reference)
    pub lines: Vec<(i64, i64, Option<&'a str>)>,
    pub stock: Vec<Stock>,
}

fn share(value: i64, part: i64, whole: i64) -> i64 {
    ((value as i128 * part as i128 + whole as i128 / 2) / whole as i128) as i64
}

pub fn post(db: &mut Connection, v: &Voucher) -> R<i64> {
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let print = format!("{v:?}");
    let old: Option<(i64, String)> = tx.query_row(
        "SELECT id,fingerprint FROM voucher WHERE company_id=?1 AND request_id=?2",
        params![v.company, v.request_id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
    if let Some((id, f)) = old {
        return if f == print { Ok(id) } else { Err("request id reused with different data".into()) };
    }
    let total = v.lines.iter().try_fold(0i64, |a, l| a.checked_add(l.1)).ok_or("overflow")?;
    if v.lines.len() < 2 || total != 0 { return Err("voucher does not balance".into()); }
    tx.execute("INSERT INTO voucher(company_id,kind,date,request_id,fingerprint) VALUES(?1,?2,?3,?4,?5)",
        params![v.company, v.kind, v.date, v.request_id, print])?;
    let id = tx.last_insert_rowid();
    for (ledger, amount, bill) in &v.lines {
        tx.execute("INSERT INTO posting(company_id,voucher_id,ledger_id,amount,bill) VALUES(?1,?2,?3,?4,?5)",
            params![v.company, id, ledger, amount, bill])?;
    }
    for s in &v.stock {
        let (Stock::Purchase { item, qty, .. } | Stock::Sale { item, qty } | Stock::SalesReturn { item, qty, .. }) = *s;
        if qty <= 0 { return Err("quantity must be positive".into()); }
        // Backdating would change later costs; refused until revaluation exists.
        let later: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM stock_move m JOIN voucher x ON x.id=m.voucher_id WHERE m.item_id=?1 AND x.date>?2)",
            params![item, v.date], |r| r.get(0))?;
        if later { return Err("backdated stock entry not supported yet".into()); }
        let (have, worth) = stock(&tx, v.company, item)?;
        let (q, value) = match *s {
            Stock::Purchase { value, .. } => (qty, value),
            Stock::Sale { .. } => {
                if qty > have { return Err("insufficient stock".into()); }
                (-qty, -share(worth, qty, have))
            }
            Stock::SalesReturn { sale, .. } => {
                let (sold, cost): (i64, i64) = tx.query_row(
                    "SELECT -qty,-value FROM stock_move WHERE company_id=?1 AND voucher_id=?2 AND item_id=?3 AND qty<0",
                    params![v.company, sale, item], |r| Ok((r.get(0)?, r.get(1)?)))?;
                // returns of this sale are tracked in the audit trail
                let done: i64 = tx.query_row("SELECT COALESCE(SUM(CAST(substr(action,instr(action,':')+1) AS INTEGER)),0) FROM audit WHERE company_id=?1 AND action LIKE ?2",
                    params![v.company, format!("return {sale}/{item}:%")], |r| r.get(0))?;
                if done + qty > sold { return Err("return exceeds quantity sold".into()); }
                tx.execute("INSERT INTO audit(company_id,voucher_id,action) VALUES(?1,?2,?3)",
                    params![v.company, id, format!("return {sale}/{item}:{qty}")])?;
                (qty, share(cost, done + qty, sold) - share(cost, done, sold))
            }
        };
        tx.execute("INSERT INTO stock_move(company_id,voucher_id,item_id,qty,value) VALUES(?1,?2,?3,?4,?5)",
            params![v.company, id, item, q, value])?;
    }
    tx.execute("INSERT INTO audit(company_id,voucher_id,action) VALUES(?1,?2,'posted')", params![v.company, id])?;
    tx.commit()?;
    Ok(id)
}

pub fn stock(db: &Connection, company: i64, item: i64) -> R<(i64, i64)> {
    Ok(db.query_row("SELECT i.opening_qty+COALESCE(SUM(m.qty),0), i.opening_value+COALESCE(SUM(m.value),0)
        FROM item i LEFT JOIN stock_move m ON m.item_id=i.id WHERE i.company_id=?1 AND i.id=?2 GROUP BY i.id",
        params![company, item], |r| Ok((r.get(0)?, r.get(1)?)))?)
}

pub fn balance(db: &Connection, company: i64, ledger: i64) -> R<i64> {
    Ok(db.query_row("SELECT opening+(SELECT COALESCE(SUM(amount),0) FROM posting WHERE ledger_id=ledger.id) FROM ledger WHERE company_id=?1 AND id=?2",
        params![company, ledger], |r| r.get(0))?)
}

/// Writes a consistent copy. The target must not already exist.
pub fn backup(db: &Connection, to: &str) -> R<()> {
    db.execute("VACUUM INTO ?1", [to])?;
    Ok(())
}
