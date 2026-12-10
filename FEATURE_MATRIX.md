# Feature matrix (first draft from the brief; not yet expanded or checked against TallyHelp)
"Bahi" is a placeholder name. Partial = backend only, no UI.

| Workflow | Phase | Depends on | Acceptance test | Status |
|---|---|---|---|---|
| Companies, financial years | 1 | schema | Two companies stay isolated | Partial: isolation tested |
| Groups, ledgers, parties, opening balances | 1 | company | Openings reconcile | Partial: opening balances tested; no group hierarchy |
| Items, units, godowns | 1/3 | company | Stock by unit and godown | Partial: items only |
| Voucher types, numbering, settings | 1 | company | Unique sequential numbers | Not started |
| Sales, purchase, split payment, sales return | 1 | ledgers, stock | tests/scenario.rs | Partial: passes |
| Receipt, payment, contra, journal, debit note | 1 | posting | Each type posts and reopens | Partial: generic posting, not each tested |
| Bill-wise, advances, credit terms | 1/2 | parties | Outstanding matches bills | Partial: reference stored |
| Cost centres | 2 | posting | Totals match ledger | Not started |
| Edit, reverse, cancel with audit | 2 | audit | History preserved | Not started (posted rows are locked) |
| Period lock | 1 | company | Locked date rejected | Partial: tested |
| Keyboard UI, Go To, drill-down | 1 | Tauri, React | Mouse-free create, save, reopen | Partial: F4-F7 voucher save and reopen tested on Linux; no Go To |
| Invoice print and preview | 1 | UI | A4 output checked | Not started |
| Backup and restore | 1 | SQLite | Balances and stock match | Partial: backup copy reopened and checked |
| Day Book, registers, cash/bank books | 1 | posting | Drill to voucher | Partial: Day Book, ledger, voucher drill-down tested; no registers or cash/bank books |
| Trial Balance, P&L, Balance Sheet | 1 | openings, valuation | Balances to the paisa | Partial: Trial Balance tested; no P&L or Balance Sheet |
| Ageing, cash flow, stock, cost reports | 2 | bills, centres | Matches source records | Not started |
| Statement import, reconciliation, cheques | 3 | bank ledgers | No duplicate matches | Not started |
| Connected banking | Separate | provider access | Sandbox verified | Blocked: no provider |
| Orders, delivery/receipt notes, transfers, physical stock | 3 | items | No double counting | Not started |
| Batches, expiry, reorder, POS, barcode, BOM, job work | 3 | godowns | Per-workflow stock checks | Not started |
| GST invoices, HSN/SAC, returns, reconciliation | 4 | official rules | Validates against schema | Not started |
| E-invoice, e-way bill | 4 | credentials, sandbox | Real sandbox response | Blocked: no credentials |
| TDS/TCS, payroll, payslips | 4 | official rules | Worked examples match | Not started |
| Roles, permissions | 2 | users | Backend refuses | Not started |
| Excel/CSV, Tally import, PDF/Excel export | 2 | masters | Preview, row errors, no duplicates | Not started |
| LAN multi-user | Separate | sync design | Concurrent posting | Not started |
| Windows .exe installer, performance figures | 1 | Windows machine | Install, launch, uninstall | Not started |
