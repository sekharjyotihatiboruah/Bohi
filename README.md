# Bahi core
Rust + SQLite accounting core. Run `cargo test` (verified on Linux, cargo 1.75).
On Windows: install Rust (MSVC) and Visual Studio C++ Build Tools, then `cargo test`.
App: `cd app`, `npm ci`, `npm run tauri dev`. Installer: run the GitHub workflow (not yet run).

Limits: stock valuation is weighted average only; backdated stock entries are refused;
sales-return quantities are tracked through audit rows (replace with a link table);
bill references and voucher kind rules are not validated.
