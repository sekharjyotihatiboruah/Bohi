import { createRoot } from "react-dom/client";
import { useEffect, useState, KeyboardEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./style.css";

const KINDS: Record<string, string> = { F4: "contra", F5: "payment", F6: "receipt", F7: "journal" };
const today = () => new Date().toLocaleDateString("en-CA");
const money = (p: number) => (p / 100).toLocaleString("en-IN", { minimumFractionDigits: 2 });
const blank = () => ({ id: crypto.randomUUID(), date: today(), lines: [["", "", ""], ["", "", ""]] });
type Row = [number, string, string, number];

function App() {
  const [company, setCompany] = useState<[number, string] | null>(null);
  const [kind, setKind] = useState("receipt");
  const [draft, setDraft] = useState(blank);
  const [ledgers, setLedgers] = useState<string[]>([]);
  const [book, setBook] = useState<Row[]>([]);
  const [open, setOpen] = useState<[string, number][] | null>(null);
  const [name, setName] = useState("");
  const [msg, setMsg] = useState("");
  const cid = company?.[0];
  const call = (cmd: string, args = {}) => invoke<any>(cmd, args).catch(e => { setMsg(String(e)); throw e; });
  const load = async () => {
    const c = await call("company");
    setCompany(c);
    if (c) { setLedgers(await call("ledgers", { company: c[0] })); setBook(await call("day_book", { company: c[0] })); }
  };
  useEffect(() => { load(); }, []);

  const save = async () => {
    await call("save", { company: cid, kind, date: draft.date, requestId: draft.id, lines: draft.lines.filter(l => l.join("")) });
    setDraft(blank()); setMsg("Voucher saved"); await load();
    document.getElementById("date")?.focus();
  };
  const addLedger = async () => { await call("add_ledger", { company: cid, name }); setName(""); setMsg("Ledger created"); await load(); };

  useEffect(() => {
    const key = (e: globalThis.KeyboardEvent) => {
      if (KINDS[e.key] && !e.altKey) { e.preventDefault(); setKind(KINDS[e.key]); setDraft(d => ({ ...d, id: crypto.randomUUID() })); setOpen(null); document.getElementById("date")?.focus(); }
      else if (e.ctrlKey && e.key.toLowerCase() === "a") { e.preventDefault(); if (cid && !open && !e.repeat) save().catch(() => {}); }
      else if (e.altKey && e.key.toLowerCase() === "c") { e.preventDefault(); document.getElementById("ledger")?.focus(); }
      else if (e.key === "Escape") setOpen(null);
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  // Enter moves forward like Tab; on the last amount it adds a line.
  const next = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key !== "Enter") return;
    e.preventDefault();
    const all = [...document.querySelectorAll<HTMLInputElement>("[data-f]")];
    const i = all.indexOf(e.currentTarget);
    if (all[i + 1]) all[i + 1].focus();
    else { setDraft(d => ({ ...d, lines: [...d.lines, ["", "", ""]] })); setTimeout(() => document.querySelectorAll<HTMLInputElement>("[data-f]")[i + 1]?.focus()); }
  };
  const edit = (r: number, c: number, v: string) =>
    setDraft(d => ({ ...d, id: crypto.randomUUID(), lines: d.lines.map((l, i) => i === r ? l.map((x, j) => j === c ? v : x) : l) }));

  if (!company) return <main><h2>Create your company</h2>
    <input autoFocus placeholder="Company name" value={name} onChange={e => setName(e.target.value)}
      onKeyDown={async e => { if (e.key === "Enter") { await call("add_company", { name }); setName(""); await load(); } }} />
    <p>{msg || "Type a name and press Enter."}</p></main>;

  return <>
    <header><b>{company[1]}</b><span>FY from 1 April 2026</span></header>
    <main>
      <nav>{Object.entries(KINDS).map(([k, v]) => <button key={k} onClick={() => { setKind(v); setOpen(null); }}>{k} {v}</button>)}</nav>
      <h2>{kind[0].toUpperCase() + kind.slice(1)} voucher</h2>
      <input id="date" data-f type="date" value={draft.date} onChange={e => setDraft({ ...draft, id: crypto.randomUUID(), date: e.target.value })} onKeyDown={next} />
      <table><thead><tr><th>Ledger</th><th>Debit ₹</th><th>Credit ₹</th></tr></thead><tbody>
        {draft.lines.map((l, r) => <tr key={r}>{l.map((v, c) => <td key={c}>
          <input data-f autoFocus={!r && !c} list={c ? undefined : "list"} className={c ? "n" : ""} value={v} onChange={e => edit(r, c, e.target.value)} onKeyDown={next} /></td>)}</tr>)}
      </tbody></table>
      <datalist id="list">{ledgers.map(l => <option key={l} value={l} />)}</datalist>
      <p><button onClick={() => save().catch(() => {})}>Save (Ctrl+A)</button> <span role="status">{msg}</span></p>
      <input id="ledger" placeholder="New ledger (Alt+C)" value={name} onChange={e => setName(e.target.value)} onKeyDown={e => e.key === "Enter" && addLedger()} />
      <h2>Day Book</h2>
      {!book.length && <p>No vouchers yet. Create two ledgers, then save a voucher.</p>}
      <table><tbody>{book.map(([id, date, k, total]) => <tr key={id} tabIndex={0}
        onClick={async () => setOpen(await call("voucher", { company: cid, id }))}
        onKeyDown={async e => { if (e.key === "Enter") setOpen(await call("voucher", { company: cid, id })); }}>
        <td>{date}</td><td>{k}</td><td className="n">{money(total)}</td></tr>)}</tbody></table>
      {open && <><h3>Saved voucher (Esc closes)</h3><table><tbody>{open.map(([l, a], i) =>
        <tr key={i}><td>{l}</td><td className="n">{money(Math.abs(a))} {a > 0 ? "Dr" : "Cr"}</td></tr>)}</tbody></table></>}
    </main></>;
}
createRoot(document.getElementById("root")!).render(<App />);
