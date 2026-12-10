ALTER TABLE ledger ADD COLUMN opening INTEGER NOT NULL DEFAULT 0;
ALTER TABLE item ADD COLUMN opening_qty INTEGER NOT NULL DEFAULT 0 CHECK(opening_qty>=0);
ALTER TABLE item ADD COLUMN opening_value INTEGER NOT NULL DEFAULT 0 CHECK(opening_value>=0);
CREATE TRIGGER ledger_opening_lock BEFORE UPDATE OF opening ON ledger
  WHEN (SELECT locked_through FROM company WHERE id=OLD.company_id)<>''
  BEGIN SELECT RAISE(ABORT,'period locked'); END;
CREATE TRIGGER item_opening_lock BEFORE UPDATE OF opening_qty,opening_value ON item
  WHEN EXISTS(SELECT 1 FROM stock_move WHERE item_id=OLD.id)
    OR (SELECT locked_through FROM company WHERE id=OLD.company_id)<>''
  BEGIN SELECT RAISE(ABORT,'opening stock is in use or locked'); END;
