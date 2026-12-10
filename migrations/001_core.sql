CREATE TABLE company(id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, fy_start TEXT NOT NULL, locked_through TEXT NOT NULL DEFAULT '');
CREATE TABLE ledger(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES company, name TEXT NOT NULL, grp TEXT NOT NULL,
  UNIQUE(company_id,name), UNIQUE(company_id,id));
CREATE TABLE item(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES company, name TEXT NOT NULL,
  UNIQUE(company_id,name), UNIQUE(company_id,id));
CREATE TABLE voucher(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL REFERENCES company, kind TEXT NOT NULL
  CHECK(kind IN ('sales','purchase','receipt','payment','contra','journal','credit_note','debit_note')),
  date TEXT NOT NULL CHECK(date IS date(date)), request_id TEXT NOT NULL, fingerprint TEXT NOT NULL,
  UNIQUE(company_id,request_id), UNIQUE(company_id,id));
-- amounts in paise (+Dr, -Cr); quantities in thousandths (+in, -out)
CREATE TABLE posting(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL, voucher_id INTEGER NOT NULL, ledger_id INTEGER NOT NULL,
  amount INTEGER NOT NULL CHECK(amount<>0), bill TEXT,
  FOREIGN KEY(company_id,voucher_id) REFERENCES voucher(company_id,id),
  FOREIGN KEY(company_id,ledger_id) REFERENCES ledger(company_id,id));
CREATE TABLE stock_move(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL, voucher_id INTEGER NOT NULL, item_id INTEGER NOT NULL,
  qty INTEGER NOT NULL CHECK(qty<>0), value INTEGER NOT NULL,
  FOREIGN KEY(company_id,voucher_id) REFERENCES voucher(company_id,id),
  FOREIGN KEY(company_id,item_id) REFERENCES item(company_id,id));
CREATE TABLE audit(id INTEGER PRIMARY KEY, company_id INTEGER NOT NULL, voucher_id INTEGER NOT NULL, action TEXT NOT NULL,
  at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TRIGGER period_lock BEFORE INSERT ON voucher
  WHEN NEW.date <= (SELECT locked_through FROM company WHERE id=NEW.company_id)
  BEGIN SELECT RAISE(ABORT,'period locked'); END;
CREATE TRIGGER v_u BEFORE UPDATE ON voucher BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER v_d BEFORE DELETE ON voucher BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER p_u BEFORE UPDATE ON posting BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER p_d BEFORE DELETE ON posting BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER s_u BEFORE UPDATE ON stock_move BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER s_d BEFORE DELETE ON stock_move BEGIN SELECT RAISE(ABORT,'posted'); END;
CREATE TRIGGER a_u BEFORE UPDATE ON audit BEGIN SELECT RAISE(ABORT,'audit'); END;
CREATE TRIGGER a_d BEFORE DELETE ON audit BEGIN SELECT RAISE(ABORT,'audit'); END;
