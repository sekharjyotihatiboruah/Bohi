use bahi_core::{reports::*, *};

#[test]
fn upgrade_openings_and_drill_down() {
    let path = std::env::temp_dir().join(format!("bahi-up-{}.db", std::process::id()));
    {
        // a version 1 database with data in it
        let old = rusqlite::Connection::open(&path).unwrap();
        old.execute_batch(include_str!("../migrations/001_core.sql")).unwrap();
        old.execute_batch("PRAGMA user_version=1;
          INSERT INTO company(id,name,fy_start) VALUES(1,'T','2026-04-01');
          INSERT INTO ledger VALUES(1,1,'Cash','Cash-in-Hand'),(2,1,'Capital','Capital Account');
          INSERT INTO item VALUES(1,1,'Widget');").unwrap();
    }
    let mut db = open(path.to_str().unwrap()).unwrap();
    db.execute_batch("UPDATE ledger SET opening=100000 WHERE id=1; UPDATE ledger SET opening=-150000 WHERE id=2;
      UPDATE item SET opening_qty=5000, opening_value=30000 WHERE id=1;").unwrap();
    assert_eq!(stock(&db, 1, 1).unwrap(), (5000, 30000));

    let mut add = |date, rid, amount: i64| post(&mut db, &Voucher { company: 1, kind: "receipt", date, request_id: rid,
        lines: vec![(1, amount, None), (2, -amount, None)], stock: vec![] }).unwrap();
    let a = add("2026-04-05", "a", 5000);
    let b = add("2026-05-05", "b", 7000);

    assert_eq!(day_book(&db, 1, "2026-05-01", "2026-05-31").unwrap(), [(b, "2026-05-05".to_string(), "receipt".to_string(), 7000)]);
    let t = trial_balance(&db, 1, "2026-04-30").unwrap();
    assert_eq!((t.opening_stock, t.opening_difference), (30000, 20000));
    assert_eq!(t.rows.iter().map(|r| r.2).sum::<i64>() + t.opening_stock + t.opening_difference, 0);
    let (brought, rows) = ledger(&db, 1, 1, "2026-05-01", "2026-05-31").unwrap();
    assert_eq!(brought, 105000);
    assert_eq!(rows, [(b, "2026-05-05".to_string(), 7000, 112000)]);
    assert_eq!(voucher(&db, 1, a).unwrap(), [(1, 5000), (2, -5000)]);
    assert!(voucher(&db, 2, a).unwrap().is_empty());
    std::fs::remove_file(path).unwrap();
}
