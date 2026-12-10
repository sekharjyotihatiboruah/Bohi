use bahi_core::*;

#[test]
fn purchase_split_sale_return_backup() {
    let dir = std::env::temp_dir().join(format!("bahi-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (path, copy) = (dir.join("a.db"), dir.join("b.db"));
    let mut db = open(path.to_str().unwrap()).unwrap();
    db.execute_batch("INSERT INTO company(id,name,fy_start) VALUES(1,'Test Co','2026-04-01'),(2,'Other','2026-04-01');
      INSERT INTO ledger(id,company_id,name,grp) VALUES(1,1,'Purchases','Purchase Accounts'),(2,1,'Supplier','Sundry Creditors'),(3,1,'Sales','Sales Accounts'),
      (4,1,'UPI Bank','Bank Accounts'),(5,1,'Customer','Sundry Debtors'),(6,2,'Foreign','Sundry Debtors');
      INSERT INTO item(id,company_id,name) VALUES(1,1,'Widget');").unwrap();
    let v = |kind, rid, lines, stock| Voucher { company: 1, kind, date: "2026-12-10", request_id: rid, lines, stock };

    let buy = v("purchase", "p1", vec![(1, 60000, None), (2, -60000, Some("P-1"))], vec![Stock::Purchase { item: 1, qty: 10000, value: 60000 }]);
    post(&mut db, &buy).unwrap();
    let sale = v("sales", "s1", vec![(4, 60000, None), (5, 40000, Some("S-1")), (3, -100000, None)], vec![Stock::Sale { item: 1, qty: 5000 }]);
    let sid = post(&mut db, &sale).unwrap();
    assert_eq!(post(&mut db, &sale).unwrap(), sid); // repeat save
    let ret = v("credit_note", "r1", vec![(3, 20000, None), (5, -20000, Some("S-1"))], vec![Stock::SalesReturn { item: 1, qty: 1000, sale: sid }]);
    post(&mut db, &ret).unwrap();

    assert!(post(&mut db, &v("journal", "bad", vec![(4, 100, None), (3, -99, None)], vec![])).is_err());
    assert!(post(&mut db, &v("journal", "x", vec![(6, 100, None), (3, -100, None)], vec![])).is_err()); // other company
    assert!(post(&mut db, &v("sales", "big", vec![(4, 100, None), (3, -100, None)], vec![Stock::Sale { item: 1, qty: 99000 }])).is_err());
    assert!(db.execute("DELETE FROM posting", []).is_err());

    backup(&db, copy.to_str().unwrap()).unwrap();
    for d in [&db, &open(copy.to_str().unwrap()).unwrap()] {
        let b: Vec<i64> = (1..=5).map(|l| balance(d, 1, l).unwrap()).collect();
        assert_eq!(b, [60000, -60000, -80000, 60000, 20000]);
        assert_eq!(b.iter().sum::<i64>(), 0);
        assert_eq!(stock(d, 1, 1).unwrap(), (6000, 36000));
        let n: i64 = d.query_row("SELECT COUNT(*) FROM voucher", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 3); // rejected vouchers left nothing behind
    }
    db.execute("UPDATE company SET locked_through='2026-12-31' WHERE id=1", []).unwrap();
    assert!(post(&mut db, &v("journal", "late", vec![(4, 100, None), (3, -100, None)], vec![])).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
