// Payer Drift — dashboard client. No framework, no build step.
// All strings that originate in 835 files are inserted with textContent.

/* ============================================================== utilities */

const SVGNS = "http://www.w3.org/2000/svg";

function el(tag, props, ...kids) {
  const node = document.createElement(tag);
  applyProps(node, props);
  append(node, kids);
  return node;
}

function sv(tag, props, ...kids) {
  const node = document.createElementNS(SVGNS, tag);
  applyProps(node, props, true);
  append(node, kids);
  return node;
}

function applyProps(node, props, isSvg) {
  if (!props) return;
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue;
    if (k === "class") node.setAttribute("class", v);
    else if (k === "text") node.textContent = v;
    else if (k === "style" && typeof v === "object") Object.assign(node.style, v);
    else if (k.startsWith("on") && typeof v === "function") node.addEventListener(k.slice(2).toLowerCase(), v);
    else if (k === "dataset") Object.assign(node.dataset, v);
    else node.setAttribute(k, v === true ? "" : String(v));
  }
  if (isSvg) return;
}

function append(node, kids) {
  for (const kid of kids.flat(Infinity)) {
    if (kid === null || kid === undefined || kid === false) continue;
    node.appendChild(typeof kid === "string" || typeof kid === "number" ? document.createTextNode(String(kid)) : kid);
  }
}

const ICONS = {
  octagon: [["polygon", { points: "8,2.6 16,2.6 21.4,8 21.4,16 16,21.4 8,21.4 2.6,16 2.6,8" }], ["path", { d: "M12 7.6v5" }], ["path", { d: "M12 16.4h.01" }]],
  triangle: [["path", { d: "M10.3 4.1 2.6 17.6A2 2 0 0 0 4.3 20.6h15.4a2 2 0 0 0 1.7-3L13.7 4.1a2 2 0 0 0-3.4 0z" }], ["path", { d: "M12 9.4v4" }], ["path", { d: "M12 17.1h.01" }]],
  alert: [["circle", { cx: 12, cy: 12, r: 9.2 }], ["path", { d: "M12 7.8v5" }], ["path", { d: "M12 16.2h.01" }]],
  info: [["circle", { cx: 12, cy: 12, r: 9.2 }], ["path", { d: "M12 11v5.4" }], ["path", { d: "M12 7.8h.01" }]],
  up: [["polyline", { points: "3,17 9,11 13,15 21,7" }], ["polyline", { points: "15,7 21,7 21,13" }]],
  down: [["polyline", { points: "3,7 9,13 13,9 21,17" }], ["polyline", { points: "15,17 21,17 21,11" }]],
  check: [["polyline", { points: "4.5,12.5 9.5,17.5 19.5,6.5" }]],
  checkCircle: [["circle", { cx: 12, cy: 12, r: 9.2 }], ["polyline", { points: "8,12.4 10.8,15.2 16.2,9.6" }]],
  clock: [["circle", { cx: 12, cy: 12, r: 9.2 }], ["polyline", { points: "12,7 12,12 15.4,14" }]],
  search: [["circle", { cx: 11, cy: 11, r: 6.6 }], ["path", { d: "m16 16 4.4 4.4" }]],
  sun: [["circle", { cx: 12, cy: 12, r: 4 }], ["path", { d: "M12 2.5v2M12 19.5v2M4.6 4.6 6 6M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4" }]],
  moon: [["path", { d: "M20.4 14.4A8.4 8.4 0 0 1 9.6 3.6a8.4 8.4 0 1 0 10.8 10.8z" }]],
  copy: [["rect", { x: 8.5, y: 8.5, width: 12, height: 12, rx: 2.4 }], ["path", { d: "M15.5 8.5V5.6a2 2 0 0 0-2-2H5.6a2 2 0 0 0-2 2v7.9a2 2 0 0 0 2 2h2.9" }]],
  download: [["path", { d: "M12 3.5v11.5" }], ["polyline", { points: "7,10.5 12,15.5 17,10.5" }], ["path", { d: "M4.5 20.5h15" }]],
  upload: [["path", { d: "M12 15.5V4" }], ["polyline", { points: "7,9 12,4 17,9" }], ["path", { d: "M4.5 20.5h15" }]],
  file: [["path", { d: "M14 2.6H6.6a2 2 0 0 0-2 2v14.8a2 2 0 0 0 2 2h10.8a2 2 0 0 0 2-2V8z" }], ["polyline", { points: "14,2.6 14,8 19.4,8" }]],
  folder: [["path", { d: "M3.5 7.2a2 2 0 0 1 2-2h4.1l2 2.3h6.9a2 2 0 0 1 2 2v8.3a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" }]],
  table: [["rect", { x: 3.5, y: 4.5, width: 17, height: 15, rx: 2.2 }], ["path", { d: "M3.5 9.5h17M3.5 14.5h17M9.5 9.5v10" }]],
  lock: [["rect", { x: 5, y: 10.5, width: 14, height: 10, rx: 2.2 }], ["path", { d: "M8.2 10.5V7.8a3.8 3.8 0 0 1 7.6 0v2.7" }]],
  x: [["path", { d: "M6 6l12 12M18 6 6 18" }]],
  left: [["polyline", { points: "15,5 8,12 15,19" }]],
  right: [["polyline", { points: "9,5 16,12 9,19" }]],
  arrowRight: [["path", { d: "M4 12h15.5" }], ["polyline", { points: "13.5,6 19.5,12 13.5,18" }]],
  arrowUp: [["path", { d: "M7 17 17 7" }], ["polyline", { points: "8,7 17,7 17,16" }]],
  arrowDown: [["path", { d: "M7 7l10 10" }], ["polyline", { points: "17,8 17,17 8,17" }]],
  wrench: [["path", { d: "M14.6 6.4a4.2 4.2 0 0 0-5.5 5.3L4.3 16.5a1.6 1.6 0 0 0 2.2 2.2l4.8-4.8a4.2 4.2 0 0 0 5.3-5.5l-2.6 2.6-2.2-.5-.5-2.2z" }]],
  undo: [["polyline", { points: "9,14.5 4.5,10 9,5.5" }], ["path", { d: "M4.5 10h10a5 5 0 0 1 0 10H11" }]],
  sparkle: [["path", { d: "M12 3.2l1.8 5.4 5.5 1.9-5.5 1.9L12 17.8l-1.8-5.4-5.5-1.9 5.5-1.9z" }], ["path", { d: "M19 16.5l.6 1.8 1.8.6-1.8.6-.6 1.8-.6-1.8-1.8-.6 1.8-.6z" }]],
  shield: [["path", { d: "M12 2.8 19.4 5.6v5.9c0 4.6-3.1 8.3-7.4 9.7-4.3-1.4-7.4-5.1-7.4-9.7V5.6z" }], ["polyline", { points: "8.8,12 11,14.2 15.4,9.8" }]],
  ban: [["circle", { cx: 12, cy: 12, r: 9.2 }], ["path", { d: "M5.6 5.6l12.8 12.8" }]],
  activity: [["polyline", { points: "2.8,12 6.8,12 9.8,4.5 14.2,19.5 17.2,12 21.2,12" }]],
  bulb: [["path", { d: "M9.2 18h5.6M10.2 21h3.6" }], ["path", { d: "M12 3a6 6 0 0 0-3.7 10.7c.7.6 1.1 1.4 1.1 2.3v.2h5.2V16c0-.9.4-1.7 1.1-2.3A6 6 0 0 0 12 3z" }]],
  flask: [["path", { d: "M9 3h6M10 3v6.3L4.9 18A2 2 0 0 0 6.6 21h10.8a2 2 0 0 0 1.7-3L14 9.3V3" }], ["path", { d: "M7.4 15h9.2" }]],
  building: [["rect", { x: 4.5, y: 3, width: 15, height: 18, rx: 2 }], ["path", { d: "M9 7.5h1.5M13.5 7.5H15M9 11.5h1.5M13.5 11.5H15M10 21v-4h4v4" }]],
  dollar: [["path", { d: "M12 3v18" }], ["path", { d: "M16.5 7.4c-.8-1.2-2.4-1.9-4.5-1.9-2.6 0-4.4 1.2-4.4 3.1 0 4.3 9 2.3 9 6.6 0 1.9-1.9 3.1-4.6 3.1-2.1 0-3.8-.8-4.6-2.1" }]],
  grid: [["rect", { x: 3.5, y: 3.5, width: 7, height: 7, rx: 1.6 }], ["rect", { x: 13.5, y: 3.5, width: 7, height: 7, rx: 1.6 }], ["rect", { x: 3.5, y: 13.5, width: 7, height: 7, rx: 1.6 }], ["rect", { x: 13.5, y: 13.5, width: 7, height: 7, rx: 1.6 }]],
  database: [["ellipse", { cx: 12, cy: 5.6, rx: 7.5, ry: 2.8 }], ["path", { d: "M4.5 5.6v12.8c0 1.5 3.4 2.8 7.5 2.8s7.5-1.3 7.5-2.8V5.6M4.5 12c0 1.5 3.4 2.8 7.5 2.8s7.5-1.3 7.5-2.8" }]],
  rotate: [["path", { d: "M3.5 12a8.5 8.5 0 1 0 2.5-6" }], ["polyline", { points: "3.5,3.5 3.5,8.5 8.5,8.5" }]],
};

function icon(name, cls = "i") {
  const svg = sv("svg", { class: cls, viewBox: "0 0 24 24", "aria-hidden": "true" });
  for (const [tag, attrs] of ICONS[name] || ICONS.info) svg.appendChild(sv(tag, attrs));
  return svg;
}

function logoMark() {
  const svg = sv("svg", { width: 18, height: 18, viewBox: "0 0 24 24", fill: "none", "aria-hidden": "true" });
  svg.appendChild(sv("path", { d: "M2.5 16.5h7.2l3.1-9h8.7", stroke: "var(--ink-3)", "stroke-width": 1.8, "stroke-linecap": "round", "stroke-linejoin": "round" }));
  svg.appendChild(sv("path", { d: "M12.8 7.5h8.7", stroke: "var(--accent)", "stroke-width": 1.8, "stroke-linecap": "round" }));
  svg.appendChild(sv("circle", { cx: 21.5, cy: 7.5, r: 2.2, fill: "var(--accent)" }));
  return svg;
}

/* ============================================================ formatting */

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_LONG = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

const toMs = (iso) => {
  const [y, m, d] = iso.split("-").map(Number);
  return Date.UTC(y, m - 1, d);
};
const DAY = 86400000;

function fmtDate(iso, style = "short") {
  if (!iso) return "—";
  const d = new Date(toMs(iso));
  const m = d.getUTCMonth(), day = d.getUTCDate(), y = d.getUTCFullYear();
  if (style === "long") return `${MONTHS_LONG[m]} ${day}, ${y}`;
  if (style === "md") return `${MONTHS[m]} ${day}`;
  if (style === "my") return `${MONTHS[m]} ${y}`;
  return `${MONTHS[m]} ${day}, ${y}`;
}

function fmtInt(v) {
  return Math.round(v).toLocaleString("en-US");
}

function fmtMoney(v, opts = {}) {
  const a = Math.abs(v);
  const sign = v < 0 ? "−" : opts.plus && v > 0 ? "+" : "";
  if (opts.cents) return `${sign}$${a.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
  if (opts.compact !== false && a >= 1e6) return `${sign}$${(a / 1e6).toFixed(a >= 1e7 ? 1 : 2)}M`;
  if (opts.compact !== false && a >= 1e4) return `${sign}$${(a / 1e3).toFixed(1)}K`;
  return `${sign}$${Math.round(a).toLocaleString("en-US")}`;
}

function fmtPct(v, digits = 1) {
  const p = v * 100;
  if (p > 0 && p < 0.1) return "<0.1%";
  return `${p.toFixed(digits)}%`;
}

function fmtMetric(v, metric) {
  if (metric === "rate") return fmtPct(v);
  if (metric === "amount") return fmtMoney(v, { cents: true });
  if (metric === "money") return fmtMoney(v);
  if (metric === "days") return `${Math.round(v)} days`;
  return String(v);
}

function fmtAxis(v, metric) {
  if (metric === "rate") return `${Math.round(v * 100)}%`;
  if (metric === "amount") return `$${v >= 100 ? Math.round(v) : v.toFixed(0)}`;
  if (metric === "money") return v >= 1000 ? `$${Math.round(v / 1000)}K` : `$${Math.round(v)}`;
  if (metric === "days") return `${Math.round(v)}d`;
  return String(v);
}

const NUMBER_WORDS = ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten"];

/* ================================================================= state */

const SEV = {
  critical: { label: "Critical", color: "var(--critical)", icon: "octagon" },
  high: { label: "High", color: "var(--serious)", icon: "triangle" },
  medium: { label: "Medium", color: "var(--warning)", icon: "alert" },
  low: { label: "Low", color: "var(--neutral)", icon: "info" },
  positive: { label: "Improvement", color: "var(--good)", icon: "up" },
};

const KIND_ICON = {
  denial_spike: "ban",
  adjustment_spike: "down",
  new_code: "sparkle",
  improvement: "up",
  payment_cut: "down",
  payment_raise: "up",
  slowdown: "clock",
  speedup: "clock",
};

const store = {
  get(k, d) {
    try {
      const v = localStorage.getItem(k);
      return v === null ? d : JSON.parse(v);
    } catch {
      return d;
    }
  },
  set(k, v) {
    try {
      localStorage.setItem(k, JSON.stringify(v));
    } catch {
      /* storage may be unavailable in sandboxed frames */
    }
  },
  ok() {
    try {
      localStorage.setItem("pd.probe", "1");
      localStorage.removeItem("pd.probe");
      return true;
    } catch {
      return false;
    }
  },
};

const wlDefaults = () => ({ view: "todo", payer: "all", cat: "all", team: "all", who: "all", q: "", sort: "priority", shown: 50, sel: new Set(), open: null, drift: null, rule: null });
const rulesDefaults = () => ({ payer: "all", cat: "all", q: "", sort: "monthly" });
const upDefaults = () => ({ view: "open", payer: "all", q: "", pattern: null, open: new Set(), shown: 50 });
const msDefaults = () => ({ view: null, payer: "all", q: "", pattern: null, open: new Set(), shown: 50 });
const anDefaults = () => ({ range: 12, payer: "all", codesShown: 12 });
const checkDefaults = () => ({ result: null, view: "todo", payer: "all", q: "", group: null, open: new Set(), shown: 60, autoTried: false, quick: null, quickResult: null, files: null, chosen: new Map(), asking: null, fixing: false, fixlog: null, undo: [] });

const state = {
  report: null,
  mode: "static",
  view: "attention",
  payer: "all",
  q: "",
  selected: null,
  ack: store.get("pd.ack", {}),
  chartMode: "chart",
  filesShown: 15,
  animated: false,
  // static mode only: "unknown" until probed, then "ready" or "missing"
  engine: "unknown",
  // static mode: the viewer's own files are loaded in the browser engine
  local: false,
  // denial worklist filters and selection
  wl: wlDefaults(),
  // rules page filters
  rules: rulesDefaults(),
  // claim check: the last batch checked and the one-claim form
  check: checkDefaults(),
  // underpayments: claim filters
  up: upDefaults(),
  // claims sent: filters
  ms: msDefaults(),
  // analytics: period and payer
  an: anDefaults(),
};

const app = document.getElementById("app");

/* ============================================================ data access */

async function loadReport() {
  const embedded = document.getElementById("pd-data");
  if (embedded && embedded.textContent.trim().length > 2) {
    state.mode = "static";
    return JSON.parse(embedded.textContent);
  }
  const res = await fetch("api/report", { cache: "no-store" });
  if (!res.ok) throw new Error(`report request failed: ${res.status}`);
  state.mode = "server";
  return res.json();
}

const drifts = () => state.report.drifts;
const driftById = (id) => drifts().find((d) => d.id === id);
const payerById = (id) => state.report.payers.find((p) => p.id === id);
const isAttention = (d) => d.status === "active" && d.direction === "worse";

function filtered() {
  const q = state.q.trim().toLowerCase();
  return drifts().filter((d) => {
    if (state.view === "attention" && !(isAttention(d) && !state.ack[d.id])) return false;
    if (state.view === "resolved" && d.status !== "resolved") return false;
    if (state.view === "improvements" && d.direction !== "better") return false;
    if (state.payer !== "all" && d.payer_id !== state.payer) return false;
    if (q) {
      const hay = [d.headline, d.payer, d.code, d.carc, d.kind_label, d.code_label, d.carc_label].join(" ").toLowerCase();
      if (!q.split(/\s+/).every((t) => hay.includes(t))) return false;
    }
    return true;
  });
}

function shortTag(d) {
  if (d.metric === "days") return "days to pay";
  if (d.metric === "amount") return `${d.code} · allowed`;
  return `${d.code === "ALL" ? "all codes" : d.code} · ${d.carc}`;
}

function moveText(d) {
  return `${fmtMetric(d.before.value, d.metric)} → ${fmtMetric(d.after.value, d.metric)}`;
}

function impactText(d) {
  if (d.metric === "days") return `${fmtMoney(Math.abs(d.impact_total))} in A/R`;
  if (d.direction === "better") return `+${fmtMoney(Math.abs(d.impact_monthly))}/mo`;
  if (d.status === "resolved") return `${fmtMoney(Math.abs(d.impact_total))} lost`;
  return `${fmtMoney(d.impact_monthly)}/mo`;
}

/* ================================================================ router */

function parseRoute() {
  const h = location.hash.replace(/^#\/?/, "");
  const [name, ...rest] = h.split("/");
  const id = rest.length ? decodeURIComponent(rest.join("/")) : null;
  if (name === "drift" && id) return { name: "overview", drift: id };
  if (name === "payers") return { name: "payers" };
  if (name === "payer" && id) return { name: "payer", id };
  if (name === "data") return { name: "data" };
  if (name === "worklist") return { name: "worklist", key: id };
  if (name === "rules") return { name: "rules", id };
  if (name === "check") return { name: "check" };
  if (name === "underpaid") return { name: "underpaid", id };
  if (name === "claims") return { name: "claims", id };
  if (name === "analytics") return { name: "analytics" };
  return { name: "overview" };
}

function go(hash) {
  if (location.hash === hash) render();
  else location.hash = hash;
}

/* ================================================================ chrome */

function topbar(route) {
  const r = state.report;
  const attention = drifts().filter((d) => isAttention(d) && !state.ack[d.id]).length;
  const toWork = r.worklist ? worklistSummary().todo.length : 0;
  const link = (hash, label, active, extra) =>
    el("a", { href: hash, "aria-current": active ? "page" : null }, label, extra);
  const themeBtn = el(
    "button",
    {
      class: "icon-btn",
      type: "button",
      "aria-label": "Toggle light or dark theme",
      title: "Toggle theme (T)",
      onclick: toggleTheme,
    },
    icon(document.documentElement.dataset.theme === "light" ? "moon" : "sun"),
  );
  const range = r.meta.first_date ? `${fmtDate(r.meta.first_date, "my")} → ${fmtDate(r.meta.last_date, "my")}` : "No data";
  return el(
    "header",
    { class: "topbar" },
    el(
      "div",
      { class: "topbar-inner" },
      el("a", { class: "brand", href: "#/", "aria-label": "Payer Drift home" }, el("span", { class: "brand-mark" }, logoMark()), el("span", { class: "brand-word" }, "Payer", el("em", {}, "Drift"))),
      el(
        "nav",
        { class: "nav", "aria-label": "Primary" },
        link("#/", "Overview", route.name === "overview", attention ? el("span", { class: "count", "aria-label": `${attention} need attention` }, String(attention)) : null),
        link("#/worklist", "Worklist", route.name === "worklist", toWork ? el("span", { class: "count neutral", "aria-label": `${toWork} denials to work` }, toWork > 999 ? `${Math.floor(toWork / 1000)}K` : String(toWork)) : null),
        link("#/underpaid", "Underpaid", route.name === "underpaid"),
        link("#/claims", el("span", {}, "Claims", el("span", { class: "nav-long" }, " sent")), route.name === "claims", msToFollow(r.matching) ? el("span", { class: "count", "aria-label": `${msToFollow(r.matching)} claims rejected or overdue` }, String(msToFollow(r.matching))) : null),
        link("#/rules", "Rules", route.name === "rules"),
        link("#/check", el("span", {}, "Check", el("span", { class: "nav-long" }, " claims")), route.name === "check"),
        link("#/analytics", "Analytics", route.name === "analytics"),
        link("#/payers", "Payers", route.name === "payers" || route.name === "payer"),
        link("#/data", el("span", {}, "Data", el("span", { class: "nav-long" }, " & method")), route.name === "data"),
      ),
      el(
        "div",
        { class: "top-actions" },
        el(
          "a",
          { class: "chip-data", href: "#/data", title: `${r.meta.source}. Use your own data` },
          el("span", { class: `dot${r.meta.synthetic ? "" : " live"}` }),
          r.meta.synthetic ? el("span", {}, el("span", { class: "chip-long" }, "Synthetic demo"), el("span", { class: "chip-short" }, "Demo")) : "Your data",
          el("span", { class: "chip-long faint" }, "·"),
          el("span", { class: "chip-long" }, range),
        ),
        el("button", { class: "btn-search", type: "button", onclick: openPalette, "aria-label": "Search (Control or Command K)" }, icon("search", "i sm"), el("span", {}, "Search"), el("kbd", {}, navigator.platform.includes("Mac") ? "⌘K" : "Ctrl K")),
        themeBtn,
      ),
    ),
  );
}

function footer() {
  const m = state.report.meta;
  return el(
    "footer",
    { class: "footer" },
    el("span", {}, `Payer Drift ${m.version} · runs locally; patient names and member IDs are never read`),
    el("span", {}, `Report generated ${m.generated_at.replace("T", " ").slice(0, 16)}`),
  );
}

function toggleTheme() {
  const next = document.documentElement.dataset.theme === "light" ? "dark" : "light";
  document.documentElement.dataset.theme = next;
  store.set("pd.theme", next);
  render({ keepScroll: true });
}

/* ================================================================ charts */

function niceStep(range, count) {
  const raw = range / Math.max(1, count);
  const mag = Math.pow(10, Math.floor(Math.log10(raw)));
  const norm = raw / mag;
  const step = norm >= 5 ? 10 : norm >= 2 ? 5 : norm >= 1 ? 2 : 1;
  return step * mag;
}

function niceDomain(lo, hi, count = 4, zero = false) {
  if (zero) lo = 0;
  if (hi - lo < 1e-9) hi = lo + 1;
  const step = niceStep(hi - lo, count);
  return { lo: Math.floor(lo / step) * step, hi: Math.ceil(hi / step) * step, step };
}

function monthTicks(x0, x1, maxTicks) {
  const out = [];
  const d = new Date(x0);
  let y = d.getUTCFullYear(), m = d.getUTCMonth() + 1;
  if (m > 11) { m = 0; y++; }
  const all = [];
  while (Date.UTC(y, m, 1) <= x1) {
    all.push({ t: Date.UTC(y, m, 1), m, y });
    m++;
    if (m > 11) { m = 0; y++; }
  }
  const every = Math.max(1, Math.ceil(all.length / maxTicks));
  all.forEach((tk, i) => { if (i % every === 0) out.push(tk); });
  return out;
}

function monthLabel(tk) {
  return tk.m === 0 ? `${MONTHS[0]} ’${String(tk.y).slice(2)}` : MONTHS[tk.m];
}

/** Rolling aggregate inside regime boundaries so steps stay sharp. */
function smoothWithin(points, bounds, win = 2) {
  // A week belongs to the regime in force at its last day.
  const seg = (p) => bounds.findIndex((b, i) => p.wEnd < (bounds[i + 1] ?? Infinity) && p.wEnd >= b);
  return points.map((p, i) => {
    const s = seg(p);
    let num = 0, den = 0;
    for (let j = i - win; j <= i + win; j++) {
      const q = points[j];
      if (!q || seg(q) !== s) continue;
      num += q.v * q.n;
      den += q.n;
    }
    return den ? num / den : p.v;
  });
}

function lineChart(host, opts) {
  const { points: raw, metric, regimes = [], onset, resolved, color = "var(--series)", sevColor, height = 270, label } = opts;
  host.textContent = "";
  const weekly = opts.weekly !== false;
  const points = raw.map((p) => ({ ...p, ms: toMs(p.t) + (weekly ? 3 * DAY : 0), wEnd: toMs(p.t) + (weekly ? 6 * DAY : 0) }));
  if (!points.length) {
    host.appendChild(el("p", { class: "muted" }, "No data in range."));
    return;
  }
  const width = Math.max(320, host.clientWidth || 640);
  const M = { t: 30, r: regimes.length ? 86 : 16, b: 28, l: 46 };
  const W = width - M.l - M.r, H = height - M.t - M.b;
  const x0 = points[0].ms - 3 * DAY, x1 = points[points.length - 1].ms + 4 * DAY;
  const bounds = [-Infinity];
  regimes.slice(1).forEach((g) => bounds.push(toMs(g.start)));
  const smooth = smoothWithin(points, bounds);
  const vals = [...smooth, ...regimes.map((g) => g.value)];
  if (metric === "rate") vals.push(...regimes.map((g) => g.hi));
  let lo = Math.min(...vals), hi = Math.max(...vals);
  const zero = metric === "rate" || metric === "days" || metric === "money";
  if (!zero) { const pad = (hi - lo) * 0.25 || hi * 0.05; lo -= pad; hi += pad; }
  else hi *= 1.12;
  if (metric === "rate") hi = Math.min(1, hi);
  const dom = niceDomain(lo, hi, 4, zero);
  if (metric === "rate" && dom.hi > 1) dom.hi = 1;
  const X = (ms) => M.l + ((ms - x0) / (x1 - x0)) * W;
  const Y = (v) => M.t + H - ((v - dom.lo) / (dom.hi - dom.lo)) * H;
  const svg = sv("svg", { viewBox: `0 0 ${width} ${height}`, height, role: "img", "aria-label": label || "Weekly series" });

  // grid + y axis
  for (let v = dom.lo; v <= dom.hi + dom.step / 2; v += dom.step) {
    svg.appendChild(sv("line", { x1: M.l, x2: M.l + W, y1: Y(v), y2: Y(v), stroke: "var(--grid)", "stroke-width": 1 }));
    svg.appendChild(sv("text", { x: M.l - 10, y: Y(v) + 4, "text-anchor": "end", class: "axis-text" }, fmtAxis(v, metric)));
  }
  svg.appendChild(sv("line", { x1: M.l, x2: M.l + W, y1: M.t + H, y2: M.t + H, stroke: "var(--axis)", "stroke-width": 1 }));
  for (const tk of monthTicks(x0, x1, Math.floor(W / 64))) {
    svg.appendChild(sv("text", { x: X(tk.t), y: M.t + H + 18, "text-anchor": "middle", class: "axis-text" }, monthLabel(tk)));
  }

  // drift region
  if (onset) {
    const xa = X(toMs(onset));
    const xb = resolved ? X(toMs(resolved)) : M.l + W;
    svg.appendChild(sv("rect", { x: xa, y: M.t, width: Math.max(0, xb - xa), height: H, fill: sevColor || color, opacity: 0.06 }));
  }

  // area + line
  const pts = points.map((p, i) => [X(p.ms), Y(smooth[i])]);
  const grad = `g${Math.random().toString(36).slice(2, 8)}`;
  const defs = sv("defs", {}, sv("linearGradient", { id: grad, x1: 0, x2: 0, y1: 0, y2: 1 }, sv("stop", { offset: "0%", "stop-color": color, "stop-opacity": 0.16 }), sv("stop", { offset: "100%", "stop-color": color, "stop-opacity": 0 })));
  svg.appendChild(defs);
  const linePath = pts.map((p, i) => `${i ? "L" : "M"}${p[0].toFixed(1)},${p[1].toFixed(1)}`).join("");
  if (zero) svg.appendChild(sv("path", { d: `${linePath}L${pts[pts.length - 1][0].toFixed(1)},${M.t + H}L${pts[0][0].toFixed(1)},${M.t + H}Z`, fill: `url(#${grad})` }));
  for (const p of points) svg.appendChild(sv("circle", { cx: X(p.ms), cy: Y(p.v), r: 2, fill: color, opacity: 0.28 }));
  const line = sv("path", { d: linePath, fill: "none", stroke: color, "stroke-width": 2, "stroke-linejoin": "round", "stroke-linecap": "round" });
  svg.appendChild(line);

  // regime reference lines
  regimes.forEach((g, i) => {
    const xa = X(Math.max(x0, toMs(g.start))), xb = i === regimes.length - 1 ? M.l + W : X(toMs(regimes[i + 1].start));
    svg.appendChild(sv("line", { x1: xa, x2: xb, y1: Y(g.value), y2: Y(g.value), stroke: "var(--ref)", "stroke-width": 1.5, "stroke-dasharray": "6 4", opacity: 0.9 }));
  });
  if (regimes.length) {
    const first = regimes[0], last = regimes[regimes.length - 1];
    const labels = [];
    const close = Math.abs(Y(last.value) - Y(first.value)) < 30;
    if (regimes.length === 1) labels.push({ name: "Level", g: last });
    else if (resolved && close) labels.push({ name: "Back to normal", g: last });
    else {
      labels.push({ name: "Normal", g: first });
      labels.push({ name: resolved ? "Now" : "Since onset", g: last });
    }
    // Clamp into the plot, then keep labels at least 30px apart.
    const lo = M.t + 10, hi = M.t + H - 8;
    labels.forEach((l) => { l.y = Math.min(hi, Math.max(lo, Y(l.g.value))); });
    labels.sort((a, b) => a.y - b.y);
    for (let i = 1; i < labels.length; i++) if (labels[i].y - labels[i - 1].y < 30) labels[i].y = labels[i - 1].y + 30;
    const overflow = labels.length ? labels[labels.length - 1].y - hi : 0;
    if (overflow > 0) labels.forEach((l) => { l.y -= overflow; });
    for (const l of labels) {
      svg.appendChild(sv("text", { x: M.l + W + 10, y: l.y - 2, class: "ref-text" }, l.name));
      svg.appendChild(sv("text", { x: M.l + W + 10, y: l.y + 12, class: "ref-text", style: "fill: var(--ink); font-weight: 600" }, fmtMetric(l.g.value, metric)));
    }
    if (resolved && regimes.length >= 3) {
      const mid = regimes[regimes.length - 2];
      const xm = X(toMs(mid.start));
      svg.appendChild(sv("text", { x: xm - 8, y: Y(mid.value) + 4, "text-anchor": "end", class: "ref-text" }, `${fmtMetric(mid.value, metric)} during`));
    }
  }

  // onset marker
  if (onset) {
    const xo = X(toMs(onset));
    svg.appendChild(sv("line", { x1: xo, x2: xo, y1: M.t - 6, y2: M.t + H, stroke: "var(--ink)", "stroke-width": 1, opacity: 0.55 }));
    const xr = resolved ? X(toMs(resolved)) : null;
    const crowded = xr !== null && xr - xo < 130;
    const anchor = crowded || xo > M.l + W - 90 ? "end" : "start";
    const dx = anchor === "end" ? -8 : 8;
    svg.appendChild(sv("text", { x: xo + dx, y: M.t + 6, "text-anchor": anchor, class: "onset-text" }, `Onset · ${fmtDate(onset, "md")}`));
    if (xr !== null) {
      svg.appendChild(sv("line", { x1: xr, x2: xr, y1: M.t - 6, y2: M.t + H, stroke: "var(--ink)", "stroke-width": 1, opacity: 0.35, "stroke-dasharray": "2 3" }));
      svg.appendChild(sv("text", { x: xr + 8, y: M.t + 6, class: "onset-text", style: "fill: var(--ink-2)" }, `Fixed · ${fmtDate(resolved, "md")}`));
    }
  }

  // hover layer
  const cross = sv("line", { y1: M.t, y2: M.t + H, stroke: "var(--line-3)", "stroke-width": 1, opacity: 0 });
  const dot = sv("circle", { r: 4.5, fill: color, stroke: "var(--surface)", "stroke-width": 2, opacity: 0 });
  svg.appendChild(cross);
  svg.appendChild(dot);
  const tip = el("div", { class: "tooltip", role: "status", "aria-live": "polite" });
  const hit = sv("rect", { x: M.l, y: M.t, width: W, height: H, fill: "transparent", style: "cursor: crosshair" });
  svg.appendChild(hit);
  let cur = -1;
  const show = (i) => {
    if (i < 0 || i >= points.length) return;
    cur = i;
    const p = points[i];
    const cx = X(p.ms), cy = Y(smooth[i]);
    cross.setAttribute("x1", cx); cross.setAttribute("x2", cx); cross.setAttribute("opacity", 1);
    dot.setAttribute("cx", cx); dot.setAttribute("cy", cy); dot.setAttribute("opacity", 1);
    tip.textContent = "";
    const unit = metric === "rate" ? "lines" : metric === "days" ? "claims" : metric === "money" ? "lines" : "paid lines";
    tip.append(
      el("div", { class: "tt-value" }, el("span", { class: "tt-key" }), fmtMetric(p.v, metric)),
      el("div", { class: "tt-label" }, weekly ? `Week of ${fmtDate(p.t)}` : fmtDate(p.t)),
      el("div", { class: "tt-label" }, `${fmtInt(p.n)} ${unit} · trend ${fmtMetric(smooth[i], metric)}`),
    );
    tip.classList.add("show");
    const scale = host.clientWidth / width;
    const left = cx * scale;
    tip.style.left = `${Math.min(host.clientWidth - 170, Math.max(0, left + 14))}px`;
    tip.style.top = `${Math.max(0, cy * scale - 70)}px`;
  };
  const hide = () => { cross.setAttribute("opacity", 0); dot.setAttribute("opacity", 0); tip.classList.remove("show"); };
  const nearest = (evt) => {
    const rect = svg.getBoundingClientRect();
    const mx = ((evt.clientX - rect.left) / rect.width) * width;
    let best = 0, bd = Infinity;
    points.forEach((p, i) => { const dd = Math.abs(X(p.ms) - mx); if (dd < bd) { bd = dd; best = i; } });
    return best;
  };
  hit.addEventListener("pointermove", (e) => show(nearest(e)));
  hit.addEventListener("pointerleave", hide);
  host.tabIndex = 0;
  host.setAttribute("aria-label", `${label || "Chart"}. Use left and right arrow keys to read weekly values.`);
  host.addEventListener("keydown", (e) => {
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
      e.preventDefault();
      show(Math.max(0, Math.min(points.length - 1, (cur < 0 ? points.length - 1 : cur) + (e.key === "ArrowRight" ? 1 : -1))));
    } else if (e.key === "Escape") hide();
  });
  host.addEventListener("blur", hide);
  host.append(svg, tip);

  if (!state.reduceMotion) {
    const len = line.getTotalLength();
    line.style.strokeDasharray = `${len}`;
    line.style.strokeDashoffset = `${len}`;
    line.getBoundingClientRect();
    line.style.transition = "stroke-dashoffset 1.1s cubic-bezier(0.2, 0.7, 0.1, 1)";
    requestAnimationFrame(() => { line.style.strokeDashoffset = "0"; });
  }
}

function sparkline(values, { w = 120, h = 32, color = "var(--series)", fill = true, last = true } = {}) {
  const svg = sv("svg", { class: "spark", width: w, height: h, viewBox: `0 0 ${w} ${h}`, "aria-hidden": "true" });
  if (!values.length) return svg;
  const max = Math.max(...values, 1e-9), min = Math.min(...values, 0);
  const X = (i) => 2 + (i / Math.max(1, values.length - 1)) * (w - 6);
  const Y = (v) => h - 3 - ((v - min) / (max - min || 1)) * (h - 8);
  const d = values.map((v, i) => `${i ? "L" : "M"}${X(i).toFixed(1)},${Y(v).toFixed(1)}`).join("");
  if (fill) svg.appendChild(sv("path", { d: `${d}L${X(values.length - 1)},${h}L${X(0)},${h}Z`, fill: color, opacity: 0.1 }));
  svg.appendChild(sv("path", { d, fill: "none", stroke: color, "stroke-width": 1.6, "stroke-linejoin": "round", "stroke-linecap": "round" }));
  if (last) svg.appendChild(sv("circle", { cx: X(values.length - 1), cy: Y(values[values.length - 1]), r: 3, fill: color, stroke: "var(--surface)", "stroke-width": 1.5 }));
  return svg;
}

function ring(value, color, size = 52) {
  const r = size / 2 - 4, c = 2 * Math.PI * r;
  const svg = sv("svg", { viewBox: `0 0 ${size} ${size}`, "aria-hidden": "true" },
    sv("circle", { cx: size / 2, cy: size / 2, r, fill: "none", stroke: "var(--surface-3)", "stroke-width": 4 }),
    sv("circle", { cx: size / 2, cy: size / 2, r, fill: "none", stroke: color, "stroke-width": 4, "stroke-linecap": "round", "stroke-dasharray": `${(c * value) / 100} ${c}` }),
  );
  return el("div", { class: "ring" }, svg, el("span", { class: "ring-val" }, String(value)));
}

const stabilityColor = (s, p) => (p?.learning ? "var(--ink-3)" : s >= 90 ? "var(--good)" : s >= 70 ? "var(--warning)" : "var(--critical)");
const stabilityBadge = (p, text) =>
  p.learning
    ? el("span", { class: "badge low", title: "Not enough history yet to learn this payer’s normal" }, icon("clock"), "Learning")
    : el("span", { class: `badge ${p.stability >= 90 ? "positive" : p.stability >= 70 ? "medium" : "critical"}` }, icon(p.stability >= 90 ? "checkCircle" : p.stability >= 70 ? "alert" : "octagon"), text || p.state);
// "normal 4.2%", or a note while there is no history to learn from.
const normalText = (p, text) => (p.learning ? "learning its normal" : text);
const trendIf = (p, ...args) => (p.learning ? null : trendNode(...args));
const rolling = (xs, w = 4) => xs.map((_, i) => { const a = xs.slice(Math.max(0, i - w + 1), i + 1); return a.reduce((s, v) => s + v, 0) / a.length; });

/* ============================================================= timeline */

function timeline(host, list) {
  host.textContent = "";
  const r = state.report;
  if (!r.meta.first_date) return;
  const payers = r.payers;
  const width = Math.max(640, host.parentElement.clientWidth - 40 || 900);
  const labelW = width < 760 ? 140 : 190;
  const laneH = 46, top = 10, bottom = 30;
  const height = top + payers.length * laneH + bottom;
  const x0 = toMs(r.meta.first_date) - 7 * DAY, x1 = toMs(r.meta.last_date) + 10 * DAY;
  const W = width - labelW - 24;
  const X = (ms) => labelW + ((ms - x0) / (x1 - x0)) * W;
  const svg = sv("svg", { viewBox: `0 0 ${width} ${height}`, height, width, role: "img", "aria-label": "Timeline of drift onsets by payer", style: `width: ${width}px` });
  for (const tk of monthTicks(x0, x1, Math.floor(W / 56))) {
    svg.appendChild(sv("line", { x1: X(tk.t), x2: X(tk.t), y1: top, y2: height - bottom, stroke: "var(--grid)", "stroke-width": 1 }));
    svg.appendChild(sv("text", { x: X(tk.t), y: height - 10, "text-anchor": "middle", class: "tl-tick" }, monthLabel(tk)));
  }
  payers.forEach((p, i) => {
    const cy = top + i * laneH + laneH / 2;
    svg.appendChild(sv("line", { x1: 0, x2: width, y1: top + (i + 1) * laneH, y2: top + (i + 1) * laneH, stroke: "var(--line)", "stroke-width": 1 }));
    const t = sv("text", { x: 0, y: cy + 4, class: "tl-lane-label" }, p.name);
    svg.appendChild(t);
    svg.appendChild(sv("line", { x1: labelW, x2: labelW + W, y1: cy, y2: cy, stroke: "var(--line)", "stroke-width": 1, "stroke-dasharray": "1 5" }));
  });
  const xt = X(toMs(r.meta.last_date));
  svg.appendChild(sv("line", { x1: xt, x2: xt, y1: top - 4, y2: height - bottom, stroke: "var(--ref)", "stroke-width": 1.5, "stroke-dasharray": "6 4", opacity: 0.7 }));

  const tip = el("div", { class: "tooltip", style: { maxWidth: "320px" } });
  const visible = new Set(list.map((d) => d.id));
  const byLane = new Map();
  for (const d of drifts()) {
    const lane = payers.findIndex((p) => p.id === d.payer_id);
    if (lane < 0) continue;
    if (!byLane.has(lane)) byLane.set(lane, []);
    byLane.get(lane).push(d);
  }
  for (const [lane, ds] of byLane) {
    ds.sort((a, b) => toMs(a.onset) - toMs(b.onset));
    ds.forEach((d, k) => {
      const cy = top + lane * laneH + laneH / 2 + (ds.length > 1 ? (k % 2 ? 7 : -7) : 0);
      const sev = SEV[d.severity] || SEV.low;
      const xa = X(toMs(d.onset));
      const xb = d.resolved_on ? X(toMs(d.resolved_on)) : X(toMs(r.meta.last_date));
      const on = visible.has(d.id);
      const g = sv("g", { opacity: on ? 1 : 0.18, style: "transition: opacity .3s" });
      g.appendChild(sv("rect", { class: "tl-band", x: xa, y: cy - 3, width: Math.max(4, xb - xa), height: 6, rx: 3, fill: sev.color, opacity: d.status === "resolved" ? 0.22 : 0.38 }));
      const sel = d.id === state.selected;
      if (sel) g.appendChild(sv("circle", { cx: xa, cy, r: 11, fill: sev.color, opacity: 0.18 }));
      g.appendChild(sv("circle", { class: `tl-mark${sel ? " is-selected" : ""}`, cx: xa, cy, r: 5.5, fill: sev.color, stroke: "var(--surface)", "stroke-width": 2 }));
      const labelX = xb + 8;
      if (labelX + 110 < labelW + W + 20 && on) g.appendChild(sv("text", { x: labelX, y: cy + 4, class: "tl-label" }, shortTag(d)));
      else if (on && xa - 8 - 110 > labelW) g.appendChild(sv("text", { x: xa - 10, y: cy + 4, class: "tl-label", "text-anchor": "end" }, shortTag(d)));
      const hit = sv("rect", { class: "tl-hit", x: xa - 12, y: cy - 12, width: Math.max(24, xb - xa + 24), height: 24, tabindex: on ? 0 : -1, role: "button", "aria-label": d.headline });
      const showTip = () => {
        tip.textContent = "";
        tip.append(
          el("div", { style: { display: "flex", gap: "8px", alignItems: "center", marginBottom: "6px" } }, badge(d.severity), d.status === "resolved" ? el("span", { class: "badge plain" }, "Resolved") : null),
          el("div", { class: "serif", style: { fontSize: "17px", lineHeight: "1.25", color: "var(--ink)" } }, d.headline),
          el("div", { class: "tt-label", style: { marginTop: "6px" } }, `${moveText(d)} · ${impactText(d)}`),
        );
        tip.classList.add("show");
        const scale = host.clientWidth / width;
        tip.style.left = `${Math.min(host.clientWidth - 330, Math.max(0, xa * scale - 20))}px`;
        tip.style.top = `${cy * scale + 18}px`;
      };
      hit.addEventListener("pointerenter", showTip);
      hit.addEventListener("focus", showTip);
      hit.addEventListener("pointerleave", () => tip.classList.remove("show"));
      hit.addEventListener("blur", () => tip.classList.remove("show"));
      hit.addEventListener("click", () => selectDrift(d.id, true));
      hit.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); selectDrift(d.id, true); } });
      g.appendChild(hit);
      svg.appendChild(g);
    });
  }
  svg.appendChild(sv("text", { x: xt - 6, y: top + 2, "text-anchor": "end", class: "tl-tick" }, `Data through ${fmtDate(r.meta.last_date, "md")}`));
  host.style.position = "relative";
  host.append(svg, tip);
}

/* ============================================================ components */

function badge(sevKey, extra) {
  const s = SEV[sevKey] || SEV.low;
  return el("span", { class: `badge ${sevKey}` }, icon(s.icon), extra || s.label);
}

function headlineNode(d, tag = "h2") {
  const node = el(tag, {});
  for (const p of d.headline_parts) {
    if (p.k === "payer") node.appendChild(el("span", { class: "t-payer" }, p.t));
    else if ((p.k === "code" && p.t !== "claims") || p.k === "carc") node.appendChild(el("span", { class: "token" }, p.t));
    else if (p.k === "date") node.appendChild(el("span", { class: "t-date" }, p.t));
    else if (p.k === "num") node.appendChild(el("span", { class: "t-date" }, p.t));
    else node.appendChild(document.createTextNode(p.t));
  }
  return node;
}

function countUp(node, target, format) {
  if (state.animated || state.reduceMotion) { node.textContent = format(target); return; }
  const t0 = performance.now(), dur = 1100;
  const tick = (t) => {
    const k = Math.min(1, (t - t0) / dur);
    const e = 1 - Math.pow(2, -10 * k);
    node.textContent = format(target * (k >= 1 ? 1 : e));
    if (k < 1) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

/* ============================================================== overview */

let overviewRefs = null;

function overview(route) {
  const r = state.report;
  if (route.drift && driftById(route.drift)) {
    const d = driftById(route.drift);
    state.selected = d.id;
    if (!filtered().some((x) => x.id === d.id)) { state.view = "all"; state.payer = "all"; state.q = ""; }
  }
  const page = el("main", { class: "page", id: "main" });
  if (!r.meta.lines) {
    page.appendChild(emptyState());
    return page;
  }
  const active = drifts().filter(isAttention);
  const payersHit = new Set(active.map((d) => d.payer_id)).size;
  const k = r.kpis;

  // hero
  const h1 = el("h1", {});
  if (!k.baseline && !drifts().length) h1.append("Learning how ", el("em", {}, "your payers pay"), ".");
  else if (payersHit === 0) h1.append("Every payer is behaving ", el("em", {}, "normally"), ".");
  else if (payersHit === 1) h1.append("One payer changed ", el("em", {}, "how it pays you"), ".");
  else h1.append(`${NUMBER_WORDS[payersHit] || payersHit} payers changed `, el("em", {}, "how they pay you"), ".");
  const lede = el(
    "p",
    { class: "lede" },
    k.baseline ? "Payer Drift learned each payer’s normal from " : "Payer Drift has read ",
    el("strong", {}, `${fmtInt(r.meta.remittances)} remittance${r.meta.remittances === 1 ? "" : "s"}`),
    " and ",
    el("strong", {}, `${fmtInt(r.meta.lines)} service line${r.meta.lines === 1 ? "" : "s"}`),
    ` (${fmtDate(r.meta.first_date, "my")} to ${fmtDate(r.meta.last_date, "my")})`,
    k.baseline ? ", then flagged the moment that behavior broke." : ". Add earlier months so it can learn what normal looks like.",
    k.critical ? ` ${NUMBER_WORDS[k.critical] || k.critical} ${k.critical === 1 ? "change is" : "changes are"} critical.` : "",
  );
  const heroValue = el("span", {});
  const contributors = active.filter((d) => d.impact_monthly > 0).sort((a, b) => b.impact_monthly - a.impact_monthly);
  const compTotal = contributors.reduce((a, d) => a + d.impact_monthly, 0);
  const comp = contributors.length
    ? [
        el(
          "div",
          { class: "comp-bar", role: "img", "aria-label": `Monthly risk by drift: ${contributors.map((d) => `${d.payer} ${shortTag(d)} ${fmtMoney(d.impact_monthly)}`).join("; ")}` },
          ...contributors.map((d) => el("i", { style: { flexGrow: String(d.impact_monthly / compTotal), background: (SEV[d.severity] || SEV.low).color }, title: `${d.payer} · ${shortTag(d)} · ${fmtMoney(d.impact_monthly)}/mo` })),
        ),
        el(
          "div",
          { class: "comp-legend" },
          ...contributors.slice(0, 4).map((d) =>
            el(
              "button",
              { type: "button", class: "comp-row", onclick: () => selectDrift(d.id, true) },
              el("i", { class: "sev-dot", style: { background: (SEV[d.severity] || SEV.low).color } }),
              el("span", { class: "comp-name" }, d.payer),
              el("span", { class: "mono faint" }, shortTag(d)),
              el("b", {}, fmtMoney(d.impact_monthly)),
            ),
          ),
        ),
      ]
    : [];
  const hero = el(
    "section",
    { class: "hero" },
    el(
      "div",
      {},
      el("span", { class: "eyebrow" }, el("span", { class: "pulse" }), `Data through ${fmtDate(r.meta.last_date, "long")}`, el("span", { class: "faint" }, "·"), `${r.meta.payers} payer${r.meta.payers === 1 ? "" : "s"} learned`),
      h1,
      lede,
      r.meta.synthetic && (state.mode === "server" || state.engine !== "missing")
        ? el("div", { class: "hero-cta" }, el("a", { class: "btn primary", href: "#/data" }, icon("upload", "i sm"), "Try it with your own data"), el("span", { class: "muted" }, `835s or a CSV · ${state.mode === "server" ? "stays on this computer" : "stays in your browser"}`))
        : null,
    ),
    el(
      "div",
      { class: "card hero-figure" },
      el("div", { class: "label" }, icon("dollar", "i sm"), "Revenue at risk each month"),
      el("div", { class: "value" }, heroValue),
      ...comp,
      el(
        "div",
        { class: "foot" },
        k.ar_delayed > 0 ? el("span", {}, "Plus ", el("b", {}, fmtMoney(k.ar_delayed)), " held up in A/R by slower payment") : el("span", {}, el("b", {}, fmtMoney(r.meta.total_paid)), " paid in period"),
      ),
    ),
  );
  countUp(heroValue, k.monthly_at_risk, (v) => fmtMoney(v, { compact: false }));
  page.appendChild(hero);
  const spanDays = r.meta.first_date && r.meta.last_date ? Math.round((toMs(r.meta.last_date) - toMs(r.meta.first_date)) / 86400000) + 1 : 0;
  if (!r.meta.synthetic && spanDays < 150 && drifts().length) {
    page.appendChild(
      el(
        "div",
        { class: "notice", role: "note" },
        icon("info", "i sm"),
        el("span", {}, el("strong", {}, `Your files cover ${fmtInt(spanDays)} day${spanDays === 1 ? "" : "s"}. `), "Payer Drift learns each payer’s normal from history, so reliable alerts need about 6 months of remittances. ", el("a", { href: "#/data" }, "Add more files"), "."),
      ),
    );
  }

  // KPIs
  const kv = (target, fmt) => { const s = el("span", {}); countUp(s, target, fmt); return s; };
  const denialDelta = (k.denial_rate_recent - k.denial_rate) * 100;
  const sevRow = el(
    "div",
    { class: "sev-breakdown" },
    ...["critical", "high", "medium", "low"].filter((s) => k[s]).map((s) => el("span", {}, el("i", { class: "sev-dot", style: { background: SEV[s].color } }), `${k[s]} ${SEV[s].label.toLowerCase()}`)),
  );
  if (!k.active) sevRow.append(el("span", {}, "All clear"));
  page.appendChild(
    el(
      "section",
      { class: "kpis", "aria-label": "Key figures" },
      el("div", { class: "card kpi" }, el("div", { class: "k-label" }, "Active drifts", icon("activity", "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, kv(k.active, fmtInt))), sevRow),
      el(
        "div",
        { class: "card kpi" },
        el("div", { class: "k-label" }, `Denial rate, last ${r.meta.recent_window_days} days`, icon("ban", "i sm")),
        el("div", { class: "k-row" }, el("div", { class: "k-value" }, kv(k.denial_rate_recent * 100, (v) => `${v.toFixed(1)}%`)), sparkline(k.weekly_denial_rate, { w: 110, h: 34 })),
        k.baseline
          ? el("div", { class: `k-delta${denialDelta > 0 ? " bad" : ""}` }, icon(denialDelta > 0 ? "arrowUp" : "arrowDown", "i xs"), el("b", {}, `${denialDelta > 0 ? "+" : ""}${denialDelta.toFixed(1)} pts`), " vs. learned normal")
          : el("div", { class: "k-delta" }, "No earlier history to compare with yet"),
      ),
      el(
        "div",
        { class: "card kpi" },
        el("div", { class: "k-label" }, "Resolved and improving", icon("checkCircle", "i sm")),
        el("div", { class: "k-row" }, el("div", { class: "k-value" }, kv(k.resolved + k.improvements, fmtInt))),
        el("div", { class: "k-delta" }, `${k.resolved} resolved · ${k.improvements} ${k.improvements === 1 ? "improvement" : "improvements"}`),
      ),
      el(
        "div",
        { class: "card kpi" },
        el("div", { class: "k-label" }, "Payers behaving normally", icon("building", "i sm")),
        el("div", { class: "k-row" }, el("div", { class: "k-value" }, kv(k.stable_payers, fmtInt), el("small", {}, `of ${r.meta.payers}`))),
        el("div", { class: "k-delta" }, `Learned from ${fmtInt(r.meta.claims)} claims`),
      ),
    ),
  );

  const strip = worklistStrip();
  if (strip) page.appendChild(strip);
  const upStrip = underpaidStrip();
  if (upStrip) page.appendChild(upStrip);
  const msStrip = claimsStrip();
  if (msStrip) page.appendChild(msStrip);

  // section header + filters
  const counts = {
    attention: drifts().filter((d) => isAttention(d) && !state.ack[d.id]).length,
    all: drifts().length,
    resolved: drifts().filter((d) => d.status === "resolved").length,
    improvements: drifts().filter((d) => d.direction === "better").length,
  };
  const segBtn = (key, label) =>
    el("button", { type: "button", "aria-pressed": state.view === key ? "true" : "false", onclick: () => { state.view = key; refreshOverview(); } }, label, el("span", { class: "n" }, String(counts[key])));
  const payerSel = el(
    "select",
    { class: "select", "aria-label": "Filter by payer", onchange: (e) => { state.payer = e.target.value; refreshOverview(); } },
    el("option", { value: "all" }, "All payers"),
    ...r.payers.map((p) => el("option", { value: p.id, selected: state.payer === p.id ? "selected" : null }, p.name)),
  );
  const search = el("input", {
    class: "search-input",
    type: "search",
    placeholder: "Filter by payer, code or reason…",
    "aria-label": "Filter drifts",
    value: state.q,
    oninput: (e) => { state.q = e.target.value; refreshOverview(); },
  });
  if (!drifts().length) {
    page.appendChild(noDrifts(spanDays));
    return page;
  }
  page.appendChild(
    el(
      "div",
      { class: "page-head", style: { marginBottom: "16px", marginTop: "8px" } },
      el("div", {}, el("h2", { class: "section-title" }, "Drifts ", el("em", {}, "and what changed"))),
    ),
  );
  page.appendChild(
    el(
      "div",
      { class: "toolbar", role: "group", "aria-label": "Filters" },
      el("div", { class: "seg" }, segBtn("attention", "Needs attention"), segBtn("all", "All"), segBtn("resolved", "Resolved"), segBtn("improvements", "Improvements")),
      payerSel,
      el("div", { class: "search-wrap" }, icon("search", "i sm"), search),
    ),
  );

  // timeline
  const tlHost = el("div", { class: "timeline" });
  page.appendChild(
    el(
      "section",
      { class: "card timeline-card" },
      el(
        "div",
        { class: "card-head" },
        el("div", {}, el("h3", { class: "card-title" }, "Drift timeline"), el("p", { class: "card-sub" }, "Each mark is an onset; the bar runs until the payer reverted or to today.")),
        el("div", { class: "legend" }, ...["critical", "high", "medium", "low", "positive"].map((s) => el("span", {}, el("i", { class: "sev-dot", style: { background: SEV[s].color } }), SEV[s].label))),
      ),
      el("div", { class: "timeline-wrap" }, tlHost),
    ),
  );

  // workbench
  const feed = el("div", { class: "feed", role: "listbox", "aria-label": "Detected drifts" });
  const detailHost = el("div", {});
  page.appendChild(el("section", { class: "workbench" }, feed, detailHost));
  overviewRefs = { feed, detailHost, tlHost, search, segs: page.querySelector(".seg") };
  requestAnimationFrame(() => refreshOverview(true));
  return page;
}

function refreshOverview(first) {
  if (!overviewRefs) return;
  const list = filtered();
  if (!list.some((d) => d.id === state.selected)) state.selected = list[0]?.id ?? null;
  // segmented control state
  overviewRefs.segs.querySelectorAll("button").forEach((b, i) => {
    const key = ["attention", "all", "resolved", "improvements"][i];
    b.setAttribute("aria-pressed", state.view === key ? "true" : "false");
  });
  renderFeed(list, first);
  timeline(overviewRefs.tlHost, list);
  renderDetail(first);
}

function renderFeed(list, first) {
  const { feed } = overviewRefs;
  feed.textContent = "";
  if (!list.length) {
    feed.appendChild(
      el("div", { class: "card feed-empty" }, icon("checkCircle"), el("p", {}, state.view === "attention" ? "Nothing needs attention with these filters." : "No drifts match these filters."), el("button", { class: "btn", type: "button", onclick: () => { state.view = "all"; state.payer = "all"; state.q = ""; overviewRefs.search.value = ""; refreshOverview(); } }, "Show all drifts")),
    );
    return;
  }
  list.forEach((d, i) => {
    const sev = SEV[d.severity] || SEV.low;
    const max = Math.max(d.before.value, d.after.value) || 1;
    const bar = d.metric === "rate"
      ? el("span", { class: "mini-bar", "aria-hidden": "true" }, el("i", { class: "base", style: { width: `${(d.before.value / max) * 100}%` } }), el("i", { style: { width: `${(d.after.value / max) * 100}%`, background: sev.color, opacity: 0.85, left: 0 } }))
      : null;
    const item = el(
      "button",
      {
        type: "button",
        class: `drift-item${state.ack[d.id] ? " is-ack" : ""}${d.status === "resolved" ? " is-resolved" : ""}`,
        role: "option",
        "aria-selected": d.id === state.selected ? "true" : "false",
        style: { animationDelay: first ? `${Math.min(i, 8) * 45}ms` : "0ms" },
        onclick: () => selectDrift(d.id),
      },
      el("span", { class: "rail", style: { background: sev.color, opacity: d.status === "resolved" ? 0.45 : 1 } }),
      el(
        "div",
        { class: "meta" },
        badge(d.severity),
        el("span", {}, d.kind_label),
        el("span", { class: "sep" }),
        el("span", {}, d.status === "resolved" ? `Resolved ${fmtDate(d.resolved_on, "md")}` : `Since ${fmtDate(d.onset, "md")}`),
        state.ack[d.id] ? el("span", { class: "badge ack", style: { marginLeft: "auto" } }, icon("check"), "Acknowledged") : null,
      ),
      el("h3", {}, d.headline),
      el("div", { class: "foot" }, el("span", { class: "move" }, bar, el("b", {}, moveText(d))), el("span", { class: `impact${d.direction === "better" ? " good" : ""}` }, impactText(d))),
    );
    feed.appendChild(item);
  });
}

function selectDrift(id, scroll) {
  state.selected = id;
  if (location.hash !== `#/drift/${encodeURIComponent(id)}`) history.replaceState(null, "", `#/drift/${encodeURIComponent(id)}`);
  if (!overviewRefs || !document.body.contains(overviewRefs.feed)) { render(); return; }
  if (!filtered().some((d) => d.id === id)) { state.view = "all"; state.payer = "all"; state.q = ""; overviewRefs.search.value = ""; }
  overviewRefs.feed.querySelectorAll(".drift-item").forEach((n) => n.setAttribute("aria-selected", "false"));
  const list = filtered();
  renderFeed(list, false);
  timeline(overviewRefs.tlHost, list);
  renderDetail(false);
  if (scroll || window.innerWidth < 1020) overviewRefs.detailHost.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
}

function renderDetail(first) {
  const { detailHost } = overviewRefs;
  detailHost.textContent = "";
  const d = driftById(state.selected);
  if (!d) {
    detailHost.appendChild(
      el("div", { class: "card detail", style: { display: "grid", placeItems: "center", textAlign: "center" } },
        el("div", {}, el("div", { class: "brand-mark", style: { width: "56px", height: "56px", margin: "0 auto 18px", borderRadius: "16px" } }, logoMark()), el("h2", { style: { margin: "0 0 8px" } }, "Nothing selected"), el("p", { class: "summary", style: { margin: "0 auto" } }, "Pick a drift from the list, or widen the filters.")),
      ),
    );
    return;
  }
  const sev = SEV[d.severity] || SEV.low;
  const unitWord = d.metric === "days" ? "claims" : d.metric === "amount" ? "paid lines" : "lines";
  const acked = !!state.ack[d.id];
  const ackBtn = el("button", { class: `btn${acked ? " on" : ""}`, type: "button", "aria-pressed": acked ? "true" : "false", onclick: () => toggleAck(d.id) }, icon("check", "i sm"), acked ? "Acknowledged" : "Acknowledge");
  const card = el("article", { class: `card detail${first ? "" : " swap"}`, "aria-live": "polite" });
  card.appendChild(
    el(
      "div",
      { class: "detail-top" },
      el(
        "div",
        { class: "left" },
        badge(d.severity),
        el("span", { class: "badge plain" }, icon(KIND_ICON[d.kind] || "activity"), d.kind_label),
        el("span", { class: "badge plain" }, icon(d.status === "resolved" ? "checkCircle" : "clock"), d.status === "resolved" ? `Resolved ${fmtDate(d.resolved_on)}` : `Active since ${fmtDate(d.onset)}`),
      ),
      el(
        "div",
        { class: "actions" },
        ackBtn,
        el("button", { class: "btn", type: "button", onclick: () => copyBrief(d), title: "Copy a plain-text brief" }, icon("copy", "i sm"), "Copy brief"),
        d.examples.length ? el("button", { class: "btn", type: "button", onclick: () => exportCsv(d), title: "Download affected claims as CSV" }, icon("download", "i sm"), "CSV") : null,
      ),
    ),
  );
  card.appendChild(headlineNode(d, "h2"));
  card.appendChild(el("p", { class: "summary" }, d.summary));

  // stats
  const changeVal = d.metric === "rate"
    ? `${d.delta > 0 ? "+" : "−"}${Math.abs(d.delta * 100).toFixed(1)} pts`
    : d.metric === "amount"
      ? `${d.delta_rel > 0 ? "+" : "−"}${Math.abs(d.delta_rel * 100).toFixed(1)}%`
      : `${d.delta > 0 ? "+" : "−"}${Math.round(Math.abs(d.delta))} days`;
  const changeSub = d.metric === "rate"
    ? d.before.value > 0 ? `${(d.after.value / d.before.value).toFixed(d.after.value / d.before.value >= 10 ? 0 : 1)}× the normal rate` : "Never seen before"
    : d.metric === "amount" ? `${fmtMoney(d.delta, { cents: true })} per unit` : `${d.delta_rel > 0 ? "+" : ""}${Math.round(d.delta_rel * 100)}% longer cycle`;
  const impactVal = d.metric === "days" ? fmtMoney(Math.abs(d.impact_total)) : d.status === "resolved" ? fmtMoney(Math.abs(d.impact_total)) : fmtMoney(Math.abs(d.impact_monthly));
  const impactSub = d.metric === "days" ? "extra held in A/R" : d.direction === "better" ? "per month recovered" : d.status === "resolved" ? "lost during the episode" : d.metric === "amount" ? "per month underpaid" : "per month at risk";
  const stat = (label, value, sub) => el("div", { class: "stat" }, el("div", { class: "s-label" }, label), el("div", { class: "s-value" }, value), el("div", { class: "s-sub" }, sub));
  card.appendChild(
    el(
      "div",
      { class: "stats" },
      stat("Learned normal", fmtMetric(d.before.value, d.metric), `${fmtInt(d.before.n)} ${unitWord} · ${fmtDate(d.before.start, "my")}–${fmtDate(d.before.end, "my")}`),
      stat(d.status === "resolved" ? "During drift" : "Since onset", fmtMetric(d.after.value, d.metric), `${fmtInt(d.after.n)} ${unitWord} · from ${fmtDate(d.onset, "md")}`),
      stat("Change", changeVal, changeSub),
      stat("Impact", impactVal, impactSub),
    ),
  );

  // chart
  const chartTitle = d.metric === "rate" ? `Weekly share of ${d.code === "ALL" ? "all" : d.code} lines with ${d.carc}` : d.metric === "amount" ? `Weekly average allowed per unit · ${d.code}` : "Weekly median days from service to payment";
  const chartHost = el("div", { class: "chart" });
  const toggle = el(
    "div",
    { class: "toggle", role: "group", "aria-label": "Chart or table" },
    el("button", { type: "button", "aria-pressed": state.chartMode === "chart" ? "true" : "false", onclick: () => { state.chartMode = "chart"; renderDetail(true); } }, "Chart"),
    el("button", { type: "button", "aria-pressed": state.chartMode === "table" ? "true" : "false", onclick: () => { state.chartMode = "table"; renderDetail(true); } }, "Table"),
  );
  card.appendChild(
    el(
      "div",
      { class: "chart-card", style: { marginTop: "0" } },
      el("div", { class: "chart-head" }, el("div", {}, el("h4", {}, chartTitle), el("div", { class: "sub" }, "Line: 5-week trend within each regime · dots: weekly values · dashed: learned levels")), toggle),
      chartHost,
    ),
  );

  // why / what
  const why = el("div", { class: "panel" }, el("h5", {}, icon("bulb", "i sm"), "Why this matters"), el("p", {}, d.explanation));
  if (d.insights.length) why.appendChild(el("ul", { class: "insights" }, ...d.insights.map((t) => el("li", {}, icon("sparkle", "i sm"), el("span", {}, t)))));
  if (d.affected_codes.length) {
    why.appendChild(el("p", { style: { margin: "14px 0 6px", fontSize: "12px", color: "var(--ink-2)" } }, "Affected procedure codes"));
    why.appendChild(el("div", { class: "affected" }, ...d.affected_codes.map((c) => el("span", { class: "token", title: `${c.label}: ${fmtPct(c.before)} → ${fmtPct(c.after)}` }, c.code))));
  }
  const what = el("div", { class: "panel" }, el("h5", {}, icon("checkCircle", "i sm"), "What to do"), el("ol", { class: "steps" }, ...d.playbook.map((s) => el("li", {}, el("span", {}, s)))));
  card.appendChild(el("div", { class: "cols" }, why, what));
  const ruleLink = driftRuleLink(d);
  if (ruleLink) card.appendChild(ruleLink);
  const wlLink = driftWorklistLink(d);
  if (wlLink) card.appendChild(wlLink);
  const upLink = driftUnderpaidLink(d);
  if (upLink) card.appendChild(upLink);
  const msLink = driftClaimsLink(d);
  if (msLink) card.appendChild(msLink);

  // evidence
  if (d.examples.length) {
    const isDays = d.metric === "days";
    const head = ["Claim", "Payer claim #", "Service", "Paid on", ...(isDays ? [] : ["Code"]), "Billed", "Paid", "Detail"];
    const table = el(
      "table",
      { class: "data-table" },
      el("thead", {}, el("tr", {}, ...head.map((h) => el("th", { class: ["Billed", "Paid"].includes(h) ? "num" : null }, h)))),
      el(
        "tbody",
        {},
        ...d.examples.map((x) =>
          el(
            "tr",
            {},
            el("td", { class: "mono" }, x.pcn),
            el("td", { class: "mono faint" }, x.payer_claim_id),
            el("td", {}, fmtDate(x.dos, "md")),
            el("td", {}, fmtDate(x.remit, "md")),
            isDays ? null : el("td", { class: "mono" }, x.code + (x.modifiers ? `:${x.modifiers}` : "")),
            el("td", { class: "num" }, fmtMoney(x.billed, { cents: true })),
            el("td", { class: "num" }, fmtMoney(x.paid, { cents: true })),
            el("td", { class: "mono wrap", style: { fontSize: "11.5px" } }, x.detail + (x.remarks.length ? ` · ${x.remarks.join(", ")}` : "")),
          ),
        ),
      ),
    );
    card.appendChild(
      el("div", { class: "panel evidence" }, el("h5", {}, icon("file", "i sm"), "Evidence · most recent affected claims"), el("div", { class: "table-scroll", style: { maxHeight: "none" } }, table)),
    );
  }
  const pText = d.p_value < 1e-12 ? "p < 10⁻¹²" : d.p_value < 0.0001 ? `p = ${d.p_value.toExponential(1)}` : `p = ${d.p_value.toFixed(4)}`;
  card.appendChild(
    el("div", { class: "method" }, icon("flask", "i sm"), el("div", {}, el("strong", { style: { color: "var(--ink)", fontWeight: 560 } }, "How this was detected. "), d.method, ` ${pText} after correcting for every candidate onset date.`)),
  );
  detailHost.appendChild(card);

  if (state.chartMode === "table") {
    chartHost.appendChild(
      el(
        "div",
        { class: "table-scroll" },
        el(
          "table",
          { class: "data-table" },
          el("thead", {}, el("tr", {}, el("th", {}, "Week of"), el("th", { class: "num" }, "Value"), el("th", { class: "num" }, d.metric === "days" ? "Claims" : "Lines"))),
          el("tbody", {}, ...d.series.slice().reverse().map((p) => el("tr", {}, el("td", {}, fmtDate(p.t)), el("td", { class: "num" }, fmtMetric(p.v, d.metric)), el("td", { class: "num" }, fmtInt(p.n))))),
        ),
      ),
    );
  } else {
    requestAnimationFrame(() =>
      lineChart(chartHost, {
        points: d.series,
        metric: d.metric,
        regimes: d.regimes,
        onset: d.onset,
        resolved: d.resolved_on,
        sevColor: sev.color,
        label: chartTitle,
      }),
    );
  }
}

function toggleAck(id) {
  if (state.ack[id]) delete state.ack[id];
  else state.ack[id] = new Date().toISOString();
  store.set("pd.ack", state.ack);
  toast(state.ack[id] ? "Acknowledged. It stays in All." : "Moved back to Needs attention");
  const nav = document.querySelector(".nav a .count");
  const n = drifts().filter((d) => isAttention(d) && !state.ack[d.id]).length;
  if (nav) nav.textContent = String(n);
  refreshOverview();
}

function briefText(d) {
  const lines = [
    d.headline,
    "",
    d.summary,
    `Learned normal: ${fmtMetric(d.before.value, d.metric)} (${fmtInt(d.before.n)}) · Since onset: ${fmtMetric(d.after.value, d.metric)} (${fmtInt(d.after.n)})`,
    `Impact: ${d.impact_label}`,
    "",
    "Why:",
    ...d.insights.map((t) => `- ${t}`),
    "",
    "Next steps:",
    ...d.playbook.map((t, i) => `${i + 1}. ${t}`),
    "",
    `Detected by Payer Drift: ${d.method}`,
  ];
  return lines.join("\n");
}

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    const ta = el("textarea", { style: { position: "fixed", opacity: "0" } });
    ta.value = text;
    document.body.appendChild(ta);
    ta.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch { ok = false; }
    ta.remove();
    return ok;
  }
}

async function copyBrief(d) {
  toast((await copyText(briefText(d))) ? "Brief copied to clipboard" : "Copy was blocked by the browser");
}

function exportCsv(d) {
  const esc = (v) => `"${String(v ?? "").replace(/"/g, '""')}"`;
  const rows = [["claim", "payer_claim_id", "date_of_service", "paid_on", "code", "modifiers", "billed", "paid", "detail", "remarks"]];
  for (const x of d.examples) rows.push([x.pcn, x.payer_claim_id, x.dos, x.remit, x.code, x.modifiers, x.billed.toFixed(2), x.paid.toFixed(2), x.detail, x.remarks.join(" ")]);
  const blob = new Blob([rows.map((r) => r.map(esc).join(",")).join("\n")], { type: "text/csv" });
  const a = el("a", { href: URL.createObjectURL(blob), download: `${d.id}.csv` });
  document.body.appendChild(a);
  a.click();
  a.remove();
  toast("CSV of affected claims downloaded");
}

function noDrifts(spanDays) {
  const short = spanDays < 150;
  return el(
    "section",
    { class: "card no-drifts" },
    el("div", { class: "nd-icon" }, icon(short ? "clock" : "checkCircle")),
    el("h2", {}, short ? "Still learning what’s normal" : "No changes found"),
    el(
      "p",
      {},
      short
        ? `These files cover ${fmtInt(spanDays)} day${spanDays === 1 ? "" : "s"}. Payer Drift compares each payer with its own history, so it needs a few months of remittances before it can say what changed. Add earlier files and it will learn from all of them together.`
        : "Every payer is adjudicating, pricing and paying the way it has all along. Payer Drift will name the payer, code and date as soon as that changes.",
    ),
    el("div", { class: "btn-row" }, el("a", { class: "btn primary", href: "#/data" }, icon("upload", "i sm"), short ? "Add more files" : "Add newer files"), el("a", { class: "btn", href: "#/payers" }, icon("grid", "i sm"), "See what was learned")),
  );
}

function emptyState() {
  return el(
    "div",
    { class: "card empty-state" },
    el("div", { class: "brand-mark", style: { width: "64px", height: "64px", margin: "0 auto", borderRadius: "18px" } }, logoMark()),
    el("h2", {}, "Feed me some 835s"),
    el("p", {}, "Payer Drift learns from remittance files. Drop 835/ERA files on the Data page, or start the server with --data pointing at a folder of them."),
    el("a", { class: "btn primary", href: "#/data" }, icon("upload", "i sm"), "Add remittance files"),
  );
}

/* ================================================================ payers */

function trendNode(normal, recent, { fmt, upIsBad = true, threshold = 0 }) {
  const diff = recent - normal;
  if (Math.abs(diff) <= threshold) return el("span", { class: "trend" }, "steady");
  const up = diff > 0;
  const bad = up === upIsBad;
  return el("span", { class: "trend", title: bad ? "Worse than normal" : "Better than normal" }, icon(up ? "arrowUp" : "arrowDown", "i xs"), el("span", { style: { color: bad ? "var(--ink)" : "var(--ink-2)" } }, fmt(Math.abs(diff))));
}

function payersPage() {
  const r = state.report;
  const page = el("main", { class: "page" });
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el("div", {}, el("span", { class: "eyebrow" }, icon("grid", "i xs"), "Learned behavior"), el("h1", {}, "Every payer has a ", el("em", {}, "fingerprint"), "."), el("p", {}, `How each payer normally adjudicates, prices and pays, learned from ${fmtInt(r.meta.lines)} service lines. Recent figures cover the last ${r.meta.recent_window_days} days.`)),
    ),
  );
  const grid = el("div", { class: "payer-grid" });
  r.payers.forEach((p, i) => {
    const mine = drifts().filter((d) => p.drift_ids.includes(d.id));
    const activeWorse = mine.filter(isAttention);
    const card = el(
      "article",
      { class: "card payer-card", tabindex: 0, role: "link", "aria-label": `${p.name}: ${p.state}`, style: { animationDelay: `${i * 50}ms` }, onclick: () => go(`#/payer/${encodeURIComponent(p.id)}`), onkeydown: (e) => { if (e.key === "Enter") go(`#/payer/${encodeURIComponent(p.id)}`); } },
      el(
        "div",
        { class: "pc-top" },
        el("div", {}, el("h3", {}, p.name), el("div", { class: "pid" }, el("span", { class: "mono" }, p.id), el("span", {}, `${fmtInt(p.claims)} claims`), el("span", {}, `${fmtPct(p.share_of_paid, 0)} of paid`))),
        el("div", { style: { display: "flex", alignItems: "center", gap: "10px" } }, stabilityBadge(p), ring(p.stability, stabilityColor(p.stability, p))),
      ),
      el(
        "div",
        { class: "norms" },
        el("div", { class: "norm" }, el("div", { class: "n-label" }, "Denial rate"), el("div", { class: "n-value" }, fmtPct(p.denial_recent), trendIf(p, p.denial_normal, p.denial_recent, { fmt: (v) => `${(v * 100).toFixed(1)} pts`, threshold: 0.005 })), el("div", { class: "n-value" }, el("span", { class: "was" }, normalText(p, `normal ${fmtPct(p.denial_normal)}`)))),
        el("div", { class: "norm" }, el("div", { class: "n-label" }, "Days to pay (median)"), el("div", { class: "n-value" }, `${Math.round(p.days_recent)}d`, trendIf(p, p.days_normal, p.days_recent, { fmt: (v) => `${Math.round(v)}d`, threshold: 2 })), el("div", { class: "n-value" }, el("span", { class: "was" }, normalText(p, `normal ${Math.round(p.days_normal)} days`)))),
        el("div", { class: "norm" }, el("div", { class: "n-label" }, "Paid to billed"), el("div", { class: "n-value" }, fmtPct(p.paid_to_billed))),
        el("div", { class: "norm" }, el("div", { class: "n-label" }, "Payment rhythm"), el("div", { class: "n-value", style: { fontSize: "15px" } }, p.cadence), el("div", { class: "n-value" }, el("span", { class: "was" }, p.method))),
      ),
      el(
        "div",
        { class: "pc-foot" },
        el("div", {}, el("div", { class: "pc-spark-label" }, "Denial rate, 52 weeks (4-week average)"), sparkline(rolling(p.weekly.map((w) => w.denial)), { w: 170, h: 34, color: "var(--series)" })),
        el("div", { class: "pc-drifts" }, activeWorse.length ? activeWorse.slice(0, 3).map((d) => badge(d.severity, shortTag(d))) : mine.length ? mine.slice(0, 2).map((d) => badge(d.severity, d.status === "resolved" ? "Resolved" : shortTag(d))) : el("span", { class: "badge plain" }, icon("check"), "No drifts")),
      ),
    );
    grid.appendChild(card);
  });
  page.appendChild(grid);
  return page;
}

function payerPage(id) {
  const p = payerById(id);
  const page = el("main", { class: "page" });
  if (!p) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "Payer not found"), el("a", { class: "btn", href: "#/payers" }, "Back to payers")));
    return page;
  }
  const mine = drifts().filter((d) => p.drift_ids.includes(d.id));
  page.appendChild(el("a", { class: "back", href: "#/payers" }, icon("left", "i sm"), "All payers"));
  page.appendChild(
    el(
      "div",
      { class: "profile-head" },
      el("div", {}, el("span", { class: "eyebrow" }, el("span", { class: "mono" }, p.id), el("span", { class: "faint" }, "·"), `${fmtInt(p.remits)} remittances · ${fmtDate(p.first_seen, "my")} → ${fmtDate(p.last_seen, "my")}`), el("h1", { class: "section-title", style: { fontSize: "clamp(40px, 4.6vw, 60px)", margin: "14px 0 0" } }, p.name)),
      el("div", { class: "profile-score" }, stabilityBadge(p, `${p.state} · stability ${p.stability}`), ring(p.stability, stabilityColor(p.stability, p), 60)),
    ),
  );
  const tile = (label, value, sub, ic) => el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value", style: { fontSize: "28px" } }, value)), el("div", { class: "k-delta" }, sub));
  page.appendChild(
    el(
      "section",
      { class: "profile-norms" },
      tile("Denial rate, recent", fmtPct(p.denial_recent), el("span", {}, normalText(p, `normal ${fmtPct(p.denial_normal)} `), trendIf(p, p.denial_normal, p.denial_recent, { fmt: (v) => `${(v * 100).toFixed(1)} pts`, threshold: 0.005 })), "ban"),
      tile("Days to pay, recent", `${Math.round(p.days_recent)} days`, el("span", {}, normalText(p, `normal ${Math.round(p.days_normal)} days `), trendIf(p, p.days_normal, p.days_recent, { fmt: (v) => `${Math.round(v)}d`, threshold: 2 })), "clock"),
      tile("Paid to billed", fmtPct(p.paid_to_billed), `${fmtMoney(p.paid)} of ${fmtMoney(p.billed)}`, "dollar"),
      tile("Payment rhythm", p.cadence.length > 16 ? el("span", { style: { fontSize: "19px", lineHeight: "1.25", display: "block" } }, p.cadence) : p.cadence, p.method, "activity"),
      tile("Volume", fmtInt(p.lines), `${fmtInt(p.claims)} claims · ${fmtPct(p.share_of_paid, 0)} of paid`, "database"),
    ),
  );

  // per-code table
  const arrow = (a, b, threshold) => (Math.abs(b - a) > threshold ? el("span", { class: "trend", title: b > a ? "Above normal" : "Below normal" }, icon(b > a ? "arrowUp" : "arrowDown", "i xs")) : null);
  const rows = p.codes.map((c) =>
    el(
      "tr",
      { class: c.drifting ? "is-drifting" : "" },
      el("td", {}, el("div", { class: "code-cell" }, el("span", { class: "token", style: { fontSize: "12px" } }, c.code), el("span", { class: "code-label", title: c.label }, c.label || ""))),
      el("td", { class: "num" }, fmtInt(c.lines)),
      el("td", { class: "num muted" }, p.learning ? "—" : fmtPct(c.denial_normal)),
      el("td", { class: "num" }, el("span", { class: "num-trend" }, arrow(c.denial_normal, c.denial_recent, 0.02), fmtPct(c.denial_recent))),
      el("td", { class: "num muted" }, c.allowed_normal ? fmtMoney(c.allowed_normal, { cents: true }) : "—"),
      el("td", { class: "num" }, c.allowed_recent ? el("span", { class: "num-trend" }, arrow(c.allowed_normal || 0, c.allowed_recent, (c.allowed_normal || 0) * 0.04), fmtMoney(c.allowed_recent, { cents: true })) : "—"),
      el("td", {}, sparkline(c.weekly_denial, { w: 84, h: 24, fill: false, last: true })),
      el("td", {}, c.drifting ? el("span", { class: "code-row-flag" }, icon("alert", "i xs"), "Drifting") : el("span", { class: "faint" }, "Normal")),
    ),
  );
  const codeCard = el(
    "section",
    { class: "card" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Learned normal by procedure"), el("p", { class: "card-sub" }, `Normal is learned from history before any active drift; recent is the last ${state.report.meta.recent_window_days} days.`))),
    el(
      "div",
      { style: { padding: "12px 14px 14px", overflowX: "auto" } },
      el(
        "table",
        { class: "data-table" },
        el(
          "thead",
          {},
          el("tr", { class: "group-row" }, el("th", { rowspan: 2 }, "Procedure"), el("th", { class: "num", rowspan: 2 }, "Lines"), el("th", { class: "group", colspan: 2 }, "Denial rate"), el("th", { class: "group", colspan: 2 }, "Allowed per unit"), el("th", { rowspan: 2 }, "Denials, 52 wks"), el("th", { rowspan: 2 }, "State")),
          el("tr", {}, el("th", { class: "num" }, "Normal"), el("th", { class: "num" }, "Recent"), el("th", { class: "num" }, "Normal"), el("th", { class: "num" }, "Recent")),
        ),
        el("tbody", {}, ...rows),
      ),
    ),
  );
  const paidHost = el("div", { class: "chart" });
  const paidCard = el(
    "section",
    { class: "card", style: { marginTop: "18px" } },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Weekly payments, 52 weeks"), el("p", { class: "card-sub" }, "Sum of line payments by remittance week."))),
    el("div", { style: { padding: "8px 18px 12px" } }, paidHost),
  );
  const reasons = el(
    "section",
    { class: "card" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Adjustment reasons"), el("p", { class: "card-sub" }, "Share of lines carrying each non-routine reason code.")), el("div", { class: "legend" }, el("span", {}, el("i", { class: "sev-dot", style: { background: "var(--ink-3)" } }), "Normal"), el("span", {}, el("i", { class: "sev-dot", style: { background: "var(--series)" } }), "Recent"))),
    el(
      "div",
      { class: "reason-list" },
      ...p.top_carcs.map((c) => {
        const max = Math.max(...p.top_carcs.map((x) => Math.max(x.normal, x.recent)), 0.001);
        return el(
          "div",
          { class: "reason" },
          el("div", { class: "r-top" }, el("span", { class: "token" }, c.carc), el("span", { class: "tnum" }, el("span", { class: "faint" }, `${fmtPct(c.normal)} → `), el("b", { style: { fontWeight: 560 } }, fmtPct(c.recent)))),
          el("div", { class: "pair-bars", "aria-hidden": "true" }, el("div", { class: "pb" }, el("i", { style: { width: `${(c.normal / max) * 100}%`, background: "var(--ink-3)" } })), el("div", { class: "pb" }, el("i", { style: { width: `${(c.recent / max) * 100}%`, background: "var(--series)" } }))),
          el("div", { class: "r-label" }, c.label),
        );
      }),
    ),
  );
  const driftCard = el(
    "section",
    { class: "card", style: { marginTop: "18px" } },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Detected drifts"), el("p", { class: "card-sub" }, mine.length ? `${mine.length} change${mine.length === 1 ? "" : "s"} found for this payer` : "No changes found. This payer behaves like its own history."))),
    el(
      "div",
      { class: "mini-drifts" },
      ...mine.map((d) => el("button", { type: "button", class: "mini-drift", onclick: () => go(`#/drift/${encodeURIComponent(d.id)}`) }, el("span", { style: { marginTop: "2px" } }, badge(d.severity)), el("span", {}, el("div", { class: "t" }, d.headline), el("div", { class: "faint", style: { fontSize: "12px", marginTop: "4px" } }, `${moveText(d)} · ${impactText(d)}`)))),
    ),
  );
  page.appendChild(el("div", { class: "profile-grid" }, el("div", {}, codeCard, paidCard), el("div", {}, reasons, driftCard, payerRulesCard(p), payerUnderpaidCard(p), payerClaimsCard(p))));
  requestAnimationFrame(() => lineChart(paidHost, { points: p.weekly.map((w) => ({ t: w.t, v: w.paid, n: w.lines })), metric: "money", height: 220, label: "Weekly payments" }));
  return page;
}

/* ================================================================== data */

function dataPage() {
  const r = state.report;
  const page = el("main", { class: "page" });
  const server = state.mode === "server";
  const canRead = server || state.engine !== "missing";
  const own = !r.meta.synthetic;
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("database", "i xs"), own ? "Your data" : "Use your own data"),
        el("h1", {}, "Bring your own ", el("em", {}, "remittances"), "."),
        el("p", {}, "Drop 835 files, or a CSV exported from your billing system in the template below. Payer Drift learns each payer’s normal and shows you what changed."),
        el("p", { class: "source-line" }, own ? icon("checkCircle", "i xs") : icon("info", "i xs"), own ? `Now showing ${r.meta.source}: ${fmtInt(r.meta.lines)} service lines from ${fmtInt(r.meta.payers)} payers.` : `Now showing the synthetic demo practice (${fmtInt(r.meta.lines)} service lines, fictional payers).`),
      ),
      own && (server || state.local) ? el("button", { class: "btn", type: "button", onclick: restoreDemo }, icon("rotate", "i sm"), "Back to the demo") : null,
    ),
  );

  // Intake: drop zone and the two accepted formats.
  const progress = el("i", {});
  const status = el("p", { class: "dz-status", "aria-live": "polite" }, canRead ? "835, ERA, EDI, TXT or CSV, your fee schedule, the 837s you sent and their 999s and 277CAs · as many files as you like" : "This copy of the dashboard can’t read files where it’s open now.");
  const ui = { status, progress, dz: null };
  const pick = (folder) => {
    const input = el("input", { type: "file", multiple: true, style: { display: "none" }, onchange: (e) => { addFiles([...e.target.files], ui, folder); input.remove(); } });
    if (folder) input.setAttribute("webkitdirectory", "");
    else input.setAttribute("accept", ".835,.837,.999,.277,.ack,.edi,.era,.txt,.x12,.dat,.clm,.csv,.tsv,text/csv,text/plain");
    document.body.appendChild(input);
    input.click();
  };
  const dz = el(
    "div",
    {
      class: `dropzone big${canRead ? "" : " disabled"}`,
      ondragover: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.add("over"); },
      ondragleave: () => dz.classList.remove("over"),
      ondrop: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.remove("over"); dropped(e.dataTransfer).then((files) => addFiles(files, ui, false)); },
    },
    el("div", { class: "dz-icon" }, icon("upload")),
    el("h4", {}, canRead ? "Drop remittance files here" : "Reading files needs the live dashboard"),
    status,
    canRead
      ? el("div", { class: "btn-row" }, el("button", { class: "btn primary", type: "button", onclick: () => pick(false) }, icon("file", "i sm"), "Choose files"), el("button", { class: "btn", type: "button", onclick: () => pick(true) }, icon("folder", "i sm"), "Choose a folder"))
      : el("p", { class: "muted" }, "Open the ", el("a", { href: LIVE_DEMO_URL, target: "_blank", rel: "noopener" }, "live demo"), ", or run ", el("code", {}, "payer-drift serve"), " on your computer."),
    el("div", { class: "progress" }, progress),
  );
  ui.dz = dz;
  const privacy = el(
    "div",
    { class: "privacy-note" },
    icon("lock", "i sm"),
    el("span", {}, el("strong", {}, server ? "Stays on this computer. " : "Stays in your browser. "), server ? "Files go only to the payer-drift program running on this machine. Nothing is stored or sent anywhere else." : "Files are read by Payer Drift’s engine running inside this tab (Rust compiled to WebAssembly). Nothing is uploaded, stored or sent."),
  );
  const tile = (ic, title, body, ...extra) => el("div", { class: "format" }, el("div", { class: "format-icon" }, icon(ic)), el("div", {}, el("h4", {}, title), el("p", {}, body), ...extra));
  const intake = el(
    "section",
    { class: "card intake" },
    el("div", { class: "intake-drop" }, dz, privacy),
    el(
      "div",
      { class: "formats" },
      tile("file", "835 / ERA files", "The standard electronic remittance. Download them from your clearinghouse or payer portals. Patient names and member IDs are never read.", el("div", { class: "tags" }, ...[".835", ".edi", ".era", ".txt"].map((t) => el("span", { class: "token" }, t)))),
      tile(
        "table",
        "CSV template",
        "No 835s? Export payment detail from your billing system, one row per service line, and match these column names. Common export headers are recognized too.",
        el("div", { class: "btn-row" }, el("button", { class: "btn", type: "button", onclick: downloadTemplate }, icon("download", "i sm"), "Download template"), el("button", { class: "btn ghost", type: "button", onclick: copyHeader }, icon("copy", "i sm"), "Copy header row")),
      ),
      tile(
        "dollar",
        "Fee schedule",
        "Your contracted rates per payer and code, with the dates they apply. Add it with your remittances to find claims paid below the contract.",
        el("div", { class: "btn-row" }, el("button", { class: "btn", type: "button", onclick: downloadContractTemplate }, icon("download", "i sm"), "Download template"), el("a", { class: "btn ghost", href: "#/underpaid" }, "Underpayments", icon("arrowRight", "i sm"))),
      ),
      tile(
        "file",
        "Claims sent",
        "The 837s you sent, or a claims CSV with the date each was sent, and the 999s and 277CAs that came back. Added with your remittances, they show the claims rejected before a payer took them, the ones it never answered and the lines it left off.",
        el("div", { class: "btn-row" }, el("button", { class: "btn", type: "button", onclick: downloadClaimsTemplate }, icon("download", "i sm"), "Claims template"), el("a", { class: "btn ghost", href: "#/claims" }, "Claims sent", icon("arrowRight", "i sm"))),
      ),
      el("p", { class: "history-hint" }, icon("clock", "i xs"), "About 6 months of history gives a usable baseline; 12 months or more is better."),
    ),
  );
  page.appendChild(intake);

  // Template columns.
  const cols = templateColumns();
  const needLabel = { required: "Required", recommended: "Recommended", optional: "Optional" };
  const colsCard = el(
    "section",
    { class: "card", id: "template-columns" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Template columns"), el("p", { class: "card-sub" }, "One row per service line. Column order doesn’t matter, and comma, semicolon or tab separated files all work. Dates can be 2026-03-10, 03/10/2026 or Excel dates."))),
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table col-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Column"), el("th", {}, "Needed"), el("th", {}, "Example"), el("th", {}, "What it’s for"))),
        el(
          "tbody",
          {},
          ...cols.map((c) =>
            el(
              "tr",
              {},
              el("td", {}, el("span", { class: "token" }, c.name)),
              el("td", {}, el("span", { class: `need ${c.need}` }, needLabel[c.need] || c.need)),
              el("td", { class: "mono example" }, c.example),
              el("td", { class: "wrap help" }, c.help, c.aliases.length ? el("span", { class: "aliases" }, ` Also read from: ${c.aliases.slice(0, 4).join(", ")}${c.aliases.length > 4 ? ` and ${c.aliases.length - 4} more` : ""}.`) : null),
            ),
          ),
        ),
      ),
    ),
  );
  page.appendChild(colsCard);

  // Files learned from, and the method.
  const fileRows = r.files.slice(0, state.filesShown).map((f) =>
    f.kind === "ack"
      ? el("tr", {}, el("td", {}, el("span", { class: "mono file-name", title: f.name }, f.name), el("span", { class: "token kind-token" }, "Acknowledgments")), el("td", {}, f.payer || "—"), el("td", {}, f.payment_date ? el("span", { title: "Latest acknowledgment" }, fmtDate(f.payment_date)) : el("span", { class: "faint" }, "—")), el("td", { class: "num" }, f.claims ? fmtInt(f.claims) : f.batches ? el("span", { title: "Batches acknowledged" }, plural(f.batches, "batch", "batches")) : "—"), el("td", { class: "num" }, f.lines ? el("span", { title: "Rejected" }, `${fmtInt(f.lines)} rejected`) : el("span", { class: "faint" }, "—")), el("td", { class: "num" }, el("a", { href: "#/claims" }, "Match")), el("td", {}, f.warnings ? el("span", { class: "badge medium" }, icon("alert"), String(f.warnings)) : el("span", { class: "faint" }, "OK")))
      : f.kind === "sent"
      ? el("tr", {}, el("td", {}, el("span", { class: "mono file-name", title: f.name }, f.name), el("span", { class: "token kind-token" }, "Claims sent")), el("td", {}, f.payer || "—"), el("td", {}, f.payment_date ? el("span", { title: "Last date sent" }, fmtDate(f.payment_date)) : el("span", { class: "faint" }, "—")), el("td", { class: "num" }, fmtInt(f.claims)), el("td", { class: "num" }, fmtInt(f.lines)), el("td", { class: "num" }, el("a", { href: "#/claims", title: `${fmtMoney(f.billed, { cents: true })} billed` }, "Match")), el("td", {}, f.warnings ? el("span", { class: "badge medium" }, icon("alert"), String(f.warnings)) : el("span", { class: "faint" }, "OK")))
      : f.kind === "contract"
      ? el("tr", {}, el("td", {}, el("span", { class: "mono file-name", title: f.name }, f.name), el("span", { class: "token kind-token" }, "Fee schedule")), el("td", {}, f.payer || "—"), el("td", {}, el("span", { class: "faint" }, "—")), el("td", { class: "num" }, el("span", { class: "faint" }, "—")), el("td", { class: "num" }, plural(f.lines, "rate")), el("td", { class: "num" }, el("a", { href: "#/underpaid" }, "Compare")), el("td", {}, f.warnings ? el("span", { class: "badge medium" }, icon("alert"), String(f.warnings)) : el("span", { class: "faint" }, "OK")))
      : el("tr", {}, el("td", {}, el("span", { class: "mono file-name", title: f.name }, f.name)), el("td", {}, f.payer || "—"), el("td", {}, fmtDate(f.payment_date)), el("td", { class: "num" }, fmtInt(f.claims)), el("td", { class: "num" }, fmtInt(f.lines)), el("td", { class: "num" }, fmtMoney(f.paid, { cents: true })), el("td", {}, f.warnings ? el("span", { class: "badge medium" }, icon("alert"), String(f.warnings)) : el("span", { class: "faint" }, "OK"))),
  );
  const filesCard = el(
    "section",
    { class: "card" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, own ? "Files learned from" : "Demo files"), el("p", { class: "card-sub" }, `${fmtInt(r.meta.files)} files · ${fmtInt(r.meta.claims)} claims · ${fmtInt(r.meta.lines)} service lines. Newest first.`))),
    el(
      "div",
      { class: "table-x", style: { padding: "6px 14px 6px" } },
      el(
        "table",
        { class: "data-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "File"), el("th", {}, "Payer"), el("th", {}, "Paid on"), el("th", { class: "num" }, "Claims"), el("th", { class: "num" }, "Lines"), el("th", { class: "num" }, "Amount"), el("th", {}, "Read"))),
        el("tbody", {}, ...fileRows),
      ),
    ),
    r.files.length > state.filesShown ? el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { state.filesShown += 200; render({ keepScroll: true }); } }, `Show more (${fmtInt(r.files.length - state.filesShown)} remaining)`)) : null,
  );
  if (r.warnings.length) {
    filesCard.appendChild(el("div", { style: { padding: "0 24px 22px" } }, el("h5", { class: "muted", style: { margin: "6px 0 8px", fontSize: "12px" } }, `Reading notes (${r.warnings.length})`), el("ul", { class: "muted notes" }, ...r.warnings.slice(0, 12).map((w) => el("li", {}, w)))));
  }
  const step = (n, title, body) => el("li", {}, el("span", { class: "num" }, n), el("div", {}, el("h4", {}, title), el("p", {}, body)));
  const how = el(
    "section",
    { class: "card" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "How Payer Drift learns"), el("p", { class: "card-sub" }, "Four steps, the same for 835s and CSVs."))),
    el(
      "ol",
      { class: "how" },
      step("i", "Read every remittance", "835s are parsed loop by loop (BPR, N1*PR, CLP, SVC, CAS, DTM, AMT, LQ), with delimiters taken from each ISA header. CSV rows are grouped back into remittances and claims. Reversals are set aside."),
      step("ii", "Learn each payer’s normal", "For every payer × procedure × reason code it tracks how often lines carry that reason. It also tracks allowed amount per unit by date of service, and days from service to payment."),
      step("iii", "Find the moment it changed", "A likelihood-ratio change-point test scans every possible onset date and asks whether “normal before, different after” explains the data far better than one stable normal. Binary segmentation catches later changes, such as a fix."),
      step("iv", "Explain and size it", "Each change is filtered for effect size, rolled up when it is payer-wide, sized in dollars per month and written as a sentence, with evidence claims, remark codes and a work-queue playbook."),
    ),
    el("div", { class: "privacy" }, icon("shield", "i sm"), el("span", {}, el("strong", {}, "Built for PHI. "), "No accounts, no telemetry, no network calls. Patient names and member IDs (NM1*QC, NM1*IL) are never read into memory.")),
  );
  page.appendChild(el("div", { class: "data-grid" }, filesCard, how));
  return page;
}

/* ---------------------------------------------------------------- intake */

const READABLE = /\.(835|837|999|277|ack|edi|era|txt|x12|dat|clm|csv|tsv)$/i;

// Files from a drop, including the contents of dropped folders.
async function dropped(dt, readable = READABLE) {
  const entries = [...(dt.items || [])].map((i) => i.webkitGetAsEntry?.()).filter(Boolean);
  if (!entries.length || entries.every((e) => e.isFile)) return [...dt.files];
  const out = [];
  const walk = async (entry) => {
    if (entry.isFile) out.push(await new Promise((res, rej) => entry.file(res, rej)));
    else if (entry.isDirectory) {
      const reader = entry.createReader();
      for (;;) {
        const batch = await new Promise((res, rej) => reader.readEntries(res, rej));
        if (!batch.length) break;
        for (const e of batch) await walk(e);
      }
    }
  };
  for (const e of entries) await walk(e);
  return out.filter((f) => readable.test(f.name) || !f.name.includes("."));
}

async function addFiles(files, ui, fromFolder) {
  files = files.filter((f) => !f.name.startsWith("."));
  if (fromFolder) files = files.filter((f) => READABLE.test(f.name) || !f.name.includes("."));
  if (!files.length) {
    ui.status.textContent = fromFolder ? "No 835, 837, 999, 277 or CSV files in that folder." : "No files to read.";
    return;
  }
  ui.dz.classList.add("busy");
  ui.progress.style.width = "2%";
  try {
    if (state.mode === "server") await ingestServer(files, ui);
    else await ingestLocal(files, ui);
  } finally {
    ui.dz.classList.remove("busy");
  }
}

const nextFrame = () => new Promise((res) => requestAnimationFrame(() => setTimeout(res, 0)));

// A fee schedule or claims sent added to data already loaded: keep the
// worklist and filters.
function showContractAdded(report, contracts, sent = 0) {
  state.report = report;
  state.check = checkDefaults();
  state.up = upDefaults();
  state.ms = msDefaults();
  wlCache = null;
  upCache = null;
  msCache = null;
  const rates = report.underpaid?.coverage.rates || 0;
  const rejected = report.matching?.acks?.rejected || 0;
  const bits = [contracts ? `Fee schedule${contracts === 1 ? "" : "s"} added · ${plural(rates, "contracted rate")} now compared` : null, sent ? `${plural(report.matching?.totals.sent || 0, "claim")} sent, matched with your remittances${report.matching?.acks ? ` and acknowledgments${rejected ? ` · ${plural(rejected, "claim")} rejected` : ""}` : ""}` : null].filter(Boolean);
  toast(bits.join(" · "));
  const to = sent ? "claims" : "underpaid";
  if (parseRoute().name === to) render();
  else go(`#/${to}`);
}

const NEEDS_REMITTANCES_ACKS = "999 and 277CA acknowledgments are matched with the claims sent and the remittances that answer them: add them together with your 837s and 835s, or add those on the Data page first.";
const needsRemittances = (contracts, sent, ackOnly = false) => (sent && !contracts ? (ackOnly ? NEEDS_REMITTANCES_ACKS : NEEDS_REMITTANCES_SENT) : contracts && !sent ? NEEDS_REMITTANCES : "Fee schedules and claims sent are compared with your own remittances: add them together with your 835s or remittance CSV, or add those on the Data page first.");

const unreadable = (files, failed, w) =>
  `Couldn’t read ${failed === 1 ? files[0].name : `these ${failed} files`} as 835s, a remittance CSV, a fee schedule, claims sent or acknowledgments${w ? `: ${w}` : "."}`;

function showLearned(report, read, failed) {
  state.report = report;
  resetWorklist();
  state.view = "attention";
  state.payer = "all";
  state.q = "";
  state.selected = null;
  state.filesShown = 15;
  state.animated = false;
  toast(`Learned from ${fmtInt(report.meta.lines)} service lines in ${fmtInt(read)} file${read === 1 ? "" : "s"}${failed ? ` · ${failed} not readable` : ""}`);
  go("#/");
}

async function ingestServer(files, ui) {
  let remits = 0, contracts = 0, sent = 0, acks = 0, failed = 0, lastWarning = "";
  const own = !state.report.meta.synthetic;
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    ui.status.textContent = `Reading ${f.name} (${i + 1} of ${files.length})…`;
    try {
      const res = await fetch(`api/ingest?name=${encodeURIComponent(f.name)}&rebuild=${i === files.length - 1 ? 1 : 0}`, { method: "POST", headers: { "content-type": "text/plain" }, body: await f.text() });
      const body = await res.json();
      if (res.ok && body.ok) {
        if (body.format === "contract") contracts++;
        else if (body.format === "sent") sent++;
        else if (body.format === "ack") { sent++; acks++; }
        else remits++;
      } else {
        failed++;
        lastWarning = body.warnings?.[0] || "";
      }
    } catch {
      failed++;
    }
    ui.progress.style.width = `${((i + 1) / files.length) * 100}%`;
  }
  const report = await loadReport();
  if (!own && !remits && (contracts || sent || /fee schedule|claims sent/.test(lastWarning))) {
    // The server holds fee schedules and claims sent over the demo until
    // remittances come.
    const ackOnly = sent ? acks === sent : /acknowledgments/.test(lastWarning);
    ui.status.textContent = needsRemittances(contracts || /fee schedule/.test(lastWarning), sent || /claims sent/.test(lastWarning), ackOnly);
    return;
  }
  if (!remits && !contracts && !sent) {
    ui.status.textContent = unreadable(files, failed, report.warnings[report.warnings.length - 1] || lastWarning);
    return;
  }
  if (!remits) showContractAdded(report, contracts, sent);
  else showLearned(report, remits + contracts + sent, failed);
}

const ENGINE_URL = "engine.wasm";
const LIVE_DEMO_URL = "https://proman2212.github.io/payer-drift/#/data";
let enginePromise = null;

// The detection engine, compiled from the same Rust code as the server.
function loadEngine() {
  enginePromise ??= (async () => {
    const res = await fetch(ENGINE_URL);
    if (!res.ok) throw new Error(`engine not found (${res.status})`);
    const { instance } = await WebAssembly.instantiate(await res.arrayBuffer(), {});
    const x = instance.exports;
    const enc = new TextEncoder();
    const put = (bytes) => {
      const p = x.pd_alloc(bytes.length);
      new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
      return p;
    };
    return {
      reset: () => x.pd_reset(),
      add(name, bytes) {
        const n = enc.encode(name);
        const np = put(n);
        const dp = put(bytes);
        try {
          return x.pd_add(np, n.length, dp, bytes.length);
        } finally {
          x.pd_free(np, n.length);
          x.pd_free(dp, bytes.length);
        }
      },
      build() {
        const now = new Date();
        const len = x.pd_build(now.getTime() / 1000, -now.getTimezoneOffset());
        return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
      },
      // Load the synthetic demo practice, so its claims can be checked.
      demo: () => x.pd_demo(),
      // Check files of claims ([{ name, text }]) against what was learned,
      // with the practice's filing limits.
      check(files, filing) {
        if (filing && x.pd_check_filing) {
          const b = enc.encode(JSON.stringify(filing));
          const bp = put(b);
          try {
            x.pd_check_filing(bp, b.length);
          } finally {
            x.pd_free(bp, b.length);
          }
        }
        for (const f of files) {
          const n = enc.encode(f.name);
          const d = enc.encode(f.text);
          const np = put(n);
          const dp = put(d);
          try {
            x.pd_check_add(np, n.length, dp, d.length);
          } finally {
            x.pd_free(np, n.length);
            x.pd_free(dp, d.length);
          }
        }
        const now = new Date();
        const len = x.pd_check(now.getTime() / 1000, -now.getTimezoneOffset());
        return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
      },
      // Make fixes in files of claims: [{ name, text, edits }].
      fix(files) {
        if (!x.pd_fix) throw new Error("this engine can’t make fixes; reload the page");
        const b = enc.encode(JSON.stringify(files));
        const bp = put(b);
        let len;
        try {
          len = x.pd_fix(bp, b.length);
        } finally {
          x.pd_free(bp, b.length);
        }
        const out = JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.pd_out_ptr(), len)));
        if (!Array.isArray(out)) throw new Error(out.error || "the fixes couldn’t be read");
        return out;
      },
    };
  })();
  enginePromise.catch(() => { enginePromise = null; });
  return enginePromise;
}

async function probeEngine() {
  if (state.mode !== "static") return;
  let found = false;
  if (location.protocol !== "file:") {
    try {
      // The file must exist, and the page must be allowed to compile
      // WebAssembly (some sandboxes forbid it): try an empty module.
      found = (await fetch(ENGINE_URL, { method: "HEAD", cache: "no-store" })).ok;
      if (found) await WebAssembly.compile(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]));
    } catch {
      found = false;
    }
  }
  state.engine = found ? "ready" : "missing";
  if (!found && document.getElementById("app").children.length) render({ keepScroll: true });
}

async function ingestLocal(files, ui) {
  let eng;
  try {
    ui.status.textContent = "Starting the engine…";
    eng = await loadEngine();
  } catch {
    state.engine = "missing";
    ui.status.textContent = "This copy can’t read files. Open the live demo, or run payer-drift on your computer.";
    return;
  }
  if (!state.local) {
    eng.reset();
    engineDemo = false;
  }
  const total = files.reduce((a, f) => a + f.size, 0) || 1;
  let remits = 0, contracts = 0, sent = 0, acks = 0, failed = 0, done = 0;
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    ui.status.textContent = `Reading ${f.name} (${i + 1} of ${files.length})…`;
    try {
      const kind = eng.add(f.name, new Uint8Array(await f.arrayBuffer()));
      if (kind === 3) contracts++;
      else if (kind === 4) sent++;
      else if (kind === 5) { sent++; acks++; }
      else if (kind) remits++;
      else failed++;
    } catch (err) {
      // A trap leaves the module unusable: start fresh next time.
      enginePromise = null;
      state.local = false;
      ui.status.textContent = `Stopped at ${f.name}: ${err.message || err}`;
      return;
    }
    done += f.size;
    ui.progress.style.width = `${Math.max(2, (done / total) * 90)}%`;
    if (i % 25 === 24) await nextFrame();
  }
  ui.status.textContent = "Learning each payer’s normal…";
  await nextFrame();
  let report;
  try {
    report = eng.build();
  } catch (err) {
    enginePromise = null;
    state.local = false;
    ui.status.textContent = `Couldn’t finish: ${err.message || err}`;
    return;
  }
  ui.progress.style.width = "100%";
  if (!remits && (!(contracts || sent) || !state.local)) {
    const w = report.warnings[report.warnings.length - 1];
    ui.status.textContent = contracts || sent ? needsRemittances(contracts, sent, acks === sent) : unreadable(files, failed, w && w.replace(/^[^:]+:\s*/, ""));
    if (!state.local) {
      eng.reset();
      engineDemo = false;
    }
    return;
  }
  if (!remits) {
    showContractAdded(report, contracts, sent);
    return;
  }
  state.local = true;
  showLearned(report, remits + contracts + sent, failed);
}

async function restoreDemo() {
  if (state.mode === "server") {
    const res = await fetch("api/demo", { method: "POST" });
    if (!res.ok) return;
    state.report = await loadReport();
  } else {
    state.report = JSON.parse(document.getElementById("pd-data").textContent);
    state.local = false;
    engineDemo = false;
    enginePromise?.then((e) => e.reset()).catch(() => {});
  }
  resetWorklist();
  state.view = "attention";
  state.payer = "all";
  state.selected = null;
  state.animated = false;
  toast("Back to the demo practice");
  go("#/");
}

/* -------------------------------------------------------------- template */

const FALLBACK_HEADER = "payer_name,payer_id,paid_date,payment_method,claim_id,payer_claim_id,claim_status,date_of_service,procedure_code,modifiers,units,billed,allowed,paid,adjustments,remarks";

function templateText() {
  const t = document.getElementById("pd-template")?.textContent.trim();
  return `${t || FALLBACK_HEADER}\n`;
}

function templateColumns() {
  try {
    return JSON.parse(document.getElementById("pd-columns")?.textContent || "[]");
  } catch {
    return [];
  }
}

function downloadTemplate() {
  // The byte-order mark makes Excel open the file as UTF-8.
  const blob = new Blob(["\ufeff", templateText()], { type: "text/csv;charset=utf-8" });
  const a = el("a", { href: URL.createObjectURL(blob), download: "payer-drift-template.csv" });
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  toast("Template downloaded: payer-drift-template.csv");
}

async function copyHeader() {
  try {
    await navigator.clipboard.writeText(templateText().split("\n")[0]);
    toast("Header row copied");
  } catch {
    toast("Copy isn’t available here");
  }
}

/* ============================================================== worklist */

// Statuses a person sets while working a denial, and outcomes the engine
// reads from later remittances. Outcomes win: they are what the payer did.
const WL_STATUS = {
  open: { label: "Open", icon: "info", cls: "st-open" },
  working: { label: "In progress", icon: "activity", cls: "st-work" },
  appealed: { label: "Appealed", icon: "clock", cls: "st-wait" },
  won: { label: "Won", icon: "checkCircle", cls: "st-good" },
  lost: { label: "Upheld", icon: "ban", cls: "st-bad" },
  written_off: { label: "Written off", icon: "x", cls: "st-off" },
  patient: { label: "Billed to patient", icon: "file", cls: "st-off" },
};
const WL_OUTCOME = {
  recovered: { label: "Paid later", icon: "checkCircle", cls: "st-good" },
  partial: { label: "Partly paid", icon: "checkCircle", cls: "st-good" },
  denied_again: { label: "Denied again", icon: "ban", cls: "st-bad" },
  original_paid: { label: "Original was paid", icon: "check", cls: "st-off" },
};
const WL_CLOSED = new Set(["won", "lost", "written_off", "patient"]);
const WL_PRIORITY = {
  urgent: { label: "Urgent", icon: "octagon", cls: "critical", rank: 0 },
  high: { label: "High", icon: "triangle", cls: "high", rank: 1 },
  normal: { label: "Normal", icon: "info", cls: "low", rank: 2 },
  low: { label: "Low", icon: "down", cls: "plain", rank: 3 },
};
const WL_VIEWS = [
  ["todo", "To work"],
  ["soon", "Due in 14 days"],
  ["waiting", "Waiting on payer"],
  ["late", "Past deadline"],
  ["resolved", "Resolved"],
  ["all", "All"],
];
const WL_SORTS = {
  priority: "Priority",
  amount: "Denied amount",
  deadline: "Deadline",
  newest: "Newest denial",
  oldest: "Oldest denial",
};

// Where the work is kept: the local server's file when it has one, else
// this browser. Both hold the same shape.
const work = {
  backend: "browser",
  savedTo: null,
  rev: 0,
  data: null,
  empty() {
    return { version: 1, items: {}, settings: { appeal_days: 90, payer_days: {}, filing_days: 90, payer_filing: {} } };
  },
  normalize(d) {
    const out = this.empty();
    if (d && typeof d === "object") {
      if (d.items && typeof d.items === "object") out.items = d.items;
      if (d.settings) {
        out.settings.appeal_days = Number(d.settings.appeal_days) || 90;
        out.settings.payer_days = d.settings.payer_days && typeof d.settings.payer_days === "object" ? d.settings.payer_days : {};
        out.settings.filing_days = Number(d.settings.filing_days) || 90;
        out.settings.payer_filing = d.settings.payer_filing && typeof d.settings.payer_filing === "object" ? d.settings.payer_filing : {};
      }
    }
    return out;
  },
  storageKey() {
    return `pd.worklist.${state.report.meta.synthetic ? "demo" : "data"}`;
  },
  async load() {
    this.data = this.empty();
    this.backend = "browser";
    this.savedTo = null;
    if (state.mode === "server") {
      try {
        const res = await fetch("api/worklist", { cache: "no-store" });
        const j = await res.json();
        if (j.enabled) {
          this.backend = "server";
          this.savedTo = j.saved_to;
          this.data = this.normalize(j.state);
        }
      } catch {
        /* fall back to the browser */
      }
    }
    if (this.backend === "browser") this.data = this.normalize(store.get(this.storageKey(), null));
    this.rev++;
  },
  where() {
    return this.backend === "server" ? `Saved to ${this.savedTo} on this computer` : store.ok() ? "Saved in this browser" : "This browser can’t save; changes last until you close the page";
  },
  async put(items, settings) {
    const prev = JSON.stringify(this.data);
    for (const [k, v] of Object.entries(items)) {
      const blank = !v || ((!v.status || v.status === "open") && !v.assignee && !(v.notes && v.notes.length));
      if (blank) delete this.data.items[k];
      else this.data.items[k] = v;
    }
    if (settings) this.data.settings = settings;
    this.rev++;
    if (this.backend === "server") {
      try {
        const res = await fetch("api/worklist", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(settings ? { items, settings } : { items }) });
        const j = await res.json().catch(() => ({}));
        if (!res.ok) throw new Error(j.error || `the server answered ${res.status}`);
        if (j.enabled) this.data = this.normalize(j.state);
      } catch (e) {
        this.data = JSON.parse(prev);
        this.rev++;
        toast(`Not saved: ${e.message}`);
        return false;
      }
    } else {
      store.set(this.storageKey(), this.data);
    }
    return true;
  },
};

const isoDay = (ms) => new Date(ms).toISOString().slice(0, 10);
const appealDays = (payerId) => Number(work.data.settings.payer_days[payerId]) || work.data.settings.appeal_days;

function wlAsOf() {
  const m = state.report.meta;
  // The demo is counted from the end of its data so it reads the same any day.
  if (m.synthetic && m.last_date) return toMs(m.last_date);
  const n = new Date();
  return Date.UTC(n.getFullYear(), n.getMonth(), n.getDate());
}

function wlCategory(id) {
  const cats = state.report.worklist?.categories || [];
  return cats.find((c) => c.id === id) || cats[cats.length - 1] || { id, label: id, team: "Billing", action: "", detail: "", base: 0.3, kind: "review" };
}

let wlCache = null;

// A new report (an upload, or back to the demo) brings its own saved work.
function resetWorklist() {
  closeDrawer();
  state.wl = wlDefaults();
  state.rules = rulesDefaults();
  state.check = checkDefaults();
  state.up = upDefaults();
  state.ms = msDefaults();
  state.an = anDefaults();
  wlCache = null;
  msCache = null;
  work.load().then(() => {
    wlCache = null;
    if (state.mode === "server") render({ keepScroll: true });
  });
}

function worklistRows() {
  const wl = state.report.worklist;
  if (!wl) return [];
  const sig = `${state.report.meta.generated_at}|${state.report.meta.lines}|${work.rev}`;
  if (wlCache && wlCache.sig === sig) return wlCache.rows;
  const asOf = wlAsOf();
  const names = new Map(state.report.payers.map((p) => [p.id, p.name]));
  const rows = wl.items.map((it) => {
    const rec = work.data.items[it.key] || null;
    const status = rec?.status || "open";
    const outcome = it.outcome || null;
    const deadline = toMs(it.on) + appealDays(it.payer_id) * DAY;
    const left = Math.round((deadline - asOf) / DAY);
    const closed = !!outcome || WL_CLOSED.has(status);
    const bucket = closed ? "resolved" : status === "appealed" ? "waiting" : left < 0 ? "late" : "todo";
    const cat = wlCategory(it.category);
    const payer = names.get(it.payer_id) || it.payer_id;
    const codes = it.lines.map((l) => l.code);
    const hay = [it.claim, it.icn, payer, it.payer_id, ...codes, ...it.lines.flatMap((l) => (l.reasons || []).map((x) => x[0])), ...(it.also || []).map((a) => a[0]), cat.label, cat.team, rec?.assignee || "", ...(rec?.notes || []).map((n) => n.text)].join(" ").toLowerCase();
    return { it, rec, status, outcome, deadline, left, bucket, cat, payer, hay, expected: bucket === "resolved" ? 0 : it.denied * it.likely };
  });
  const urgency = (r) => (r.left <= 14 ? 2 : r.left <= 30 ? 1.4 : 1);
  const scores = rows.filter((r) => r.bucket === "todo").map((r) => r.expected * urgency(r)).sort((a, b) => a - b);
  const p75 = scores.length ? scores[Math.floor(scores.length * 0.75)] : 0;
  for (const r of rows) {
    r.score = r.expected * urgency(r);
    if (r.bucket !== "todo") r.priority = null;
    else if (r.left <= 14 && r.expected >= 15) r.priority = "urgent";
    else if (r.score >= p75 && r.expected >= 10) r.priority = "high";
    else if (r.expected < 10 || r.it.likely < 0.12) r.priority = "low";
    else r.priority = "normal";
  }
  wlCache = { sig, rows };
  return rows;
}

function wlInView(r, view) {
  if (view === "all") return true;
  if (view === "soon") return r.bucket === "todo" && r.left <= 14;
  return r.bucket === view;
}

function wlFiltered(rows, except) {
  const f = state.wl;
  const q = f.q.trim().toLowerCase();
  return rows.filter((r) => {
    if (except !== "view" && !wlInView(r, f.view)) return false;
    if (except !== "cat" && f.cat !== "all" && r.it.category !== f.cat) return false;
    if (f.payer !== "all" && r.it.payer_id !== f.payer) return false;
    if (f.team !== "all" && r.cat.team !== f.team) return false;
    if (f.who === "_none" && r.rec?.assignee) return false;
    if (f.who !== "all" && f.who !== "_none" && (r.rec?.assignee || "") !== f.who) return false;
    if (f.drift && r.it.drift !== f.drift) return false;
    if (f.rule && r.it.rule !== f.rule) return false;
    if (q && !q.split(/\s+/).every((t) => r.hay.includes(t))) return false;
    return true;
  });
}

function wlSorted(list) {
  const by = {
    priority: (a, b) => (WL_PRIORITY[a.priority]?.rank ?? 9) - (WL_PRIORITY[b.priority]?.rank ?? 9) || b.score - a.score || (a.priority ? a.deadline - b.deadline : (b.outcome?.on || b.it.on).localeCompare(a.outcome?.on || a.it.on)),
    amount: (a, b) => b.it.denied - a.it.denied,
    deadline: (a, b) => a.deadline - b.deadline || b.it.denied - a.it.denied,
    newest: (a, b) => b.it.on.localeCompare(a.it.on) || b.it.denied - a.it.denied,
    oldest: (a, b) => a.it.on.localeCompare(b.it.on) || b.it.denied - a.it.denied,
  };
  return list.slice().sort(by[state.wl.sort] || by.priority);
}

const wholeClaim = (it) => it.paid <= 0.005 && !(it.also && it.also.length);
const sumOf = (xs, f) => xs.reduce((s, x) => s + f(x), 0);
const plural = (n, one, many = `${one}s`) => `${fmtInt(n)} ${n === 1 ? one : many}`;
const codesText = (it) => {
  const c = [...new Set(it.lines.map((l) => l.code))];
  return c.length > 2 ? `${c.slice(0, 2).join(", ")} +${c.length - 2}` : c.join(", ");
};

function leftText(left) {
  if (left < 0) return "Past deadline";
  if (left === 0) return "Due today";
  return left === 1 ? "1 day left" : `${fmtInt(left)} days left`;
}

function statusPill(r) {
  const s = r.outcome ? WL_OUTCOME[r.outcome.kind] : WL_STATUS[r.status] || WL_STATUS.open;
  return el("span", { class: `pill ${s.cls}` }, icon(s.icon, "i xs"), s.label);
}

function priorityBadge(p) {
  const x = WL_PRIORITY[p];
  return el("span", { class: `badge ${x.cls}` }, icon(x.icon), x.label);
}

function worklistSummary() {
  const rows = worklistRows();
  const todo = rows.filter((r) => r.bucket === "todo");
  return { rows, todo, soon: todo.filter((r) => r.left <= 14) };
}

let wlRefs = null;

function worklistPage(route) {
  const r = state.report;
  const page = el("main", { class: "page", id: "main" });
  if (!r.worklist) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "No worklist in this report"), el("p", {}, "This report was made by an older version of Payer Drift.")));
    return page;
  }
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("table", "i sm"), "Denial worklist"),
        el("h1", {}, "Denials ", el("em", {}, "to work"), "."),
        el("p", {}, "Every denied or partly denied claim: why, who usually fixes it, what it is worth and when the appeal window closes. When a later remittance pays or denies it again, the outcome is filled in for you."),
        el("p", { class: "source-line" }, icon(work.backend === "server" ? "database" : "lock", "i sm"), work.where(), r.meta.synthetic ? ` · demo deadlines are counted from ${fmtDate(r.meta.last_date, "long")}, the end of its data` : ""),
      ),
      el(
        "div",
        { class: "btn-row" },
        el("button", { class: "btn", type: "button", onclick: exportWorklist }, icon("download", "i sm"), "Export CSV"),
        el("button", { class: "btn", type: "button", onclick: openWlSettings }, icon("clock", "i sm"), "Appeal windows"),
      ),
    ),
  );
  const kpiHost = el("div", {});
  const causesHost = el("section", { class: "card wl-causes", "aria-label": "Denials by cause" });
  const toolbar = el("div", { class: "toolbar wl-toolbar", role: "group", "aria-label": "Worklist filters" });
  const tableHost = el("section", { class: "card wl-card", "aria-label": "Denied claims" });
  const bulk = el("div", { class: "wl-bulk", role: "region", "aria-label": "Bulk actions" });
  page.append(kpiHost, causesHost, toolbar, tableHost, bulk);
  wlRefs = { page, kpiHost, causesHost, toolbar, tableHost, bulk, list: [] };
  buildWlToolbar();
  refreshWorklist(false, true);
  if (route.key) requestAnimationFrame(() => openDenial(route.key));
  return page;
}

function buildWlToolbar() {
  const host = wlRefs.toolbar;
  host.textContent = "";
  const f = state.wl;
  const rows = worklistRows();
  const opt = (v, label, cur) => el("option", { value: v, selected: cur === v ? "selected" : null }, label);
  const sel = (label, key, options) => el("select", { class: "select", "aria-label": label, onchange: (e) => { state.wl[key] = e.target.value; state.wl.shown = 50; refreshWorklist(); } }, ...options);
  const payers = state.report.payers.filter((p) => rows.some((r) => r.it.payer_id === p.id));
  const teams = [...new Set(state.report.worklist.categories.map((c) => c.team))];
  const people = [...new Set(Object.values(work.data.items).map((x) => x.assignee).filter(Boolean))].sort();
  const search = el("input", { class: "search-input", type: "search", placeholder: "Claim #, code, reason, note…", "aria-label": "Search denials", value: f.q, oninput: (e) => { state.wl.q = e.target.value; state.wl.shown = 50; refreshWorklist(true); } });
  host.append(
    el("div", { class: "seg wl-seg" }, ...WL_VIEWS.map(([k, label]) => el("button", { type: "button", "data-view": k, "aria-pressed": f.view === k ? "true" : "false", onclick: () => { state.wl.view = k; state.wl.shown = 50; refreshWorklist(); } }, label, el("span", { class: "n" }, "0")))),
    el("div", { class: "break", "aria-hidden": "true" }),
    sel("Filter by payer", "payer", [opt("all", "All payers", f.payer), ...payers.map((p) => opt(p.id, p.name, f.payer))]),
    sel("Filter by cause", "cat", [opt("all", "All causes", f.cat), ...state.report.worklist.categories.filter((c) => rows.some((r) => r.it.category === c.id)).map((c) => opt(c.id, c.label, f.cat))]),
    sel("Filter by team", "team", [opt("all", "All teams", f.team), ...teams.map((t) => opt(t, t, f.team))]),
    sel("Filter by assignee", "who", [opt("all", "Anyone", f.who), opt("_none", "Unassigned", f.who), ...people.map((p) => opt(p, p, f.who))]),
    sel("Sort", "sort", Object.entries(WL_SORTS).map(([k, label]) => opt(k, `Sort: ${label}`, f.sort))),
    el("div", { class: "search-wrap" }, icon("search", "i sm"), search),
  );
  wlRefs.search = search;
}

function refreshWorklist(typing, initial) {
  if (!wlRefs || (!initial && !document.body.contains(wlRefs.page))) return;
  const rows = worklistRows();
  renderWlKpis(rows);
  const base = wlFiltered(rows, "view");
  for (const b of wlRefs.toolbar.querySelectorAll(".wl-seg button")) {
    const v = b.dataset.view;
    b.setAttribute("aria-pressed", state.wl.view === v ? "true" : "false");
    b.querySelector(".n").textContent = fmtInt(base.filter((r) => wlInView(r, v)).length);
  }
  for (const s of wlRefs.toolbar.querySelectorAll("select")) {
    const key = { "Filter by payer": "payer", "Filter by cause": "cat", "Filter by team": "team", "Filter by assignee": "who", Sort: "sort" }[s.getAttribute("aria-label")];
    if (key && s.value !== state.wl[key]) s.value = state.wl[key];
  }
  renderCauses();
  renderWlTable();
  renderBulk();
  if (!typing && wlRefs.search && wlRefs.search.value !== state.wl.q) wlRefs.search.value = state.wl.q;
}

function renderWlKpis(rows) {
  const todo = rows.filter((r) => r.bucket === "todo");
  const soon = todo.filter((r) => r.left <= 14);
  const rec = rows.filter((r) => r.outcome && (r.outcome.kind === "recovered" || r.outcome.kind === "partial"));
  const again = rows.filter((r) => r.outcome?.kind === "denied_again");
  const decided = rec.length + again.length;
  const tile = (label, ic, value, small, sub) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, sub));
  wlRefs.kpiHost.textContent = "";
  wlRefs.kpiHost.appendChild(
    el(
      "section",
      { class: "kpis", "aria-label": "Worklist figures" },
      tile("To work", "table", fmtInt(todo.length), todo.length === 1 ? "claim" : "claims", `${fmtMoney(sumOf(todo, (r) => r.it.denied))} denied · ${fmtInt(soon.length)} due in 14 days`),
      tile("Expected recovery", "dollar", fmtMoney(sumOf(todo, (r) => r.expected)), null, "If worked, at the estimated recovery rates"),
      tile("Recovered", "checkCircle", fmtMoney(sumOf(rec, (r) => r.outcome.amount)), null, `${plural(rec.length, "claim")} paid on a later remittance`),
      tile("Paid when decided again", "up", decided ? fmtPct(rec.length / decided, 0) : "—", null, decided ? `${fmtInt(rec.length)} of ${plural(decided, "resubmission or appeal", "resubmissions and appeals")}` : "No resubmissions decided yet"),
    ),
  );
}

function renderCauses() {
  const host = wlRefs.causesHost;
  host.textContent = "";
  const list = wlFiltered(worklistRows(), "cat");
  const by = new Map();
  for (const r of list) {
    const e = by.get(r.it.category) || { n: 0, amt: 0 };
    e.n++;
    e.amt += r.it.denied;
    by.set(r.it.category, e);
  }
  const cats = state.report.worklist.categories.filter((c) => by.has(c.id)).sort((a, b) => by.get(b.id).amt - by.get(a.id).amt);
  const max = Math.max(1, ...cats.map((c) => by.get(c.id).amt));
  const viewLabel = (WL_VIEWS.find((v) => v[0] === state.wl.view) || WL_VIEWS[0])[1];
  host.appendChild(
    el(
      "div",
      { class: "card-head" },
      el("div", {}, el("h3", { class: "card-title" }, "Where these denials come from"), el("p", { class: "card-sub" }, `${viewLabel}, by denied amount. Select a cause to filter the list.`)),
      state.wl.cat !== "all" ? el("button", { class: "btn ghost", type: "button", onclick: () => { state.wl.cat = "all"; refreshWorklist(); } }, icon("x", "i sm"), "All causes") : null,
    ),
  );
  if (!cats.length) {
    host.appendChild(el("p", { class: "wl-none" }, "Nothing here with these filters."));
    return;
  }
  host.appendChild(
    el(
      "div",
      { class: "causes" },
      ...cats.map((c) => {
        const e = by.get(c.id);
        const on = state.wl.cat === c.id;
        return el(
          "button",
          { type: "button", class: "cause", "aria-pressed": on ? "true" : "false", title: c.action, onclick: () => { state.wl.cat = on ? "all" : c.id; state.wl.shown = 50; refreshWorklist(); } },
          el("span", { class: "c-name" }, el("b", {}, c.label), el("span", {}, c.team)),
          el("span", { class: "c-bar" }, el("i", { style: { width: `${Math.max(1.5, (e.amt / max) * 100)}%` } })),
          el("span", { class: "c-amt" }, fmtMoney(e.amt)),
          el("span", { class: "c-n" }, plural(e.n, "claim")),
        );
      }),
    ),
  );
}

function renderWlTable() {
  const host = wlRefs.tableHost;
  host.textContent = "";
  const list = wlSorted(wlFiltered(worklistRows()));
  wlRefs.list = list;
  const drift = state.wl.drift ? driftById(state.wl.drift) : null;
  const rule = state.wl.rule ? ruleById(state.wl.rule) : null;
  host.appendChild(
    el(
      "div",
      { class: "card-head" },
      el(
        "div",
        {},
        el("h3", { class: "card-title" }, plural(list.length, "denied claim")),
        el("p", { class: "card-sub" }, `${fmtMoney(sumOf(list, (r) => r.it.denied), { cents: false })} denied`, sumOf(list, (r) => r.expected) > 0 ? ` · ${fmtMoney(sumOf(list, (r) => r.expected))} expected recovery` : ""),
      ),
      drift ? el("button", { class: "chip-filter", type: "button", onclick: () => { state.wl.drift = null; refreshWorklist(); }, title: "Show all drifts" }, icon("activity", "i xs"), el("span", {}, `From: ${drift.headline}`), icon("x", "i xs")) : null,
      rule ? el("button", { class: "chip-filter", type: "button", onclick: () => { state.wl.rule = null; refreshWorklist(); }, title: "Show denials from every rule" }, icon("flask", "i xs"), el("span", {}, `Rule: ${rule.headline}`), icon("x", "i xs")) : null,
    ),
  );
  if (!list.length) {
    const rows = worklistRows();
    const late = rows.filter((r) => r.bucket === "late").length;
    const msg =
      state.wl.view === "todo" && late && !rows.some((r) => r.bucket === "todo")
        ? `All ${plural(late, "open denial")} are past the appeal deadline of ${work.data.settings.appeal_days} days. If your payers allow longer, change the appeal windows.`
        : rows.length
          ? "No denials match these filters."
          : "No denials in these files. Every claim was paid as billed, or only routine adjustments were taken.";
    host.appendChild(el("div", { class: "wl-empty" }, icon("checkCircle"), el("p", {}, msg)));
    return;
  }
  const allSel = list.every((r) => state.wl.sel.has(r.it.key));
  const head = el(
    "thead",
    {},
    el(
      "tr",
      {},
      el("th", { class: "cb" }, el("input", { type: "checkbox", "aria-label": `Select all ${fmtInt(list.length)} in this view`, checked: allSel ? "" : null, onchange: (e) => { for (const r of list) e.target.checked ? state.wl.sel.add(r.it.key) : state.wl.sel.delete(r.it.key); renderWlTable(); renderBulk(); } })),
      el("th", {}, "Priority"),
      el("th", {}, "Claim"),
      el("th", {}, "Denied for"),
      el("th", { class: "num" }, "Amount"),
      el("th", {}, "Deadline"),
      el("th", {}, "Status"),
    ),
  );
  const body = el("tbody", {}, ...list.slice(0, state.wl.shown).map(wlRow));
  host.appendChild(el("div", { class: "table-x" }, el("table", { class: "data-table wl-table" }, head, body)));
  if (list.length > state.wl.shown) {
    host.appendChild(el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { state.wl.shown += 100; renderWlTable(); } }, `Show ${fmtInt(Math.min(100, list.length - state.wl.shown))} more of ${fmtInt(list.length - state.wl.shown)}`)));
  }
}

function wlRow(r) {
  const it = r.it;
  const sel = state.wl.sel.has(it.key);
  const open = () => go(`#/worklist/${encodeURIComponent(it.key)}`);
  const amountSub = r.outcome && r.outcome.amount > 0 ? `Paid ${fmtMoney(r.outcome.amount, { cents: true })}` : r.bucket === "resolved" ? (wholeClaim(it) ? "Whole claim" : `of ${fmtMoney(it.billed)}`) : `≈ ${fmtMoney(r.expected)} likely`;
  const deadline =
    r.bucket === "resolved"
      ? el("div", { class: "faint" }, r.outcome ? fmtDate(r.outcome.on, "md") : "—")
      : el("div", { class: r.left < 0 ? "late" : r.left <= 14 ? "soon" : null }, el("div", { class: "when" }, r.left < 0 ? icon("alert", "i xs") : r.left <= 14 ? icon("clock", "i xs") : null, leftText(r.left)), el("div", { class: "sub" }, fmtDate(isoDay(r.deadline))));
  return el(
    "tr",
    { tabindex: 0, "data-key": it.key, class: [sel ? "is-sel" : "", state.wl.open === it.key ? "is-open" : ""].join(" ").trim() || null, onclick: open, onkeydown: (e) => { if (e.key === "Enter") { e.preventDefault(); open(); } else if (e.key === "x" || e.key === " ") { e.preventDefault(); toggleSel(it.key); } } },
    el("td", { class: "cb", onclick: (e) => e.stopPropagation() }, el("input", { type: "checkbox", tabindex: -1, "aria-label": `Select claim ${it.claim}`, checked: sel ? "" : null, onchange: () => toggleSel(it.key) })),
    el("td", { class: "pri" }, r.priority ? priorityBadge(r.priority) : el("span", { class: "faint" }, "—")),
    el("td", {}, el("div", { class: "mono strong" }, it.claim), el("div", { class: "sub" }, r.payer, it.dos ? ` · seen ${fmtDate(it.dos, "md")}` : "")),
    el("td", { class: "wrap" }, el("div", {}, el("span", { class: "token" }, it.reason), " ", el("span", { class: "mono" }, codesText(it)), it.repeat ? el("span", { class: "again", title: "Denied again after a resubmission or appeal" }, "again") : null), el("div", { class: "sub" }, r.cat.label, " · ", r.cat.team, it.rule ? el("span", { class: "rule-mark", title: `Matches a payer rule: ${ruleById(it.rule)?.headline || ""}` }, icon("flask", "i xs"), "Rule") : null)),
    el("td", { class: "num" }, el("div", { class: "strong" }, fmtMoney(it.denied, { cents: true })), el("div", { class: "sub" }, amountSub)),
    el("td", {}, deadline),
    el("td", {}, statusPill(r), r.rec?.assignee ? el("div", { class: "sub" }, r.rec.assignee) : null),
  );
}

function toggleSel(key, on) {
  const s = state.wl.sel;
  if (on ?? !s.has(key)) s.add(key);
  else s.delete(key);
  const tr = wlRefs?.tableHost.querySelector(`tr[data-key="${CSS.escape(key)}"]`);
  if (tr) {
    tr.classList.toggle("is-sel", s.has(key));
    const cb = tr.querySelector("input[type=checkbox]");
    if (cb) cb.checked = s.has(key);
  }
  renderBulk();
}

function renderBulk() {
  const host = wlRefs.bulk;
  host.textContent = "";
  const n = state.wl.sel.size;
  host.classList.toggle("on", n > 0);
  if (!n) return;
  const who = el("input", { class: "search-input", type: "text", placeholder: "Assign to…", "aria-label": "Assign selected to", list: "wl-people", maxlength: 80 });
  const status = el(
    "select",
    { class: "select", "aria-label": "Set status of selected", onchange: (e) => { if (e.target.value) bulkApply({ status: e.target.value }); } },
    el("option", { value: "" }, "Set status…"),
    ...Object.entries(WL_STATUS).map(([k, s]) => el("option", { value: k }, s.label)),
  );
  host.append(
    el("span", { class: "b-count" }, `${fmtInt(n)} selected`),
    status,
    el("form", { class: "b-assign", onsubmit: (e) => { e.preventDefault(); bulkApply({ assignee: who.value.trim() }); } }, who, el("button", { class: "btn", type: "submit" }, "Assign")),
    peopleList(),
    el("button", { class: "btn ghost", type: "button", onclick: () => { state.wl.sel.clear(); renderWlTable(); renderBulk(); } }, "Clear"),
  );
}

function peopleList() {
  const people = [...new Set(Object.values(work.data.items).map((x) => x.assignee).filter(Boolean))].sort();
  return el("datalist", { id: "wl-people" }, ...people.map((p) => el("option", { value: p })));
}

async function bulkApply(patch) {
  const keys = [...state.wl.sel];
  const now = new Date().toISOString();
  const changes = {};
  for (const k of keys) changes[k] = { ...(work.data.items[k] || {}), ...patch, updated: now };
  if (await work.put(changes)) toast(`Updated ${plural(keys.length, "denial")}`);
  state.wl.sel.clear();
  buildWlToolbar();
  refreshWorklist();
}

/* ------------------------------------------------------- denial drawer */

function openDenial(key) {
  const r = worklistRows().find((x) => x.it.key === key);
  if (!r) {
    toast("That denial isn’t in the data loaded now");
    return;
  }
  const existing = document.querySelector(".drawer");
  const prevFocus = existing ? null : document.activeElement;
  state.wl.open = key;
  let panel = existing;
  if (!panel) {
    const backdrop = el("div", { class: "drawer-backdrop", onclick: closeDenial });
    panel = el("aside", { class: "drawer", role: "dialog", "aria-modal": "true" });
    panel._prevFocus = prevFocus;
    document.body.append(backdrop, panel);
    document.body.classList.add("drawer-open");
  }
  panel.setAttribute("aria-label", `Denied claim ${r.it.claim}`);
  fillDrawer(panel, r);
  panel.scrollTop = 0;
  panel.querySelector(".drawer-close")?.focus({ preventScroll: true });
  if (wlRefs) {
    for (const tr of wlRefs.tableHost.querySelectorAll("tr.is-open")) tr.classList.remove("is-open");
    wlRefs.tableHost.querySelector(`tr[data-key="${CSS.escape(key)}"]`)?.classList.add("is-open");
  }
}

function closeDrawer() {
  const panel = document.querySelector(".drawer");
  if (!panel) return;
  const prev = panel._prevFocus;
  document.querySelector(".drawer-backdrop")?.remove();
  panel.remove();
  document.body.classList.remove("drawer-open");
  state.wl.open = null;
  for (const tr of document.querySelectorAll(".wl-table tr.is-open")) tr.classList.remove("is-open");
  prev?.focus?.({ preventScroll: true });
}

function closeDenial() {
  if (parseRoute().key) go("#/worklist");
  else closeDrawer();
}

function stepDenial(delta) {
  const list = wlRefs?.list || [];
  const i = list.findIndex((r) => r.it.key === state.wl.open);
  const next = list[i + delta];
  if (next) go(`#/worklist/${encodeURIComponent(next.it.key)}`);
}

function recoveryText(r) {
  const it = r.it;
  const h = (state.report.worklist.history || []).find((x) => x.payer_id === it.payer_id && x.category === it.category);
  const parts = [];
  if (h && h.denied) parts.push(`${r.payer} paid ${fmtInt(h.recovered)} of ${plural(h.denied, `earlier ${r.cat.label.toLowerCase()} denial`)} after they were worked (${fmtPct(h.recovered / h.denied, 0)}).`);
  else parts.push(`No settled ${r.cat.label.toLowerCase()} denials from ${r.payer} yet to learn from.`);
  parts.push(`The default for this cause is ${fmtPct(r.cat.base, 0)}; the estimate blends the two.`);
  if (it.repeat) parts.push("It was already denied once after a resubmission or appeal, which lowers the odds.");
  return parts.join(" ");
}

function fillDrawer(panel, r) {
  const it = r.it;
  const wl = state.report.worklist;
  panel.textContent = "";
  const list = wlRefs?.list || [];
  const idx = list.findIndex((x) => x.it.key === it.key);
  const reasonLabel = (k) => wl.reasons[k]?.label || "Adjustment reason";
  panel.appendChild(
    el(
      "div",
      { class: "drawer-head" },
      el("div", { class: "dh-badges" }, r.priority ? priorityBadge(r.priority) : null, statusPill(r), el("span", { class: "badge plain" }, r.cat.label)),
      el(
        "div",
        { class: "dh-nav" },
        el("button", { class: "icon-btn", type: "button", "aria-label": "Previous denial", title: "Previous (k)", disabled: idx <= 0 ? "" : null, onclick: () => stepDenial(-1) }, icon("left")),
        el("button", { class: "icon-btn", type: "button", "aria-label": "Next denial", title: "Next (j)", disabled: idx < 0 || idx >= list.length - 1 ? "" : null, onclick: () => stepDenial(1) }, icon("right")),
        el("button", { class: "icon-btn drawer-close", type: "button", "aria-label": "Close", title: "Close (Esc)", onclick: closeDenial }, icon("x")),
      ),
    ),
  );
  panel.appendChild(
    el(
      "div",
      { class: "dh-title" },
      el("h2", { class: "mono" }, it.claim),
      el("p", {}, el("a", { href: `#/payer/${encodeURIComponent(it.payer_id)}` }, r.payer), it.icn ? ` · payer claim ${it.icn}` : "", it.dos ? ` · seen ${fmtDate(it.dos)}` : "", ` · denied on the ${fmtDate(it.on)} remittance`),
    ),
  );

  const money = el(
    "div",
    { class: "dh-money" },
    el("div", {}, el("div", { class: "dm-value" }, fmtMoney(it.denied, { cents: true })), el("div", { class: "dm-sub" }, wholeClaim(it) ? "denied, the whole claim" : `denied of ${fmtMoney(it.billed, { cents: true })} billed · ${fmtMoney(it.paid, { cents: true })} paid`)),
    r.outcome && r.outcome.amount > 0
      ? el("div", {}, el("div", { class: "dm-value" }, fmtMoney(r.outcome.amount, { cents: true })), el("div", { class: "dm-sub" }, `paid later, on ${fmtDate(r.outcome.on)}`))
      : null,
    r.bucket === "resolved"
      ? null
      : el("div", {}, el("div", { class: "dm-value" }, fmtPct(it.likely, 0)), el("div", { class: "dm-sub" }, "likely to be recovered", el("br"), `about ${fmtMoney(r.expected)}`)),
    r.bucket === "resolved"
      ? null
      : el("div", { class: r.left < 0 ? "late" : r.left <= 14 ? "soon" : null }, el("div", { class: "dm-value" }, r.left < 0 ? icon("alert", "i sm") : r.left <= 14 ? icon("clock", "i sm") : null, r.left < 0 ? "Past" : fmtInt(r.left)), el("div", { class: "dm-sub" }, r.left < 0 ? `appeal deadline was ${fmtDate(isoDay(r.deadline))}` : `${r.left === 1 ? "day" : "days"} to appeal, by ${fmtDate(isoDay(r.deadline))}`)),
  );
  panel.appendChild(money);

  const o = r.outcome;
  if (o) {
    const next = o.next ? wl.items.find((x) => x.key === o.next) : null;
    const text =
      o.kind === "recovered"
        ? `Paid ${fmtMoney(o.amount, { cents: true })} on the ${fmtDate(o.on)} remittance, after a resubmission or appeal.`
        : o.kind === "partial"
          ? `Partly paid: ${fmtMoney(o.amount, { cents: true })} on the ${fmtDate(o.on)} remittance. Some lines are still denied.`
          : o.kind === "denied_again"
            ? `Decided again on the ${fmtDate(o.on)} remittance and denied again.`
            : `The original claim was paid ${fmtMoney(o.amount, { cents: true })} on ${fmtDate(o.on)}, so this duplicate needs no action.`;
    panel.appendChild(
      el(
        "div",
        { class: `dh-outcome ${WL_OUTCOME[o.kind].cls}` },
        icon(WL_OUTCOME[o.kind].icon, "i sm"),
        el("div", {}, el("strong", {}, WL_OUTCOME[o.kind].label, ". "), text, next ? el("div", {}, el("a", { href: `#/worklist/${encodeURIComponent(next.key)}` }, "Open the newer denial", icon("arrowRight", "i xs"))) : null),
      ),
    );
  }
  const d = it.drift ? driftById(it.drift) : null;
  if (d) {
    panel.appendChild(
      el(
        "a",
        { class: "dh-drift", href: `#/drift/${encodeURIComponent(d.id)}` },
        icon(KIND_ICON[d.kind] || "activity", "i sm"),
        el("span", {}, el("strong", {}, "Part of a payer change. "), d.headline),
        icon("arrowRight", "i sm"),
      ),
    );
  }
  const rule = it.rule ? ruleById(it.rule) : null;
  if (rule) {
    panel.appendChild(
      el(
        "a",
        { class: "dh-drift", href: ruleUrl(rule) },
        icon("flask", "i sm"),
        el("span", {}, el("strong", {}, "Matches a payer rule. "), rule.headline, " ", el("span", { class: "dh-ev" }, ruleEvidence(rule))),
        icon("arrowRight", "i sm"),
      ),
    );
  }

  // Why
  const why = el("section", { class: "dh-sec" }, el("h4", {}, "Why it was denied"));
  for (const l of it.lines) {
    why.appendChild(
      el(
        "div",
        { class: "dl" },
        el(
          "div",
          { class: "dl-top" },
          el("span", { class: "token" }, l.code + (l.mods ? `:${l.mods}` : "")),
          el("span", { class: "dl-name" }, wl.codes[l.code] || ""),
          el("span", { class: "dl-amt" }, `${fmtMoney(l.denied, { cents: true })} denied`, l.units && l.units !== 1 ? ` · ${fmtInt(l.units)} units` : "", l.paid ? ` · ${fmtMoney(l.paid, { cents: true })} paid` : ""),
        ),
        el("ul", { class: "dl-reasons" }, ...(l.reasons || []).map(([k, amt]) => el("li", {}, el("span", { class: "mono" }, k), el("span", {}, reasonLabel(k)), el("span", { class: "num" }, fmtMoney(amt, { cents: true }))))),
        l.remarks?.length ? el("ul", { class: "dl-remarks" }, ...l.remarks.map((rc) => el("li", {}, el("span", { class: "mono" }, rc), el("span", {}, wl.remarks[rc] || "Remark code")))) : null,
      ),
    );
  }
  if (it.also?.length) {
    why.appendChild(el("p", { class: "dl-also" }, "Billed on the same claim: ", ...it.also.flatMap(([code, mods, paid], i) => [i ? ", " : "", el("span", { class: "mono" }, code + (mods ? `:${mods}` : "")), paid > 0 ? ` (paid ${fmtMoney(paid, { cents: true })})` : " (not paid)"])));
  }
  panel.appendChild(why);

  // What to do
  const todo = el("section", { class: "dh-sec" }, el("h4", {}, "What to do"), el("p", { class: "dh-action" }, el("strong", {}, r.cat.action), el("span", { class: "faint" }, ` · usually ${r.cat.team}`)), el("p", {}, r.cat.detail));
  if (rule) {
    todo.appendChild(el("p", { class: "tip" }, icon("bulb", "i sm"), el("span", {}, el("strong", {}, "To stop it next time. "), rule.action)));
  } else if (it.category === "coding" && it.also?.length && it.lines.some((l) => (l.reasons || []).some(([k]) => /-(97|234|236|231)$/.test(k)))) {
    const with_ = it.also.map((a) => a[0]).join(", ");
    todo.appendChild(el("p", { class: "tip" }, icon("bulb", "i sm"), el("span", {}, `Billed with ${with_} on the same claim. If the services were separate (different time blocks or body areas), a corrected claim with modifier 59 or XE, XP, XS, XU is the usual fix.`)));
  }
  todo.appendChild(el("p", { class: "faint small" }, el("strong", {}, "Recovery estimate. "), recoveryText(r)));
  panel.appendChild(todo);

  // Work it
  const rec = work.data.items[it.key] || {};
  const save = async (patch, msg) => {
    const next = { ...(work.data.items[it.key] || {}), ...patch, updated: new Date().toISOString() };
    if (await work.put({ [it.key]: next })) {
      if (msg) toast(msg);
      refreshWorklist();
      const row = worklistRows().find((x) => x.it.key === it.key);
      if (row && document.body.contains(panel)) fillDrawer(panel, row);
    }
  };
  const statusSeg = el(
    "div",
    { class: "seg wrap-seg", role: "group", "aria-label": "Status" },
    ...Object.entries(WL_STATUS).map(([k, s]) => el("button", { type: "button", "aria-pressed": (rec.status || "open") === k ? "true" : "false", onclick: () => save({ status: k }, `Marked ${s.label.toLowerCase()}`) }, s.label)),
  );
  const who = el("input", { class: "search-input", type: "text", value: rec.assignee || "", placeholder: "Unassigned", "aria-label": "Assigned to", list: "wl-people", maxlength: 80, onchange: (e) => save({ assignee: e.target.value.trim() }, e.target.value.trim() ? `Assigned to ${e.target.value.trim()}` : "Unassigned") });
  const note = el("textarea", { class: "note-input", rows: 3, placeholder: "Add a note: who you called, what you sent, reference numbers…", "aria-label": "New note", maxlength: 4000 });
  const notes = (rec.notes || []).slice().reverse();
  const workSec = el(
    "section",
    { class: "dh-sec dh-work" },
    el("h4", {}, "Work it"),
    o ? el("p", { class: "faint small" }, "The outcome above comes from the remittances. You can still record what you did.") : null,
    el("label", { class: "fld" }, el("span", {}, "Status"), statusSeg),
    el("label", { class: "fld" }, el("span", {}, "Assigned to"), who, peopleList()),
    el(
      "form",
      { class: "fld", onsubmit: (e) => { e.preventDefault(); const t = note.value.trim(); if (!t) return; save({ notes: [...(rec.notes || []), { at: new Date().toISOString(), text: t }] }, "Note added"); } },
      el("span", {}, "Notes"),
      note,
      el("div", { class: "btn-row" }, el("button", { class: "btn", type: "submit" }, icon("check", "i sm"), "Add note"), el("span", { class: "faint small" }, work.where())),
    ),
    notes.length
      ? el(
          "ol",
          { class: "notes-list" },
          ...notes.map((n) =>
            el(
              "li",
              {},
              el("div", { class: "n-meta" }, new Date(n.at).toLocaleString(undefined, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" }), el("button", { class: "linkish", type: "button", onclick: () => save({ notes: (rec.notes || []).filter((x) => x !== n) }, "Note removed") }, "Remove")),
              el("p", {}, n.text),
            ),
          ),
        )
      : null,
  );
  panel.appendChild(workSec);
  panel.appendChild(
    el(
      "div",
      { class: "dh-foot" },
      el("button", { class: "btn primary", type: "button", onclick: async () => toast((await copyText(appealLetter(r))) ? `${r.cat.kind === "correct" ? "Cover letter" : "Appeal letter"} copied. Fill in the bracketed parts.` : "Copy was blocked by the browser") }, icon("copy", "i sm"), r.cat.kind === "correct" ? "Copy cover letter" : "Copy appeal letter"),
      el("button", { class: "btn", type: "button", onclick: async () => toast((await copyText(denialSummary(r))) ? "Claim summary copied" : "Copy was blocked by the browser") }, icon("copy", "i sm"), "Copy summary"),
    ),
  );
}

function denialSummary(r) {
  const it = r.it;
  const wl = state.report.worklist;
  const out = [
    `Claim ${it.claim}${it.icn ? ` (payer claim ${it.icn})` : ""} · ${r.payer}`,
    `Date of service: ${it.dos ? fmtDate(it.dos) : "not given"} · denied on the ${fmtDate(it.on)} remittance`,
    `Denied: ${fmtMoney(it.denied, { cents: true })} of ${fmtMoney(it.billed, { cents: true })} billed`,
    ...it.lines.map((l) => `- ${l.code}${l.mods ? `:${l.mods}` : ""}: ${(l.reasons || []).map(([k]) => `${k} ${wl.reasons[k]?.label || ""}`).join("; ")}${l.remarks?.length ? ` · ${l.remarks.join(", ")}` : ""}`),
    `Cause: ${r.cat.label} (${r.cat.team}). Next step: ${r.cat.action}.`,
    r.bucket === "resolved" ? "" : `Appeal deadline: ${fmtDate(isoDay(r.deadline))} (${leftText(r.left).toLowerCase()})`,
  ];
  return out.filter(Boolean).join("\n");
}

function appealLetter(r) {
  const it = r.it;
  const wl = state.report.worklist;
  const services = it.lines.map((l) => `  ${l.code}${l.mods ? `-${l.mods.replace(/:/g, "-")}` : ""}  ${fmtMoney(l.billed, { cents: true })} billed, denied ${(l.reasons || []).map(([k]) => `${k} (${wl.reasons[k]?.label || "see remittance"})`).join(", ")}`);
  const body = {
    auth: "Authorization for this service [was obtained on DATE, number NUMBER / is requested retroactively because REASON]. Please apply it and reprocess the claim.",
    eligibility: "The patient had active coverage with your plan on the date of service, as the enclosed eligibility response shows. Please reprocess the claim.",
    cob: "Your plan is [primary / secondary] for this patient on the date of service. The other payer's explanation of benefits is enclosed. Please reprocess the claim accordingly.",
    coding: "The services billed were distinct and separately identifiable: they were performed [in separate time blocks / on separate body areas], as the enclosed treatment notes show. [We have appended modifier 59 / XE / XP / XS / XU to indicate this.] Please process the corrected line(s).",
    info: "We have corrected the missing or invalid information [describe the correction]. Please process the corrected claim.",
    necessity: "The service was medically necessary, as documented in the enclosed plan of care and visit notes, and meets the criteria of your policy [policy name or number]. Please reconsider the denial.",
    noncovered: "We believe this service is covered under the patient's plan [explain the benefit]. Please review the denial.",
    limits: "The patient had not reached the plan's limit for this service on the date of service [explain the count]. Please review the denial.",
    timely: "The claim was first submitted on [DATE], within your filing limit, as the enclosed clearinghouse acceptance report shows. Please reprocess the claim.",
    duplicate: "This claim is not a duplicate: [explain how it differs from the earlier claim, or that the earlier claim was not paid]. Please reprocess it.",
    provider: "The rendering provider [NAME, NPI] was enrolled and in network with your plan on the date of service (effective [DATE]). Please reprocess the claim.",
    other: "We believe this denial was made in error because [explain]. Please review and reprocess the claim.",
  }[it.category] || "We believe this denial was made in error because [explain]. Please review and reprocess the claim.";
  return [
    "[Date]",
    "",
    r.payer,
    "Appeals / Provider Disputes",
    "[Payer appeals address]",
    "",
    r.cat.kind === "correct" ? "Re: Corrected claim" : "Re: Request for reconsideration",
    "Patient: [Patient name]    Member ID: [Member ID]",
    `Payer claim number: ${it.icn || "[number]"}    Our claim number: ${it.claim}`,
    `Date of service: ${it.dos ? fmtDate(it.dos, "long") : "[date]"}    Remittance date: ${fmtDate(it.on, "long")}`,
    `Amount denied: ${fmtMoney(it.denied, { cents: true })}`,
    "",
    "Service(s):",
    ...services,
    "",
    "To whom it may concern,",
    "",
    r.cat.kind === "correct" ? `Enclosed is a corrected claim for the denial above. ${body}` : `We are requesting reconsideration of the denial above. ${body}`,
    "",
    `Please reprocess the claim and issue payment of ${fmtMoney(it.denied, { cents: true })}.`,
    "",
    "Enclosures: [remittance advice, claim, supporting documentation]",
    "",
    "Sincerely,",
    "",
    "[Name, title]",
    "[Practice name · NPI · phone]",
  ].join("\n");
}

/* ------------------------------------------------------- export, settings */

function exportWorklist() {
  const list = wlSorted(wlFiltered(worklistRows()));
  const wl = state.report.worklist;
  const esc = (v) => `"${String(v ?? "").replace(/"/g, '""')}"`;
  const rows = [["priority", "claim", "payer_claim_id", "payer", "date_of_service", "denied_on", "appeal_deadline", "days_left", "codes", "reasons", "remarks", "cause", "team", "next_step", "billed", "denied", "likely_recovery", "expected", "status", "assignee", "outcome", "outcome_date", "recovered", "last_note"]];
  for (const r of list) {
    const it = r.it;
    const last = r.rec?.notes?.length ? r.rec.notes[r.rec.notes.length - 1].text : "";
    rows.push([
      r.priority ? WL_PRIORITY[r.priority].label : "",
      it.claim,
      it.icn,
      r.payer,
      it.dos || "",
      it.on,
      isoDay(r.deadline),
      r.bucket === "resolved" ? "" : r.left,
      it.lines.map((l) => l.code + (l.mods ? `:${l.mods}` : "")).join(" "),
      [...new Set(it.lines.flatMap((l) => (l.reasons || []).map((x) => x[0])))].map((k) => `${k} ${wl.reasons[k]?.label || ""}`.trim()).join("; "),
      [...new Set(it.lines.flatMap((l) => l.remarks || []))].join(" "),
      r.cat.label,
      r.cat.team,
      r.cat.action,
      it.billed.toFixed(2),
      it.denied.toFixed(2),
      it.likely.toFixed(2),
      r.expected.toFixed(2),
      (WL_STATUS[r.status] || WL_STATUS.open).label,
      r.rec?.assignee || "",
      r.outcome ? WL_OUTCOME[r.outcome.kind].label : "",
      r.outcome?.on || "",
      r.outcome?.amount ? r.outcome.amount.toFixed(2) : "",
      last,
    ]);
  }
  const blob = new Blob(["\ufeff" + rows.map((row) => row.map(esc).join(",")).join("\r\n")], { type: "text/csv;charset=utf-8" });
  const a = el("a", { href: URL.createObjectURL(blob), download: `denial-worklist-${isoDay(wlAsOf())}.csv` });
  document.body.appendChild(a);
  a.click();
  a.remove();
  toast(`Exported ${plural(list.length, "denial")}`);
}

function openWlSettings() {
  if (document.querySelector(".modal-backdrop")) return;
  const prevFocus = document.activeElement;
  const s = work.data.settings;
  const payers = state.report.payers;
  const close = () => { backdrop.remove(); prevFocus?.focus?.(); };
  const days = el("input", { class: "search-input num-input", type: "number", min: 1, max: 3650, value: s.appeal_days, "aria-label": "Default appeal window in days", required: "" });
  const per = payers.map((p) => ({ p, input: el("input", { class: "search-input num-input", type: "number", min: 1, max: 3650, placeholder: String(s.appeal_days), value: s.payer_days[p.id] || "", "aria-label": `Appeal window for ${p.name}` }) }));
  days.addEventListener("input", () => { for (const x of per) x.input.placeholder = days.value || "90"; });
  let armed = false;
  const clearBtn = el("button", { class: "btn ghost danger", type: "button", onclick: async () => {
    if (!armed) { armed = true; clearBtn.textContent = "Click again to clear every status, assignee and note"; return; }
    const items = Object.fromEntries(Object.keys(work.data.items).map((k) => [k, null]));
    if (await work.put(items)) toast("Saved work cleared");
    close();
    render({ keepScroll: true });
  } }, "Clear saved work");
  const form = el(
    "form",
    { class: "modal", role: "dialog", "aria-modal": "true", "aria-label": "Appeal windows", onsubmit: async (e) => {
      e.preventDefault();
      const d = Math.round(Number(days.value));
      if (!(d >= 1 && d <= 3650)) { days.focus(); return; }
      const payer_days = {};
      for (const { p, input } of per) { const v = Math.round(Number(input.value)); if (input.value !== "" && v >= 1 && v <= 3650 && v !== d) payer_days[p.id] = v; }
      if (await work.put({}, { ...work.data.settings, appeal_days: d, payer_days })) toast("Appeal windows saved");
      close();
      render({ keepScroll: true });
    } },
    el("div", { class: "modal-head" }, el("h3", {}, "Appeal windows"), el("button", { class: "icon-btn", type: "button", "aria-label": "Close", onclick: close }, icon("x"))),
    el("p", { class: "muted" }, "Days from the denial’s remittance date to the appeal deadline. Payers and contracts differ, and many allow 90 to 180 days; check yours. The default is deliberately on the short side."),
    el("label", { class: "fld row" }, el("span", {}, "Every payer, unless set below"), days, el("span", { class: "faint" }, "days")),
    el("div", { class: "per-payer" }, ...per.map(({ p, input }) => el("label", { class: "fld row" }, el("span", {}, p.name), input, el("span", { class: "faint" }, "days")))),
    el("p", { class: "faint small" }, icon(work.backend === "server" ? "database" : "lock", "i xs"), " ", work.where(), "."),
    el("div", { class: "modal-foot" }, clearBtn, el("span", { style: { flex: 1 } }), el("button", { class: "btn", type: "button", onclick: close }, "Cancel"), el("button", { class: "btn primary", type: "submit" }, "Save")),
  );
  const backdrop = el("div", { class: "modal-backdrop", onclick: (e) => { if (e.target === backdrop) close(); }, onkeydown: (e) => { if (e.key === "Escape") { e.preventDefault(); close(); } } }, form);
  document.body.appendChild(backdrop);
  days.focus();
  days.select();
}

/* ------------------------------------------------- hooks elsewhere in the UI */

function worklistStrip() {
  if (!state.report.worklist) return null;
  const { todo, soon } = worklistSummary();
  const expected = sumOf(todo, (r) => r.expected);
  return el(
    "a",
    { class: "card wl-strip", href: "#/worklist" },
    el("span", { class: "ws-icon" }, icon("table")),
    el(
      "span",
      { class: "ws-text" },
      el("strong", {}, todo.length ? `${plural(todo.length, "denied claim")} to work` : "No denials waiting to be worked"),
      el("span", {}, todo.length ? `${fmtMoney(sumOf(todo, (r) => r.it.denied))} denied · about ${fmtMoney(expected)} recoverable · ${fmtInt(soon.length)} due in 14 days` : "Open the worklist to see resolved and past-deadline denials"),
    ),
    el("span", { class: "btn" }, "Open worklist", icon("arrowRight", "i sm")),
  );
}

function driftWorklistLink(d) {
  if (!state.report.worklist) return null;
  const rows = worklistRows().filter((r) => r.it.drift === d.id);
  if (!rows.length) return null;
  const todo = rows.filter((r) => r.bucket === "todo");
  return el(
    "button",
    { class: "dh-drift as-btn", type: "button", onclick: () => { Object.assign(state.wl, { view: "all", drift: d.id, rule: null, payer: "all", cat: "all", team: "all", who: "all", q: "", shown: 50 }); go("#/worklist"); } },
    icon("table", "i sm"),
    el("span", {}, el("strong", {}, `${plural(rows.length, "denied claim")} from this change are in the worklist. `), todo.length ? `${fmtInt(todo.length)} still to work, ${fmtMoney(sumOf(todo, (r) => r.it.denied))} denied.` : "None left to work."),
    icon("arrowRight", "i sm"),
  );
}

/* ================================================================= rules */

const RULE_SORTS = {
  monthly: "Payments at stake",
  rate: "Denial rate",
  denied: "Most denials",
  recent: "Most recent",
};
const COND_ICON = { code: "file", family: "grid", with: "copy", mod: "check", lacks: "ban", units: "up", lag: "clock" };

const ruleBook = () => state.report.rules || null;
const ruleList = () => ruleBook()?.rules || [];
const ruleById = (id) => ruleList().find((r) => r.id === id);
const ruleUrl = (r) => `#/rules/${encodeURIComponent(r.id)}`;

function ruleWork(r) {
  if (!state.report.worklist) return { all: [], todo: [] };
  const all = worklistRows().filter((w) => w.it.rule === r.id);
  return { all, todo: all.filter((w) => w.bucket === "todo") };
}

function ruleEvidence(r) {
  return `Denied ${fmtPct(r.rate, 0)} of the time (${fmtInt(r.denied)} of ${fmtInt(r.matched)})${r.fix ? `; ${r.fix.label.charAt(0).toLowerCase()}${r.fix.label.slice(1)}, ${fmtPct(r.fix.rate, 0)}` : ""}.`;
}

function rulesFiltered() {
  const f = state.rules;
  const q = f.q.trim().toLowerCase();
  const list = ruleList().filter((r) => {
    if (f.payer !== "all" && r.payer_id !== f.payer) return false;
    if (f.cat !== "all" && r.category !== f.cat) return false;
    if (q) {
      const hay = [r.headline, r.carc, r.carc_label, r.payer, r.action, ...r.conditions.map((c) => c.label)].join(" ").toLowerCase();
      if (!q.split(/\s+/).every((t) => hay.includes(t))) return false;
    }
    return true;
  });
  const by = {
    monthly: (a, b) => b.monthly - a.monthly,
    rate: (a, b) => b.rate - a.rate,
    denied: (a, b) => b.denied - a.denied,
    recent: (a, b) => b.last_seen.localeCompare(a.last_seen) || b.monthly - a.monthly,
  };
  return list.sort(by[f.sort] || by.monthly);
}

let rulesRefs = null;

function rulesPage(route) {
  const book = ruleBook();
  const r = state.report;
  const page = el("main", { class: "page", id: "main" });
  const rules = book?.rules || [];
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("flask", "i sm"), "Denial rules"),
        el("h1", {}, "Why payers ", el("em", {}, "deny"), "."),
        el("p", {}, "Patterns mined from every denial: what each payer denies, the billing detail that sets it off, and what the claims it paid did differently. A rule is kept only when each condition clearly separates denied lines from paid ones and the pattern is too strong to be chance."),
        el("p", { class: "source-line" }, icon("database", "i sm"), `Learned from ${fmtInt(r.meta.lines)} service lines, first decisions only`, book?.as_of ? ` · through ${fmtDate(book.as_of, "long")}` : ""),
      ),
      rules.length
        ? el(
            "div",
            { class: "btn-row" },
            el("a", { class: "btn primary", href: "#/check" }, icon("shield", "i sm"), "Check claims against these"),
            el("button", { class: "btn", type: "button", onclick: copyChecklist }, icon("copy", "i sm"), "Copy billing checklist"),
            el("button", { class: "btn", type: "button", onclick: exportRules }, icon("download", "i sm"), "Export CSV"),
          )
        : null,
    ),
  );
  if (!book) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "No rules in this report"), el("p", {}, "This report was made by an older version of Payer Drift.")));
    return page;
  }
  const todo = [...new Map(rules.flatMap((x) => ruleWork(x).todo).map((w) => [w.it.key, w])).values()];
  const payers = new Set(rules.map((x) => x.payer_id)).size;
  const share = book.denied_12m > 0 ? book.explained_12m / book.denied_12m : 0;
  const tile = (label, ic, value, small, sub) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, sub));
  page.appendChild(
    el(
      "section",
      { class: "kpis", "aria-label": "Rule figures" },
      tile("Rules found", "flask", fmtInt(rules.length), null, rules.length ? `Across ${plural(payers, "payer")}` : "Not enough repeated denials yet"),
      tile("Denials explained", "checkCircle", book.denied_12m > 0 ? fmtPct(share, 0) : "—", null, book.denied_12m > 0 ? `${fmtMoney(book.explained_12m)} of ${fmtMoney(book.denied_12m)} denied in 12 months` : "No denials in the last 12 months"),
      tile("Payments at stake", "dollar", fmtMoney(sumOf(rules, (x) => x.monthly)), "/ month", "What denials matching these rules would have paid"),
      tile("Matching denials to work", "table", fmtInt(todo.length), null, todo.length ? `${fmtMoney(sumOf(todo, (w) => w.it.denied))} denied, open in the worklist` : "None open in the worklist"),
    ),
  );
  if (!rules.length) {
    page.appendChild(
      el(
        "div",
        { class: "card empty-state" },
        el("h2", {}, "No payer rules yet"),
        el("p", {}, "A rule needs at least 8 denials with the same reason from one payer that a billing detail explains: a code, a code billed alongside, a missing modifier, the number of units or the time to decision. Add more remittance history and patterns will show up here."),
      ),
    );
    return page;
  }
  const toolbar = el("div", { class: "toolbar", role: "group", "aria-label": "Rule filters" });
  const listHost = el("section", { class: "rules-list", "aria-label": "Payer rules" });
  page.append(toolbar, listHost);
  rulesRefs = { page, toolbar, listHost };
  buildRulesToolbar();
  renderRules();
  if (route.id) requestAnimationFrame(() => focusRule(route.id));
  return page;
}

function buildRulesToolbar() {
  const host = rulesRefs.toolbar;
  const f = state.rules;
  const rules = ruleList();
  const opt = (v, label) => el("option", { value: v }, label);
  const sel = (label, key, options) => {
    const s = el("select", { class: "select", "aria-label": label, onchange: (e) => { state.rules[key] = e.target.value; renderRules(); } }, ...options);
    s.value = f[key];
    return s;
  };
  const payers = state.report.payers.filter((p) => rules.some((x) => x.payer_id === p.id));
  const cats = [...new Set(rules.map((x) => x.category))].map((id) => wlCategory(id));
  const search = el("input", { class: "search-input", type: "search", placeholder: "Code, modifier, reason…", "aria-label": "Search rules", value: f.q, oninput: (e) => { state.rules.q = e.target.value; renderRules(); } });
  host.append(
    sel("Filter by payer", "payer", [opt("all", "All payers"), ...payers.map((p) => opt(p.id, p.name))]),
    sel("Filter by cause", "cat", [opt("all", "All causes"), ...cats.map((c) => opt(c.id, c.label))]),
    sel("Sort", "sort", Object.entries(RULE_SORTS).map(([k, label]) => opt(k, `Sort: ${label}`))),
    el("div", { class: "search-wrap" }, icon("search", "i sm"), search),
  );
  rulesRefs.search = search;
}

function renderRules() {
  if (!rulesRefs) return;
  const host = rulesRefs.listHost;
  host.textContent = "";
  const list = rulesFiltered();
  if (!list.length) {
    host.appendChild(el("div", { class: "card wl-empty" }, icon("search"), el("p", {}, "No rules match these filters.")));
    return;
  }
  host.append(...list.map(ruleCard));
}

function ruleCard(r) {
  const cat = wlCategory(r.category);
  const w = ruleWork(r);
  const drift = r.drift ? driftById(r.drift) : null;
  const ev = [
    { label: el("b", {}, "Billed as in the rule"), t: r, main: true },
    r.fix ? { label: el("span", { class: "ev-fix" }, icon("check", "i xs"), r.fix.label), t: r.fix, fix: true } : null,
    r.contrast && !(r.fix && r.fix.n === r.contrast.n && r.fix.k === r.contrast.k) ? { label: r.contrast.label, t: r.contrast } : { label: r.rest.label, t: r.rest },
    r.others ? { label: r.others.label, t: r.others } : null,
  ].filter(Boolean);
  const k = (t) => t.k ?? t.denied;
  const n = (t) => t.n ?? t.matched;
  const evidence = el(
    "div",
    { class: "rule-ev", role: "table", "aria-label": `How often ${r.payer} denies with ${r.carc}` },
    el("div", { class: "ev-row ev-head", role: "row" }, el("span", { role: "columnheader" }, "Lines"), el("span", { role: "columnheader", "aria-hidden": "true" }), el("span", { role: "columnheader", class: "num" }, "Denied"), el("span", { role: "columnheader", class: "num" }, "Of")),
    ...ev.map((e) =>
      el(
        "div",
        { class: `ev-row${e.main ? " main" : ""}${e.fix ? " fix" : ""}`, role: "row" },
        el("span", { class: "ev-label", role: "cell" }, e.label),
        el("span", { class: "ev-bar", role: "cell", "aria-hidden": "true" }, el("i", { style: { width: `${Math.max(e.t.rate > 0 ? 0.8 : 0, e.t.rate * 100)}%` } })),
        el("span", { class: "ev-rate", role: "cell" }, fmtPct(e.t.rate, e.t.rate > 0 && e.t.rate < 0.1 ? 1 : 0)),
        el("span", { class: "ev-n", role: "cell" }, `${fmtInt(k(e.t))} of ${fmtInt(n(e.t))}`),
      ),
    ),
  );
  const recent = r.recent.n
    ? `${fmtInt(r.recent.k)} of ${fmtInt(r.recent.n)} denied`
    : "No matching claims";
  const workBtn = w.all.length
    ? el(
        "button",
        { class: "btn", type: "button", onclick: () => { Object.assign(state.wl, { view: w.todo.length ? "todo" : "all", rule: r.id, drift: null, payer: "all", cat: "all", team: "all", who: "all", q: "", shown: 50 }); go("#/worklist"); } },
        icon("table", "i sm"),
        w.todo.length ? `Work ${plural(w.todo.length, "denial")}` : `See ${plural(w.all.length, "denial")}`,
      )
    : null;
  const examples = r.examples.map((x) => {
    const key = `${r.payer_id}|${x.claim}|${x.remit}`;
    const inList = state.report.worklist && worklistRows().some((row) => row.it.key === key);
    return el(
      "tr",
      {},
      el("td", {}, inList ? el("a", { href: `#/worklist/${encodeURIComponent(key)}`, class: "mono" }, x.claim) : el("span", { class: "mono" }, x.claim)),
      el("td", {}, x.dos ? fmtDate(x.dos) : "—"),
      el("td", {}, fmtDate(x.remit)),
      el("td", {}, el("span", { class: "mono" }, x.code + (x.mods ? `:${x.mods}` : "")), x.units && x.units !== 1 ? el("span", { class: "faint" }, ` × ${fmtInt(x.units)}`) : null),
      el("td", { class: "num" }, fmtMoney(x.billed, { cents: true })),
      el("td", { class: "num" }, fmtMoney(x.denied, { cents: true })),
    );
  });
  return el(
    "article",
    { class: "card rule", "data-id": r.id, id: `rule-${r.id.replace(/[^A-Za-z0-9]+/g, "-")}` },
    el(
      "div",
      { class: "rule-main" },
      el(
        "div",
        { class: "rule-top" },
        el("a", { class: "rt-payer", href: `#/payer/${encodeURIComponent(r.payer_id)}` }, icon("building", "i xs"), r.payer),
        el("span", { class: "faint" }, "·"),
        el("span", {}, cat.label),
        el("span", { class: "faint" }, "·"),
        el("span", { class: "token", title: r.carc_label }, r.carc),
        el("span", { class: "rt-carc" }, r.carc_label),
      ),
      headlineNode(r, "h2"),
      el("div", { class: "conds", "aria-label": "Conditions" }, ...r.conditions.map((c) => el("span", { class: `cond ${c.kind}` }, icon(COND_ICON[c.kind] || "info", "i xs"), c.label))),
      evidence,
      el("div", { class: "rule-fix" }, icon("bulb", "i sm"), el("p", {}, el("b", {}, "Fix. "), r.action)),
    ),
    el(
      "aside",
      { class: "rule-side" },
      el("div", {}, el("div", { class: "rs-money" }, fmtMoney(r.monthly), el("small", {}, "/ month")), el("div", { class: "rs-sub" }, "in payments at stake")),
      el(
        "dl",
        { class: "rs-facts" },
        el("div", {}, el("dt", {}, "Denied"), el("dd", {}, `${plural(r.denied, "line")}`)),
        el("div", {}, el("dt", {}, "Billed charges"), el("dd", {}, fmtMoney(r.denied_amount))),
        el("div", {}, el("dt", {}, "Last 90 days"), el("dd", {}, recent)),
        el("div", {}, el("dt", {}, "Last seen"), el("dd", {}, fmtDate(r.last_seen))),
        el("div", { title: `${fmtPct(r.rest.rate, 1)} of ${r.payer}'s other lines are denied with ${r.carc}` }, el("dt", {}, "Vs. other lines"), el("dd", {}, r.rest.rate > 0 ? (r.rate / r.rest.rate >= 100 ? "Over 100× as often" : `${fmtInt(Math.round(r.rate / r.rest.rate))}× as often`) : "Only here")),
      ),
      el("div", { class: "rs-actions" }, workBtn, drift ? el("a", { class: "btn ghost", href: `#/drift/${encodeURIComponent(drift.id)}` }, icon("activity", "i sm"), "See the change") : null),
    ),
    el(
      "details",
      { class: "rule-more" },
      el("summary", {}, icon("right", "i xs"), "Examples and method"),
      el(
        "div",
        { class: "rm-body" },
        el("p", { class: "rm-method" }, r.method),
        examples.length
          ? el(
              "div",
              { class: "table-x" },
              el(
                "table",
                { class: "data-table" },
                el("thead", {}, el("tr", {}, el("th", {}, "Claim"), el("th", {}, "Service"), el("th", {}, "Decided"), el("th", {}, "Line"), el("th", { class: "num" }, "Billed"), el("th", { class: "num" }, "Denied"))),
                el("tbody", {}, ...examples),
              ),
            )
          : null,
      ),
    ),
  );
}

function focusRule(id) {
  const card = rulesRefs?.listHost.querySelector(`[data-id="${CSS.escape(id)}"]`);
  if (!card) return;
  card.scrollIntoView({ block: "start", behavior: state.reduceMotion ? "auto" : "smooth" });
  card.classList.add("flash");
  setTimeout(() => card.classList.remove("flash"), 2200);
}

function checklistText() {
  const book = ruleBook();
  const by = new Map();
  for (const r of ruleList()) {
    if (!by.has(r.payer)) by.set(r.payer, []);
    by.get(r.payer).push(r);
  }
  const lines = [`Payer rules to check before billing (Payer Drift, through ${fmtDate(book.as_of, "long")})`, ""];
  for (const [payer, list] of by) {
    lines.push(payer);
    for (const r of list) {
      lines.push(`  - ${r.scope}: denied with ${r.carc} ${fmtPct(r.rate, 0)} of the time${r.since ? ` since ${fmtDate(r.since, "long")}` : ""}.`);
      lines.push(`    Fix: ${r.action}`);
    }
    lines.push("");
  }
  return lines.join("\n").trimEnd();
}

async function copyChecklist() {
  if (await copyText(checklistText())) toast("Billing checklist copied");
}

function exportRules() {
  const esc = (v) => {
    const s = String(v ?? "");
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const head = ["payer", "payer_id", "reason", "applies_to", "since", "lines", "denied", "denial_rate", "rate_elsewhere_at_payer", "fix_evidence", "payments_at_stake_per_month", "billed_denied", "last_seen", "fix"];
  const rows = ruleList().map((r) => [
    r.payer,
    r.payer_id,
    r.carc,
    r.scope,
    r.since || "",
    r.matched,
    r.denied,
    r.rate.toFixed(4),
    r.rest.rate.toFixed(4),
    r.fix ? `${r.fix.label}: ${r.fix.k} of ${r.fix.n} denied` : "",
    r.monthly.toFixed(2),
    r.denied_amount.toFixed(2),
    r.last_seen,
    r.action,
  ]);
  const csv = [head, ...rows].map((row) => row.map(esc).join(",")).join("\n");
  const a = el("a", { href: URL.createObjectURL(new Blob([csv], { type: "text/csv" })), download: "payer-rules.csv" });
  document.body.appendChild(a);
  a.click();
  setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 60000);
}

function payerRulesCard(p) {
  const list = ruleList().filter((r) => r.payer_id === p.id);
  if (!ruleBook()) return null;
  return el(
    "section",
    { class: "card", style: { marginTop: "18px" } },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Denial rules"), el("p", { class: "card-sub" }, list.length ? `${plural(list.length, "pattern")} this payer denies by` : "No steady pattern found in this payer's denials."))),
    list.length
      ? el(
          "div",
          { class: "mini-drifts" },
          ...list.map((r) => el("a", { class: "mini-drift", href: ruleUrl(r) }, el("span", { class: "mr-icon" }, icon("flask", "i sm")), el("span", {}, el("div", { class: "t" }, r.headline), el("div", { class: "faint", style: { fontSize: "12px", marginTop: "4px" } }, `${fmtPct(r.rate, 0)} denied vs ${fmtPct(r.rest.rate, 1)} otherwise · ${fmtMoney(r.monthly)}/mo`)))),
        )
      : null,
  );
}

function driftRuleLink(d) {
  const r = ruleList().find((x) => x.drift === d.id);
  if (!r) return null;
  return el(
    "a",
    { class: "dh-drift as-btn", href: ruleUrl(r) },
    icon("flask", "i sm"),
    el("span", {}, el("strong", {}, "The pattern behind it: "), `${r.scope}. ${ruleEvidence(r)}`),
    icon("arrowRight", "i sm"),
  );
}

/* ========================================================= underpayments */

let upRefs = null;
let upCache = null;

const UP_CAUSE = {
  rate: { label: "Wrong rate", icon: "dollar" },
  old_rate: { label: "Old contract rates", icon: "clock" },
  units: { label: "Units cut", icon: "grid" },
  reduction: { label: "Reduction", icon: "down" },
  fee_cut: { label: "Fee cut", icon: "down" },
  recoded: { label: "Paid as another code", icon: "copy" },
  other: { label: "Other rates", icon: "info" },
};
const UP_VIEWS = { open: "Recoverable", past: "Past window", all: "All" };
const NEEDS_REMITTANCES = "A fee schedule is compared with your own remittances: add it together with your 835s or remittance CSV, or add those on the Data page first.";

const underpaid = () => state.report.underpaid || null;
const upPatterns = () => underpaid()?.patterns || [];
const upUrl = (p) => `#/underpaid/${encodeURIComponent(p.id)}`;
const payerName = (id) => payerById(id)?.name || id;
const upCause = (l) => {
  const c = underpaid().patterns[l.pattern]?.cause;
  return c === "other" ? "rate" : c;
};
const cents = (v) => fmtMoney(v, { cents: true });

// Days left to ask the payer to reprocess, counted from the remittance with
// the appeal window set on the worklist.
const upLeft = (c) => Math.round((toMs(c.remit) + appealDays(c.payer_id) * DAY - wlAsOf()) / DAY);

function upRows() {
  const u = underpaid();
  if (!u) return [];
  const key = `${wlAsOf()}|${work.data.settings.appeal_days}|${JSON.stringify(work.data.settings.payer_days)}`;
  if (upCache?.u === u && upCache.key === key) return upCache.rows;
  const rows = u.claims.map((c) => ({ c, left: upLeft(c), pats: [...new Set(c.lines.map((l) => l.pattern))] }));
  upCache = { u, key, rows };
  return rows;
}

// One sentence per line: the rate it was held to, where that came from, and
// what the payer allowed.
function upWhy(c, l) {
  const u = underpaid();
  const payer = payerName(c.payer_id);
  const file = u.coverage.files.length === 1 ? u.coverage.files[0] : "the fee schedule";
  const src =
    l.basis === "contract"
      ? `Contract: ${cents(l.rate)} per unit${l.from ? ` from ${fmtDate(l.from, "long")}` : ""}${l.row ? ` (${file}, row ${l.row})` : ""}`
      : l.cut_on
        ? `${payer}’s rate before ${fmtDate(l.cut_on, "long")}: ${cents(l.rate)} per unit`
        : `${payer}’s usual rate: ${cents(l.rate)} per unit`;
  const cause = upCause(l);
  const what =
    l.units_paid != null
      ? `Allowed ${cents(l.allowed)} for ${fmtInt(l.units_paid)} of ${fmtInt(l.units)} units`
      : cause === "old_rate"
        ? `Allowed ${cents(l.allowed / l.units)} per unit, the rate before ${fmtDate(l.from, "long")}`
        : cause === "reduction"
          ? `Allowed ${cents(l.allowed)} after a multiple-procedure reduction`
          : cause === "recoded"
            ? `Paid as ${l.paid_as}: allowed ${cents(l.allowed / l.units)} per unit`
            : `Allowed ${cents(l.allowed / l.units)} per unit`;
  return `${src}. ${what}.`;
}

// What one pattern adds up to, code by code, and how much is still inside
// the appeal window.
function upStats(i) {
  const codes = new Map();
  let open = 0, openClaims = 0;
  const rows = upRows().filter((r) => r.pats.includes(i));
  for (const r of rows) {
    let owed = 0;
    for (const l of r.c.lines) {
      if (l.pattern !== i) continue;
      owed += l.short;
      const k = codes.get(l.code) || { code: l.code, lines: 0, expected: 0, allowed: 0, units: 0, paidUnits: 0, short: 0, rates: new Map(), paid: new Map() };
      const paidUnits = l.units_paid ?? l.units;
      k.lines++;
      k.expected += l.expected;
      k.allowed += l.allowed;
      k.units += l.units;
      k.paidUnits += paidUnits;
      k.short += l.short;
      const tally = (m, v) => m.set(v, (m.get(v) || 0) + 1);
      tally(k.rates, l.rate.toFixed(2));
      if (paidUnits > 0) tally(k.paid, (l.allowed / paidUnits).toFixed(2));
      codes.set(l.code, k);
    }
    if (r.left >= 0) {
      open += owed;
      openClaims++;
    }
  }
  const mode = (m) => Number([...m.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] || 0);
  return {
    rows,
    open,
    openClaims,
    codes: [...codes.values()].map((k) => ({ ...k, rate: mode(k.rates), paidRate: mode(k.paid) })).sort((a, b) => b.short - a.short),
  };
}

function underpaidPage(route) {
  const r = state.report;
  const u = underpaid();
  const page = el("main", { class: "page", id: "main" });
  const headActions = el("div", { class: "btn-row" });
  const s = u?.summary;
  const basisLine = !u
    ? ""
    : {
        contract: `${plural(s.compared_lines, "paid line")} compared with your contracted rates`,
        mixed: `${plural(s.compared_lines, "paid line")} compared: ${fmtInt(s.contract_lines)} with your contract, ${fmtInt(s.usual_lines)} with the payer’s usual rate`,
        usual: `${plural(s.compared_lines, "paid line")} compared with each payer’s usual rate · add your fee schedule to compare with your contract`,
        none: "No paid lines to compare yet",
      }[u.basis];
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("dollar", "i sm"), "Underpayments"),
        el("h1", {}, "Get paid what you ", el("em", {}, "agreed"), "."),
        el("p", {}, "Every paid line is checked against what it should have been allowed: the contracted rate for its date of service, from your fee schedule, or the payer’s own usual rate where there isn’t one. Shortfalls are grouped by cause, so one request to the payer recovers every claim it touched."),
        u ? el("p", { class: "source-line" }, icon(u.coverage.rates ? "file" : "database", "i sm"), basisLine, u.as_of ? ` · through ${fmtDate(u.as_of, "long")}` : "") : null,
      ),
      headActions,
    ),
  );
  if (!u) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "No underpayment check in this report"), el("p", {}, "This report was made by an older version of Payer Drift.")));
    return page;
  }
  const scrollToIntake = () => upRefs?.intake.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
  headActions.append(
    ...[
      el("button", { class: `btn${u.coverage.rates ? "" : " primary"}`, type: "button", onclick: scrollToIntake }, icon("upload", "i sm"), u.coverage.rates ? "Update fee schedule" : "Add your fee schedule"),
      u.claims.length ? el("button", { class: "btn", type: "button", onclick: () => exportUnderpaid(null) }, icon("download", "i sm"), "Export CSV") : null,
    ].filter(Boolean),
  );

  const rows = upRows();
  const open = rows.filter((x) => x.left >= 0);
  const reach = s.compared_lines + s.not_compared_lines;
  const tile = (label, ic, value, small, sub) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, sub));
  page.appendChild(
    el(
      "section",
      { class: "kpis", "aria-label": "Underpayment figures" },
      tile("Underpaid", "dollar", fmtMoney(s.owed), null, s.lines ? `${plural(s.lines, "line")} on ${plural(s.claims, "claim")}` : "Every compared line was paid as expected"),
      tile("Still recoverable", "clock", fmtMoney(sumOf(open, (x) => x.c.owed)), null, open.length ? `${plural(open.length, "claim")} inside the appeal window` : s.claims ? "Every claim is past the appeal window" : "Nothing to recover"),
      tile("Still being lost", "activity", fmtMoney(s.monthly), "/ month", s.active_patterns ? `${plural(s.active_patterns, "pattern")} still happening` : "Nothing still happening"),
      tile("Contract coverage", "file", u.coverage.rates ? fmtPct(reach ? s.contract_lines / reach : 0, 0) : "None", null, u.coverage.rates ? `of paid lines · ${plural(u.coverage.rates, "rate")} for ${plural(u.coverage.payers.length, "payer")}` : "Add your fee schedule below"),
    ),
  );

  const listHost = el("section", { class: "rules-list up-list", "aria-label": "Underpayment patterns" });
  const toolbar = el("div", { class: "toolbar wl-toolbar", role: "group", "aria-label": "Claim filters" });
  const tableHost = el("section", { class: "card ck-table-card up-table-card" });
  const intake = el("section", { class: "card intake up-intake", id: "fee-schedule" });
  page.append(listHost);
  if (u.claims.length) page.append(toolbar, tableHost);
  page.append(upCoverage(u), intake);
  upRefs = { page, listHost, toolbar, tableHost, intake };
  renderUpPatterns();
  if (u.claims.length) {
    buildUpToolbar();
    renderUpTable();
  }
  buildUpIntake();
  if (route.id) requestAnimationFrame(() => focusPattern(route.id));
  return page;
}

function renderUpPatterns() {
  const host = upRefs.listHost;
  const u = underpaid();
  host.textContent = "";
  if (!u.patterns.length) {
    const s = u.summary;
    host.appendChild(
      el(
        "div",
        { class: "card empty-state up-clear" },
        el("div", { class: "dz-icon" }, icon(s.compared_lines ? "checkCircle" : "info")),
        el("h2", {}, s.compared_lines ? "Paid as expected" : "Nothing to compare yet"),
        el("p", {}, s.compared_lines ? `All ${plural(s.compared_lines, "paid line")} compared were allowed at the expected rate, give or take a dollar.` : "Underpayments are found on paid lines. Add remittances with paid claims, and your fee schedule, to compare them."),
      ),
    );
    return;
  }
  host.append(...u.patterns.map((p, i) => upCard(p, i)));
}

function upCard(p, i) {
  const st = upStats(i);
  const cause = UP_CAUSE[p.cause] || UP_CAUSE.other;
  const drift = p.drift ? driftById(p.drift) : null;
  const units = p.cause === "units";
  const perUnit = p.cause === "rate" || p.cause === "old_rate" || p.cause === "fee_cut";
  const head = units ? "Units allowed" : perUnit ? "Per unit, paid of expected" : "Allowed of expected";
  const shown = st.codes.slice(0, 6);
  const evidence = el(
    "div",
    { class: "up-ev", role: "table", "aria-label": `What ${p.payer} paid, code by code` },
    el("div", { class: "up-ev-row up-ev-head", role: "row" }, el("span", { role: "columnheader" }, "Code"), el("span", { role: "columnheader" }, head, el("span", { class: "up-key", "aria-hidden": "true" }, el("i", { class: "k-paid" }), "Allowed", el("i", { class: "k-short" }), "Short")), el("span", { role: "columnheader", class: "num" }, "Lines"), el("span", { role: "columnheader", class: "num" }, "Short")),
    ...shown.map((k) => {
      const share = units ? k.paidUnits / k.units : perUnit ? k.paidRate / k.rate : k.allowed / k.expected;
      const value = units ? `${fmtInt(k.paidUnits)} of ${fmtInt(k.units)}` : perUnit ? `${cents(k.paidRate)} of ${cents(k.rate)}` : `${fmtMoney(k.allowed)} of ${fmtMoney(k.expected)}`;
      return el(
        "div",
        { class: "up-ev-row", role: "row" },
        el("span", { class: "up-ev-code", role: "cell" }, el("b", { class: "mono" }, k.code), el("span", {}, procedureLabel(k.code))),
        el(
          "span",
          { class: "up-ev-bar", role: "cell" },
          el("span", { class: "up-bar", "aria-hidden": "true" }, el("i", { style: { width: `${Math.max(2, Math.min(1, share) * 100)}%` } })),
          el("span", { class: "up-val" }, value),
        ),
        el("span", { class: "num", role: "cell" }, fmtInt(k.lines)),
        el("span", { class: "num strong", role: "cell" }, fmtMoney(k.short)),
      );
    }),
    st.codes.length > shown.length ? el("p", { class: "up-ev-more faint" }, `+ ${plural(st.codes.length - shown.length, "more code")}`) : null,
  );
  const status = p.active
    ? el("span", { class: "up-status on" }, el("span", { class: "dot" }), "Still happening")
    : el("span", { class: "up-status" }, icon("check", "i xs"), `Stopped · last paid ${fmtDate(p.last_remit)}`);
  return el(
    "article",
    { class: "card rule up-card", "data-id": p.id, id: `pattern-${p.id.replace(/[^A-Za-z0-9]+/g, "-")}` },
    el(
      "div",
      { class: "rule-main" },
      el(
        "div",
        { class: "rule-top" },
        el("a", { class: "rt-payer", href: `#/payer/${encodeURIComponent(p.payer_id)}` }, icon("building", "i xs"), p.payer),
        el("span", { class: "faint" }, "·"),
        el("span", { class: "up-cause" }, icon(cause.icon, "i xs"), cause.label),
        el("span", { class: "faint" }, "·"),
        el("span", { class: `token basis-${p.basis}` }, p.basis === "contract" ? "Against contract" : "Against usual rate"),
        status,
      ),
      el("h2", {}, p.title),
      el("p", { class: "up-detail" }, p.detail),
      evidence,
      el("div", { class: "rule-fix" }, icon("bulb", "i sm"), el("p", {}, el("b", {}, "Fix. "), p.action)),
    ),
    el(
      "aside",
      { class: "rule-side" },
      el("div", {}, el("div", { class: "rs-money" }, fmtMoney(p.owed)), el("div", { class: "rs-sub" }, "underpaid in all")),
      el(
        "dl",
        { class: "rs-facts" },
        el("div", {}, el("dt", {}, "Lines"), el("dd", {}, `${fmtInt(p.lines)} on ${plural(p.claims, "claim")}`)),
        el("div", {}, el("dt", {}, p.since ? "Since" : "Service dates"), el("dd", {}, p.since ? fmtDate(p.since) : `${fmtDate(p.first_dos, "my")} → ${fmtDate(p.last_dos, "my")}`)),
        el("div", {}, el("dt", {}, "Still recoverable"), el("dd", {}, st.openClaims ? `${fmtMoney(st.open)} · ${plural(st.openClaims, "claim")}` : "None")),
        el("div", {}, el("dt", {}, "Run rate"), el("dd", {}, p.monthly >= 1 ? `${fmtMoney(p.monthly)} / month` : "Stopped")),
      ),
      el(
        "div",
        { class: "rs-actions" },
        el("button", { class: "btn", type: "button", onclick: () => showPatternClaims(i) }, icon("table", "i sm"), `Show ${plural(p.claims, "claim")}`),
        el("button", { class: "btn", type: "button", onclick: () => exportUnderpaid(i) }, icon("download", "i sm"), "Export for the payer"),
        el("button", { class: "btn ghost", type: "button", onclick: () => copyText(upLetter(p)).then((ok) => ok !== false && toast("Request letter copied")) }, icon("copy", "i sm"), "Copy request letter"),
        drift ? el("a", { class: "btn ghost", href: `#/drift/${encodeURIComponent(drift.id)}` }, icon("activity", "i sm"), "See the change") : null,
      ),
    ),
  );
}

function showPatternClaims(i) {
  Object.assign(state.up, { pattern: i, view: "all", payer: "all", q: "", shown: 50, open: new Set() });
  if (upRefs?.search) upRefs.search.value = "";
  upRefs.toolbar.textContent = "";
  buildUpToolbar();
  renderUpTable();
  upRefs.tableHost.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
}

function focusPattern(id) {
  const card = upRefs?.listHost.querySelector(`[data-id="${CSS.escape(id)}"]`);
  if (!card) return;
  card.scrollIntoView({ block: "start", behavior: state.reduceMotion ? "auto" : "smooth" });
  card.classList.add("flash");
  setTimeout(() => card.classList.remove("flash"), 2200);
}

function upFiltered(except) {
  const f = state.up;
  const q = f.q.trim().toLowerCase();
  return upRows().filter((r) => {
    if (except !== "view" && f.view === "open" && r.left < 0) return false;
    if (except !== "view" && f.view === "past" && r.left >= 0) return false;
    if (f.payer !== "all" && r.c.payer_id !== f.payer) return false;
    if (f.pattern != null && !r.pats.includes(f.pattern)) return false;
    if (q) {
      const hay = `${r.c.pcn} ${r.c.payer_claim_id} ${payerName(r.c.payer_id)} ${r.c.lines.map((l) => `${l.code} ${l.mods || ""}`).join(" ")}`.toLowerCase();
      if (!q.split(/\s+/).every((t) => hay.includes(t))) return false;
    }
    return true;
  });
}

function buildUpToolbar() {
  const host = upRefs.toolbar;
  const f = state.up;
  const base = upFiltered("view");
  const counts = { open: base.filter((r) => r.left >= 0).length, past: base.filter((r) => r.left < 0).length, all: base.length };
  const seg = el(
    "div",
    { class: "seg wl-seg", role: "group", "aria-label": "Claims by appeal window" },
    ...Object.entries(UP_VIEWS).map(([k, label]) =>
      el("button", { type: "button", "aria-pressed": f.view === k ? "true" : "false", onclick: () => { f.view = k; f.shown = 50; host.textContent = ""; buildUpToolbar(); renderUpTable(); } }, label, el("span", { class: "n" }, fmtInt(counts[k]))),
    ),
  );
  const payers = [...new Set(upRows().map((r) => r.c.payer_id))];
  const sel = el("select", { class: "select", "aria-label": "Filter by payer", onchange: (e) => { f.payer = e.target.value; f.shown = 50; host.textContent = ""; buildUpToolbar(); renderUpTable(); } }, el("option", { value: "all" }, "All payers"), ...payers.map((id) => el("option", { value: id }, payerName(id))));
  sel.value = f.payer;
  const search = el("input", { class: "search-input", type: "search", placeholder: "Claim, code, payer…", "aria-label": "Search underpaid claims", value: f.q, oninput: (e) => { f.q = e.target.value; f.shown = 50; renderUpTable(); } });
  const pat = f.pattern != null ? underpaid().patterns[f.pattern] : null;
  host.append(
    ...[
      seg,
      sel,
      pat ? el("button", { class: "chip-filter", type: "button", title: pat.title, onclick: () => { f.pattern = null; f.view = "open"; host.textContent = ""; buildUpToolbar(); renderUpTable(); } }, el("span", {}, pat.title), icon("x", "i xs")) : null,
      el("div", { class: "search-wrap" }, icon("search", "i sm"), search),
    ].filter(Boolean),
  );
  upRefs.search = search;
}

function renderUpTable() {
  const host = upRefs?.tableHost;
  if (!host) return;
  host.textContent = "";
  const f = state.up;
  const list = upFiltered();
  const pat = f.pattern != null ? underpaid().patterns[f.pattern] : null;
  const total = sumOf(list, (r) => r.c.owed);
  host.appendChild(
    el(
      "div",
      { class: "card-head" },
      el(
        "div",
        {},
        el("h3", { class: "card-title" }, `${plural(list.length, "underpaid claim")}${f.view === "all" ? "" : ` · ${UP_VIEWS[f.view].toLowerCase()}`}`),
        el("p", { class: "card-sub" }, list.length ? `${fmtMoney(total, { cents: total < 1000 })} short${pat ? ` · ${pat.title}` : ""}. Most owed first; open a claim to see each line and the rate it was held to.` : "Open a claim to see each line and the rate it was held to."),
      ),
      list.length ? el("button", { class: "btn sm", type: "button", onclick: () => exportUnderpaid(f.pattern, list) }, icon("download", "i sm"), "Export these") : null,
    ),
  );
  if (!list.length) {
    host.appendChild(el("div", { class: "wl-empty" }, icon(f.view === "open" && !f.q ? "clock" : "search"), el("p", {}, f.view === "open" && !f.q && f.payer === "all" ? "No underpaid claim is still inside its appeal window. Change the window on the worklist’s settings, or see them all." : "No underpaid claims match these filters.")));
    return;
  }
  const rows = [];
  for (const r of list.slice(0, f.shown)) {
    const c = r.c;
    const key = `${c.payer_id}|${c.pcn}|${c.remit}`;
    const open = f.open.has(key);
    const toggle = () => { if (f.open.has(key)) f.open.delete(key); else f.open.add(key); renderUpTable(); host.querySelector(`[data-key="${CSS.escape(key)}"]`)?.focus(); };
    const allowed = sumOf(c.lines, (l) => l.allowed);
    rows.push(
      el(
        "tr",
        { class: `ck-row${open ? " is-open" : ""}`, tabindex: 0, "data-key": key, "aria-expanded": open ? "true" : "false", onclick: toggle, onkeydown: (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } } },
        el("td", {}, el("div", { class: "strong mono" }, c.pcn), c.payer_claim_id ? el("div", { class: "sub mono" }, c.payer_claim_id) : null),
        el("td", {}, payerName(c.payer_id)),
        el("td", {}, c.dos ? fmtDate(c.dos) : el("span", { class: "faint" }, "—")),
        el("td", {}, fmtDate(c.remit)),
        el("td", { class: "ck-codes" }, ...c.lines.slice(0, 4).map((l) => el("span", { class: "code-chip w-risk" }, l.code + (l.mods ? `-${l.mods.replace(/:/g, "-")}` : ""), l.units !== 1 ? el("span", { class: "faint" }, ` ×${fmtInt(l.units)}`) : null)), c.lines.length > 4 ? el("span", { class: "faint" }, ` +${c.lines.length - 4}`) : null),
        el("td", { class: "num" }, cents(allowed)),
        el("td", { class: "num" }, el("span", { class: "strong" }, cents(c.owed))),
        el("td", {}, r.left >= 0 ? el("div", { class: r.left <= 14 ? "soon" : null }, el("div", { class: "when" }, r.left <= 14 ? icon("clock", "i xs") : null, leftText(r.left)), el("div", { class: "sub" }, `by ${fmtDate(isoDay(toMs(c.remit) + appealDays(c.payer_id) * DAY))}`)) : el("span", { class: "faint" }, "Past window")),
        el("td", { class: "chev" }, icon("right", "i sm")),
      ),
    );
    if (open) rows.push(el("tr", { class: "ck-detail-row" }, el("td", { colspan: 9 }, upClaimDetail(c))));
  }
  host.appendChild(
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table wl-table ck-table up-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Claim"), el("th", {}, "Payer"), el("th", {}, "Service date"), el("th", {}, "Paid on"), el("th", {}, "Underpaid lines"), el("th", { class: "num" }, "Allowed"), el("th", { class: "num" }, "Short"), el("th", {}, "Appeal window"), el("th", { "aria-label": "Open" }))),
        el("tbody", {}, ...rows),
      ),
    ),
  );
  if (list.length > f.shown) host.appendChild(el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { f.shown += 200; renderUpTable(); } }, `Show more (${fmtInt(list.length - f.shown)} remaining)`)));
}

function upClaimDetail(c) {
  const u = underpaid();
  const lineBlock = (l, i) => {
    const p = u.patterns[l.pattern];
    return el(
      "div",
      { class: "ck-line up-line" },
      el(
        "div",
        { class: "l-head" },
        el("span", { class: "l-n" }, String(i + 1)),
        el("span", { class: "code-chip w-risk" }, l.code + (l.mods ? `-${l.mods.replace(/:/g, "-")}` : "")),
        el("span", { class: "muted" }, procedureLabel(l.code)),
        el("span", { class: "l-money" }, `${fmtInt(l.units)} unit${l.units === 1 ? "" : "s"} · billed ${cents(l.billed)} · paid ${cents(l.paid)}`),
      ),
      el(
        "div",
        { class: "up-figs" },
        el("div", {}, el("span", {}, "Expected allowed"), el("strong", {}, cents(l.expected))),
        el("div", {}, el("span", {}, "Allowed"), el("strong", {}, cents(l.allowed))),
        el("div", { class: "short" }, el("span", {}, "Short"), el("strong", {}, cents(l.short))),
      ),
      el("p", { class: "up-why" }, icon(l.basis === "contract" ? "file" : "activity", "i xs"), el("span", {}, upWhy(c, l), " ", el("a", { href: upUrl(p) }, p.title.replace(/\.$/, ""), " →"))),
    );
  };
  return el("div", { class: "ck-detail" }, ...c.lines.map(lineBlock));
}

function upCoverage(u) {
  const s = u.summary;
  const cov = u.coverage;
  const total = s.contract_lines + s.usual_lines + s.not_compared_lines;
  const seg = [
    { key: "contract", label: "Your contract", n: s.contract_lines },
    { key: "usual", label: "Payer’s usual rate", n: s.usual_lines },
    { key: "none", label: "Not compared", n: s.not_compared_lines },
  ];
  const bar = el(
    "div",
    { class: "cov-bar", role: "img", "aria-label": seg.map((x) => `${x.label}: ${fmtInt(x.n)} lines`).join(", ") },
    ...seg.filter((x) => x.n > 0).map((x) => el("i", { class: `cov-${x.key}`, style: { flexGrow: String(x.n) }, title: `${x.label}: ${plural(x.n, "line")} (${fmtPct(total ? x.n / total : 0, 0)})` })),
  );
  const legend = el(
    "ul",
    { class: "cov-legend" },
    ...seg.map((x) => el("li", {}, el("span", { class: `sw cov-${x.key}` }), el("span", {}, x.label), el("strong", {}, fmtInt(x.n)), el("span", { class: "faint" }, total ? fmtPct(x.n / total, 0) : "—"))),
  );
  // Gaps: payers with no fee schedule at all once each, then single codes.
  const noContract = new Map();
  const codeGaps = [];
  for (const g of cov.gaps) {
    if (g.reason === "no_contract") {
      const x = noContract.get(g.payer_id) || { payer_id: g.payer_id, payer: g.payer, lines: 0, allowed: 0, usual: 0, codes: 0 };
      x.lines += g.lines;
      x.allowed += g.allowed;
      x.usual += g.usual;
      x.codes++;
      noContract.set(g.payer_id, x);
    } else codeGaps.push(g);
  }
  // How the uncovered lines were handled instead.
  const instead = (x) =>
    x.usual === x.lines
      ? "all compared with the payer’s usual rate instead"
      : x.usual
        ? `${fmtInt(x.usual)} compared with the payer’s usual rate, ${fmtInt(x.lines - x.usual)} not compared`
        : "not compared: the payer’s own rate isn’t steady enough to check against";
  const gapItems = [
    ...[...noContract.values()].map((x) =>
      el("li", {}, el("span", { class: "gap-icon" }, icon("building", "i sm")), el("div", {}, el("p", { class: "g-title" }, el("a", { href: `#/payer/${encodeURIComponent(x.payer_id)}` }, x.payer), cov.rates ? ": no fee schedule" : ""), el("p", { class: "g-sub" }, `${plural(x.lines, "paid line")} in ${plural(x.codes, "code")} (${fmtMoney(x.allowed)} allowed), ${instead(x)}.${cov.rates ? " Add its rates to compare them with the contract." : ""}`))),
    ),
    ...codeGaps.slice(0, 6).map((g) =>
      el("li", {}, el("span", { class: "gap-icon" }, icon(g.reason === "modifier" ? "copy" : "file", "i sm")), el("div", {}, el("p", { class: "g-title" }, `${g.payer} · `, el("span", { class: "mono" }, g.code), ` ${g.label}`), el("p", { class: "g-sub" }, `${g.reason === "modifier" ? "No rate for the modifier billed" : "No contract rate for this code"}: ${plural(g.lines, "paid line")} (${fmtMoney(g.allowed)} allowed), ${instead(g)}.`))),
    ),
    ...cov.unmatched.map((name) =>
      el("li", { class: "warn" }, el("span", { class: "gap-icon" }, icon("alert", "i sm")), el("div", {}, el("p", { class: "g-title" }, `Rates for “${name}” match no payer`), el("p", { class: "g-sub" }, "No remittance is from a payer with this name or ID. Check how the payer is named in the fee schedule."))),
    ),
  ];
  if (codeGaps.length > 6) gapItems.push(el("li", { class: "more" }, el("span", { class: "faint" }, `+ ${plural(codeGaps.length - 6, "more code")} without a rate. Export the CSV from the command line to see them all.`)));
  return el(
    "section",
    { class: "card up-coverage" },
    el(
      "div",
      { class: "cov-main" },
      el("h3", { class: "card-title" }, "What was compared"),
      el("p", { class: "card-sub" }, `Each paid line is held to the most direct rate there is for it. Denied lines, secondary payments and lines with nothing allowed aren’t compared.`),
      bar,
      legend,
      s.above_lines
        ? el("p", { class: "cov-note" }, icon("info", "i sm"), el("span", {}, el("strong", {}, `${plural(s.above_lines, "line")} were allowed above your contract`), ` (${fmtMoney(s.above_amount)} more). Your fee schedule may be out of date for them.`))
        : null,
      el(
        "details",
        { class: "cov-method" },
        el("summary", {}, icon("right", "i xs"), "How the expected amount is set"),
        el(
          "ul",
          {},
          el("li", {}, el("b", {}, "Contract. "), "The rate in your fee schedule for the payer, code and pricing modifiers (26, TC, 50…) on the date of service, times the units billed, never more than the charge."),
          el("li", {}, el("b", {}, "Usual rate. "), "Without a contract rate, the payer’s own rate for the code, when at least 20 of its lines and 60% of them were allowed within 1% of one amount. After a detected fee cut, the rate before it."),
          el("li", {}, el("b", {}, "Short. "), "At least $1 and 1% below a contract rate, or 5% below a usual rate. The payer’s latest decision on each line counts, so a corrected claim replaces the first payment."),
        ),
      ),
    ),
    el(
      "div",
      { class: "cov-gaps" },
      el("h3", { class: "card-title" }, "Gaps"),
      el("p", { class: "card-sub" }, gapItems.length ? (cov.rates ? "Paid lines your fee schedule doesn’t cover, and rows in it that match no payer." : "No fee schedule yet. These lines couldn’t be compared with a usual rate either.") : cov.rates ? "Your fee schedule covers every paid line." : "No fee schedule yet: every line is compared with the payer’s usual rate."),
      gapItems.length ? el("ul", { class: "gap-list" }, ...gapItems) : null,
    ),
  );
}

function buildUpIntake() {
  const host = upRefs.intake;
  const r = state.report;
  const server = state.mode === "server";
  const canRead = server || state.engine !== "missing";
  const demo = r.meta.synthetic;
  const progress = el("i", {});
  const status = el(
    "p",
    { class: "dz-status", "aria-live": "polite" },
    !canRead ? "This copy of the dashboard can’t read files where it’s open now." : demo ? "The demo practice’s fee schedule is loaded. Drop yours with your remittances." : "A CSV: payer, procedure code, rate per unit and the dates it applies",
  );
  const ui = { status, progress, dz: null };
  const take = (files) => addFiles(files, ui, false);
  const pick = () => {
    const input = el("input", { type: "file", multiple: true, accept: ".csv,.tsv,.txt,.835,.edi,.era,.x12,.dat,text/csv,text/plain", style: { display: "none" }, onchange: (e) => { take([...e.target.files]); input.remove(); } });
    document.body.appendChild(input);
    input.click();
  };
  const dz = el(
    "div",
    {
      class: `dropzone${canRead ? "" : " disabled"}`,
      ondragover: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.add("over"); },
      ondragleave: () => dz.classList.remove("over"),
      ondrop: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.remove("over"); dropped(e.dataTransfer).then(take); },
    },
    el("div", { class: "dz-icon" }, icon("file")),
    el("h4", {}, canRead ? (r.underpaid?.coverage.rates && !demo ? "Drop an updated fee schedule" : "Drop your fee schedule") : "Reading files needs the live dashboard"),
    status,
    canRead
      ? el(
          "div",
          { class: "btn-row" },
          el("button", { class: "btn primary", type: "button", onclick: pick }, icon("file", "i sm"), "Choose files"),
          el("button", { class: "btn", type: "button", onclick: downloadContractTemplate }, icon("download", "i sm"), "Template"),
          demo && document.getElementById("pd-demo-contract") ? el("button", { class: "btn ghost", type: "button", onclick: downloadDemoContract }, icon("download", "i sm"), "Demo’s fee schedule") : null,
        )
      : el("p", { class: "muted" }, "Open the ", el("a", { href: LIVE_DEMO_URL.replace("#/data", "#/underpaid"), target: "_blank", rel: "noopener" }, "live demo"), ", or run ", el("code", {}, "payer-drift serve"), " on your computer."),
    el("div", { class: "progress" }, progress),
  );
  ui.dz = dz;
  const col = (name, example, help) => el("tr", {}, el("td", {}, el("span", { class: "token" }, name)), el("td", { class: "mono example" }, example), el("td", { class: "wrap help" }, help));
  host.append(
    el(
      "div",
      { class: "intake-drop" },
      dz,
      el("div", { class: "privacy-note" }, icon("lock", "i sm"), el("span", {}, el("strong", {}, server ? "Stays on this computer. " : "Stays in your browser. "), "Rates are compared where your remittances are read. A file added later replaces matching rows of an earlier one.")),
    ),
    el(
      "div",
      { class: "up-cols" },
      el("h4", {}, "Fee schedule columns"),
      el("p", { class: "muted" }, "One row per payer, code and rate period. When a rate changes, add a row with the date it starts. Common headers (CPT, HCPCS, fee, allowed, start date) are read too."),
      el(
        "div",
        { class: "table-x" },
        el(
          "table",
          { class: "data-table col-table" },
          el("thead", {}, el("tr", {}, el("th", {}, "Column"), el("th", {}, "Example"), el("th", {}, "What it’s for"))),
          el(
            "tbody",
            {},
            col("payer_name, payer_id", "Meridian Mutual", "Either one. Matched to the payers in your remittances by ID, then by name."),
            col("procedure_code", "97110", "CPT or HCPCS code."),
            col("modifiers", "26", "Only modifiers that change the price count: 26, TC, 50, 52, 53, 62, 73, 74, 80–82, AS, CQ, CO. Leave empty for the global rate."),
            col("rate", "37.17", "Allowed amount per unit."),
            col("effective_from, effective_to", "2026-07-01", "When the rate applies. Leave the end empty while it’s current."),
            col("notes", "2026 renewal", "Optional, kept for your reference."),
          ),
        ),
      ),
    ),
  );
}

function contractTemplateText() {
  return document.getElementById("pd-contract-template")?.textContent.trim() || "payer_name,payer_id,procedure_code,modifiers,rate,effective_from,effective_to,notes";
}

function saveCsv(text, name) {
  const a = el("a", { href: URL.createObjectURL(new Blob([text.endsWith("\n") ? text : `${text}\n`], { type: "text/csv" })), download: name });
  document.body.appendChild(a);
  a.click();
  setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 60000);
}

function downloadContractTemplate() {
  saveCsv(contractTemplateText(), "fee-schedule-template.csv");
  toast("Fee schedule template downloaded");
}

function downloadDemoContract() {
  saveCsv(document.getElementById("pd-demo-contract").textContent.trim(), "demo-fee-schedule.csv");
  toast("The demo practice’s fee schedule downloaded");
}

// Every underpaid line, or one pattern's, as a list to send with a
// reprocessing request.
function exportUnderpaid(patternIndex, rows) {
  const u = underpaid();
  const esc = (v) => {
    const s = String(v ?? "");
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const head = ["payer", "payer_id", "claim", "payer_claim_id", "date_of_service", "paid_date", "procedure_code", "modifiers", "units", "units_allowed", "billed", "expected_allowed", "allowed", "paid", "underpaid", "compared_with", "reason"];
  const claims = rows ? rows.map((r) => r.c) : u.claims;
  const out = [];
  for (const c of claims) {
    for (const l of c.lines) {
      if (patternIndex != null && l.pattern !== patternIndex) continue;
      out.push([payerName(c.payer_id), c.payer_id, c.pcn, c.payer_claim_id, c.dos || "", c.remit, l.code, (l.mods || "").replace(/:/g, " "), l.units, l.units_paid ?? l.units, l.billed.toFixed(2), l.expected.toFixed(2), l.allowed.toFixed(2), l.paid.toFixed(2), l.short.toFixed(2), l.basis === "contract" ? "contract" : "usual rate", upWhy(c, l)]);
    }
  }
  const p = patternIndex != null ? u.patterns[patternIndex] : null;
  const slug = p ? `${p.payer}-${p.cause}`.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") : "all";
  saveCsv([head, ...out].map((row) => row.map(esc).join(",")).join("\n"), `underpaid-${slug}.csv`);
  toast(`${plural(out.length, "underpaid line")} exported`);
}

function upLetter(p) {
  const contract = p.basis === "contract";
  const codes = p.codes.length > 1 ? `${p.codes.slice(0, -1).join(", ")} and ${p.codes[p.codes.length - 1]}` : p.codes[0];
  let why;
  if (p.cause === "units") why = `These lines were allowed for fewer units than were billed. The units billed are documented in the medical record, and the ${contract ? "contracted" : "usual"} rate applies to each one.`;
  else if (p.cause === "old_rate") why = `Our amended fee schedule, effective ${fmtDate(p.since, "long")}, sets new rates for ${codes}. These claims, with dates of service from ${fmtDate(p.since, "long")}, were processed at the rates in effect before.`;
  else if (p.cause === "reduction") why = `These lines were reduced as multiple procedures (CARC 59). Our agreement does not provide for this reduction on these codes.`;
  else if (p.cause === "recoded") why = `These lines were billed as ${codes} and processed as a lower-level code, as your remittances show (SVC06). The medical record documents the service billed, and ${contract ? "our agreement reimburses it" : "it is reimbursed"}${p.expected_rate ? ` at ${cents(p.expected_rate)} per unit` : ""}. The records are available on request.`;
  else if (contract) why = `Under our agreement, ${codes} ${p.codes.length === 1 ? "is" : "are"} reimbursed at the contracted rate${p.expected_rate ? ` of ${cents(p.expected_rate)} per unit` : ""}. These lines were allowed${p.paid_rate ? ` at ${cents(p.paid_rate)} per unit` : " below it"}.`;
  else why = `These lines were allowed${p.paid_rate ? ` at ${cents(p.paid_rate)} per unit` : " less"}, below the ${p.expected_rate ? `${cents(p.expected_rate)} ` : "rate "}you paid for the same service${p.since ? ` before ${fmtDate(p.since, "long")}` : ""}. We have not received notice of a fee schedule change. Please reprocess them at the prior rate, or send the notice and the new fee schedule.`;
  return [
    "Subject: Request to reprocess underpaid claims",
    "",
    `To ${p.payer} provider services,`,
    "",
    `We are writing about ${plural(p.lines, "service line")} on ${plural(p.claims, "claim")}, with dates of service from ${fmtDate(p.first_dos, "long")} to ${fmtDate(p.last_dos, "long")}, that were paid less than ${contract ? "our agreement provides" : "expected"}.`,
    "",
    why,
    "",
    `The difference is ${cents(p.owed)} in all. The attached list gives each claim number, your claim number, the date of service, the procedure, the units, the amount allowed and the amount expected.`,
    "",
    "Please reprocess these claims and pay the difference, or tell us in writing why the amounts allowed are correct.",
    "",
    "Sincerely,",
    "[Your name]",
    "[Practice name] · [NPI] · [Tax ID]",
  ].join("\n");
}

function underpaidStrip() {
  const u = underpaid();
  if (!u || u.summary.owed < 1) return null;
  const s = u.summary;
  return el(
    "a",
    { class: "card wl-strip up-strip", href: "#/underpaid" },
    el("span", { class: "ws-icon" }, icon("dollar")),
    el(
      "span",
      { class: "ws-text" },
      el("strong", {}, `${fmtMoney(s.owed)} underpaid on ${plural(s.claims, "paid claim")}`),
      el("span", {}, `${plural(u.patterns.length, "pattern")}${s.monthly >= 1 ? ` · ${fmtMoney(s.monthly)} a month still being lost` : ""} · ${u.basis === "usual" ? "against each payer’s usual rate" : "against your contract"}`),
    ),
    el("span", { class: "btn" }, "See underpayments", icon("arrowRight", "i sm")),
  );
}

function driftUnderpaidLink(d) {
  const p = upPatterns().find((x) => x.drift === d.id);
  if (!p) return null;
  return el(
    "a",
    { class: "dh-drift as-btn", href: upUrl(p) },
    icon("dollar", "i sm"),
    el("span", {}, el("strong", {}, `${fmtMoney(p.owed)} underpaid so far. `), p.detail),
    icon("arrowRight", "i sm"),
  );
}

function payerUnderpaidCard(p) {
  const u = underpaid();
  if (!u) return null;
  const list = u.patterns.filter((x) => x.payer_id === p.id);
  const contract = u.coverage.payers.length && !u.coverage.gaps.some((g) => g.payer_id === p.id && g.reason === "no_contract");
  return el(
    "section",
    { class: "card", style: { marginTop: "18px" } },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Underpayments"), el("p", { class: "card-sub" }, list.length ? `${fmtMoney(sumOf(list, (x) => x.owed))} short, compared with ${contract ? "your contract" : "its usual rate"}` : `Paid at ${contract ? "your contracted rates" : "its usual rate"} on every compared line.`))),
    list.length
      ? el("div", { class: "mini-drifts" }, ...list.map((x) => el("a", { class: "mini-drift", href: upUrl(x) }, el("span", { class: "mr-icon" }, icon("dollar", "i sm")), el("span", {}, el("div", { class: "t" }, x.title), el("div", { class: "faint", style: { fontSize: "12px", marginTop: "4px" } }, `${fmtMoney(x.owed)} on ${plural(x.claims, "claim")}${x.active ? " · still happening" : ""}`)))))
      : null,
  );
}

/* ============================================================ claim check */

let checkRefs = null;
// The browser engine holds the demo practice (static mode, demo data).
let engineDemo = false;

const CHECKABLE = /\.(837|edi|x12|txt|dat|csv|tsv|clm)$/i;
const DENIAL_KINDS = ["denial_spike", "new_code", "adjustment_spike"];

const CHECK_STATUS = {
  fix: { label: "Likely denied", icon: "octagon" },
  risk: { label: "At risk", icon: "triangle" },
  review: { label: "Review", icon: "info" },
  clear: { label: "Clear", icon: "checkCircle" },
};
const SEVERITY = {
  fix: { label: "Likely denied", icon: "octagon" },
  risk: { label: "At risk", icon: "triangle" },
  note: { label: "Worth a look", icon: "info" },
  info: { label: "Good to know", icon: "bulb" },
};
const CHECK_VIEWS = { todo: "Needs a fix", review: "Review", clear: "Clear", all: "All" };

function checkStatusPill(status) {
  const s = CHECK_STATUS[status] || CHECK_STATUS.clear;
  return el("span", { class: `ck-pill ${status}` }, icon(s.icon, "i xs"), s.label);
}

const lineLabel = (l) => `${l.code}${l.mods ? `-${l.mods.split(":").join("-")}` : ""}${l.units !== 1 ? ` ×${fmtInt(l.units)}` : ""}`;
const lineWorst = (l) => l.findings.find((f) => f.severity !== "info")?.severity || "ok";
const claimFindings = (c) => [...c.findings, ...c.lines.flatMap((l) => l.findings.map((f) => ({ ...f, line: l })))];
const changeCount = () => drifts().filter((d) => isAttention(d) && DENIAL_KINDS.includes(d.kind)).length;

// The filing limits set under Filing limits, which claims are checked against.
const filingLimits = () => ({ filing_days: Number(work.data.settings.filing_days) || 90, payer_filing: work.data.settings.payer_filing || {} });
const filingSummary = () => {
  const f = filingLimits();
  const own = Object.keys(f.payer_filing).length;
  return `a ${f.filing_days}-day filing limit${own ? ` (${own === 1 ? "1 payer with its own" : `${own} payers with their own`})` : ""}`;
};

/** Check files of claims: [{ name, text }]. Resolves to the check results. */
async function runCheck(files) {
  if (state.mode === "server") {
    const res = await fetch("api/check", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ files, filing: filingLimits() }) });
    if (!res.ok) throw new Error(`the check failed (${res.status})`);
    return res.json();
  }
  const eng = await loadEngine();
  try {
    if (!state.local && !engineDemo) {
      eng.demo();
      engineDemo = true;
    }
    return eng.check(files, filingLimits());
  } catch (err) {
    // A trap leaves the module unusable: start fresh next time.
    enginePromise = null;
    engineDemo = false;
    state.local = false;
    throw err;
  }
}

// `keep`: the same batch checked again (fixed, undone, new filing limits),
// so what was fixed so far stays.
/** Make fixes in files of claims: [{ name, text, edits }]. */
async function runFix(files) {
  if (state.mode === "server") {
    const res = await fetch("api/fix", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(files) });
    if (!res.ok) throw new Error(`the fixes failed (${res.status})`);
    return res.json();
  }
  return (await loadEngine()).fix(files);
}

function checkDone(res, ui, files, keep = false) {
  const c = state.check;
  c.result = res;
  // Kept in this tab only: to check again when the filing limits change,
  // and to make fixes in.
  c.files = files || null;
  c.chosen = new Map();
  c.asking = null;
  if (!keep) {
    c.fixlog = null;
    c.undo = [];
  }
  c.view = res.summary.fix + res.summary.risk ? "todo" : "all";
  c.payer = "all";
  c.q = "";
  c.group = null;
  c.open = new Set(res.claims.filter((x) => x.status === "fix" || x.status === "risk").slice(0, 1).map((x) => x.id + x.file));
  c.shown = 60;
  if (ui) {
    const s = res.summary;
    ui.status.textContent = res.claims.length
      ? `${plural(s.claims, "claim")} checked: ${s.fix + s.risk ? `${fmtInt(s.fix + s.risk)} to fix before sending` : "nothing to fix"}.`
      : "No claims could be read from these files.";
  }
  renderCheckResults();
  if (checkRefs && res.claims.length && ui) checkRefs.results.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
}

async function checkFiles(files, ui) {
  files = files.filter((f) => !f.name.startsWith("."));
  if (!files.length) {
    ui.status.textContent = "No files to check.";
    return;
  }
  ui.dz.classList.add("busy");
  ui.progress.style.width = "30%";
  ui.status.textContent = state.mode === "server" || state.local || engineDemo ? `Checking ${plural(files.length, "file")}…` : "Learning the demo practice’s payers, then checking…";
  try {
    const texts = await Promise.all(files.map(async (f) => ({ name: f.name, text: await f.text() })));
    await nextFrame();
    const res = await runCheck(texts);
    ui.progress.style.width = "100%";
    checkDone(res, ui, texts);
  } catch (err) {
    ui.status.textContent = `Couldn’t check these claims: ${err.message || err}`;
  } finally {
    ui.dz.classList.remove("busy");
  }
}

function sampleText() {
  return document.getElementById("pd-claims-sample")?.textContent.trim() || "";
}

async function checkSample(ui) {
  const text = sampleText();
  if (!text) return;
  ui = ui || checkRefs?.ui;
  if (ui) {
    ui.dz.classList.add("busy");
    ui.progress.style.width = "30%";
    ui.status.textContent = state.mode === "server" || engineDemo ? "Checking the sample batch…" : "Learning the demo practice’s payers, then checking its next batch…";
  }
  try {
    await nextFrame();
    const files = [{ name: "demo-claims.837", text: `${text}\n` }];
    const res = await runCheck(files);
    if (ui) ui.progress.style.width = "100%";
    checkDone(res, null, files);
    if (ui) ui.status.textContent = "Showing the demo practice’s next batch: 29 claims dated the week after its last remittance.";
  } catch (err) {
    if (ui) ui.status.textContent = `Couldn’t check the sample: ${err.message || err}`;
  } finally {
    ui?.dz.classList.remove("busy");
  }
}

function downloadClaimsTemplate() {
  const t = document.getElementById("pd-claims-template")?.textContent.trim() || "claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units,billed";
  const a = el("a", { href: URL.createObjectURL(new Blob([`${t}\n`], { type: "text/csv" })), download: "claims-template.csv" });
  document.body.appendChild(a);
  a.click();
  setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 60000);
}

function checkPage() {
  const r = state.report;
  const c = state.check;
  const server = state.mode === "server";
  const canCheck = server || state.engine !== "missing";
  const page = el("main", { class: "page", id: "main" });
  const headActions = el("div", { class: "btn-row" });
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("shield", "i sm"), "Claim check"),
        el("h1", {}, "Catch denials ", el("em", {}, "before"), " you send."),
        el("p", {}, "Drop the claims you’re about to send, an 837 from your billing system or a CSV. Every line is checked against what each payer’s remittances taught: the rules it denies by, what it recently changed, what it already paid and what it has never seen. Claims already sent are checked against their 999s and 277CAs too, and every line against its payer’s filing limit. Make the fixes here and download the corrected batch, ready to send."),
        el(
          "p",
          { class: "source-line" },
          icon(server ? "database" : "lock", "i sm"),
          `${server ? "Checked by payer-drift on this computer" : "Checked in this browser"} against ${plural(ruleList().length, "payer rule")}, ${plural(changeCount(), "recent change")}${openSent() ? `, ${plural(openSent(), "claim")} sent still open` : ""} and ${filingSummary()}`,
          r.meta.synthetic ? ` · the demo is dated ${fmtDate(r.meta.last_date, "long")}, the end of its data` : "",
        ),
      ),
      headActions,
    ),
  );

  // Intake: a batch, or one claim typed in.
  const progress = el("i", {});
  const status = el("p", { class: "dz-status", "aria-live": "polite" }, canCheck ? "837P, 837I or a claims CSV · as many files as you like" : "This copy of the dashboard can’t check claims where it’s open now.");
  const ui = { status, progress, dz: null };
  const pick = () => {
    const input = el("input", { type: "file", multiple: true, accept: ".837,.edi,.x12,.txt,.dat,.clm,.csv,.tsv,text/csv,text/plain", style: { display: "none" }, onchange: (e) => { checkFiles([...e.target.files], ui); input.remove(); } });
    document.body.appendChild(input);
    input.click();
  };
  const dz = el(
    "div",
    {
      class: `dropzone big${canCheck ? "" : " disabled"}`,
      ondragover: (e) => { if (!canCheck) return; e.preventDefault(); dz.classList.add("over"); },
      ondragleave: () => dz.classList.remove("over"),
      ondrop: (e) => { if (!canCheck) return; e.preventDefault(); dz.classList.remove("over"); dropped(e.dataTransfer, CHECKABLE).then((files) => checkFiles(files, ui)); },
    },
    el("div", { class: "dz-icon" }, icon("shield")),
    el("h4", {}, canCheck ? "Drop claims to check" : "Checking needs the live dashboard"),
    status,
    canCheck
      ? el(
          "div",
          { class: "btn-row" },
          el("button", { class: "btn primary", type: "button", onclick: pick }, icon("file", "i sm"), "Choose files"),
          r.meta.synthetic && sampleText() ? el("button", { class: "btn", type: "button", onclick: () => checkSample(ui) }, icon("sparkle", "i sm"), "Check the sample batch") : null,
        )
      : el("p", { class: "muted" }, "Open the ", el("a", { href: LIVE_DEMO_URL.replace("#/data", "#/check"), target: "_blank", rel: "noopener" }, "live demo"), ", or run ", el("code", {}, "payer-drift serve"), " on your computer."),
    el("div", { class: "progress" }, progress),
  );
  ui.dz = dz;
  const privacy = el(
    "div",
    { class: "privacy-note" },
    icon("lock", "i sm"),
    el(
      "span",
      {},
      el("strong", {}, "Checked, then forgotten. "),
      server ? "Claims go only to the payer-drift program on this machine and aren’t stored. " : "Claims are checked by the engine inside this tab and never uploaded or stored. ",
      "Patient names, member IDs and diagnoses are skipped as the file is read. ",
      el("button", { class: "link-btn", type: "button", onclick: downloadClaimsTemplate }, "Download the CSV template"),
      ".",
    ),
  );
  const quick = el("div", { class: "quick" });
  page.appendChild(el("section", { class: "card intake check-intake" }, el("div", { class: "intake-drop" }, dz, privacy), quick));
  const results = el("section", { class: "ck-results", "aria-label": "Check results" });
  page.appendChild(results);
  const fixbar = el("div", { class: "wl-bulk ck-fixbar", role: "region", "aria-label": "Fixes chosen" });
  page.appendChild(fixbar);
  checkRefs = { page, results, ui, headActions, quick, fixbar };
  buildQuick(canCheck);
  renderCheckResults();
  if (r.meta.synthetic && !c.result && !c.autoTried && canCheck && sampleText()) {
    c.autoTried = true;
    setTimeout(() => { if (checkRefs?.page === page) checkSample(ui); }, 120);
  }
  return page;
}

/* --------------------------------------------------- one claim, live */

function quickDefaults() {
  const r = state.report;
  const ids = r.payers.map((p) => p.id);
  if (r.meta.synthetic && ids.includes("NWHLT")) {
    return { payer: "NWHLT", other: "", dos: r.meta.last_date, lines: [{ code: "97110", mods: "GP", units: "4" }, { code: "97112", mods: "GP", units: "1" }] };
  }
  return { payer: ids[0] || "other", other: "", dos: isoDay(wlAsOf()), lines: [{ code: "", mods: "", units: "1" }] };
}

let quickTimer = null;
let quickSeq = 0;

function buildQuick(canCheck) {
  const host = checkRefs.quick;
  host.textContent = "";
  const c = state.check;
  const q = (c.quick ??= quickDefaults());
  const payers = state.report.payers;
  const schedule = () => {
    clearTimeout(quickTimer);
    quickTimer = setTimeout(runQuick, 260);
  };
  const payerSel = el(
    "select",
    { class: "select", id: "q-payer", onchange: (e) => { q.payer = e.target.value; buildQuick(canCheck); runQuick(); } },
    ...payers.map((p) => el("option", { value: p.id }, p.name)),
    el("option", { value: "other" }, "Another payer…"),
  );
  payerSel.value = payers.some((p) => p.id === q.payer) ? q.payer : "other";
  const codes = (payers.find((p) => p.id === q.payer)?.codes || []).slice(0, 60);
  const listId = "q-codes";
  const line = (ln, i) =>
    el(
      "div",
      { class: "q-line" },
      el("input", { class: "search-input mono", value: ln.code, list: listId, placeholder: "97110", maxlength: 7, autocomplete: "off", spellcheck: "false", "aria-label": `Line ${i + 1} code`, oninput: (e) => { ln.code = e.target.value.trim().toUpperCase(); schedule(); } }),
      el("input", { class: "search-input mono", value: ln.mods, placeholder: "GP, 59", autocomplete: "off", spellcheck: "false", "aria-label": `Line ${i + 1} modifiers`, oninput: (e) => { ln.mods = e.target.value; schedule(); } }),
      el("input", { class: "search-input mono", type: "number", min: 1, step: 1, value: ln.units, "aria-label": `Line ${i + 1} units`, oninput: (e) => { ln.units = e.target.value; schedule(); } }),
      el("button", { class: "icon-btn sm", type: "button", title: "Remove line", "aria-label": `Remove line ${i + 1}`, disabled: q.lines.length === 1 ? "" : null, onclick: () => { q.lines.splice(i, 1); buildQuick(canCheck); runQuick(); } }, icon("x", "i sm")),
    );
  const verdict = el("div", { class: "verdict", "aria-live": "polite" });
  host.append(
    el("div", { class: "q-head" }, el("h4", {}, "Check one claim"), el("p", {}, "Type it the way you’d bill it. The verdict updates as you type.")),
    el(
      "div",
      { class: "q-grid" },
      el("label", { class: "q-field" }, el("span", {}, "Payer"), payerSel),
      el("label", { class: "q-field" }, el("span", {}, "Date of service"), el("input", { class: "search-input", type: "date", value: q.dos || "", oninput: (e) => { q.dos = e.target.value; schedule(); } })),
      payerSel.value === "other" ? el("label", { class: "q-field wide" }, el("span", {}, "Payer name"), el("input", { class: "search-input", value: q.other, placeholder: "As it appears on the claim", oninput: (e) => { q.other = e.target.value; schedule(); } })) : null,
    ),
    el("div", { class: "q-lines", role: "group", "aria-label": "Service lines" }, el("div", { class: "q-line q-cols", "aria-hidden": "true" }, el("span", {}, "Code"), el("span", {}, "Modifiers"), el("span", {}, "Units"), el("span", {})), ...q.lines.map(line)),
    el("datalist", { id: listId }, ...codes.map((x) => el("option", { value: x.code }, x.label))),
    q.lines.length < 8 ? el("button", { class: "btn ghost sm q-add", type: "button", onclick: () => { q.lines.push({ code: "", mods: "", units: "1" }); buildQuick(canCheck); host.querySelector(".q-line:last-of-type input")?.focus(); } }, el("span", { "aria-hidden": "true" }, "+"), "Add a line") : null,
    verdict,
  );
  checkRefs.verdict = verdict;
  if (!canCheck) verdict.appendChild(el("p", { class: "muted" }, "Checking needs the live dashboard or payer-drift on your computer."));
  else if (c.quickResult) renderVerdict(c.quickResult);
  else runQuick();
}

function quickCsv() {
  const q = state.check.quick;
  const p = state.report.payers.find((x) => x.id === q.payer);
  const esc = (v) => (/[",\n]/.test(String(v)) ? `"${String(v).replace(/"/g, '""')}"` : String(v));
  const rows = q.lines
    .filter((l) => l.code.length >= 4)
    .map((l) => [ "Typed claim", p ? p.name : q.other, p ? p.id : "", q.dos || "", l.code, l.mods.replace(/[^A-Za-z0-9]+/g, ":"), Number(l.units) > 0 ? Number(l.units) : 1 ].map(esc).join(","));
  return rows.length && (p || q.other.trim()) ? `claim_id,payer_name,payer_id,date_of_service,procedure_code,modifiers,units\n${rows.join("\n")}\n` : "";
}

async function runQuick() {
  const v = checkRefs?.verdict;
  if (!v) return;
  const text = quickCsv();
  const seq = ++quickSeq;
  if (!text) {
    state.check.quickResult = null;
    v.textContent = "";
    v.appendChild(el("p", { class: "v-empty" }, icon("info", "i sm"), "Add a payer and a procedure code to check."));
    return;
  }
  v.classList.add("busy");
  if (!v.childElementCount || state.mode !== "server") {
    v.textContent = "";
    v.appendChild(el("p", { class: "v-empty" }, el("span", { class: "spinner", "aria-hidden": "true" }), state.mode === "server" || state.local || engineDemo ? "Checking…" : "Learning the demo practice’s payers…"));
    await nextFrame();
  }
  try {
    const res = await runCheck([{ name: "Typed claim", text }]);
    if (seq !== quickSeq) return;
    state.check.quickResult = res.claims[0] || null;
    renderVerdict(state.check.quickResult);
  } catch (err) {
    if (seq !== quickSeq) return;
    v.textContent = "";
    v.appendChild(el("p", { class: "v-empty" }, icon("alert", "i sm"), `Couldn’t check it: ${err.message || err}`));
  } finally {
    v.classList.remove("busy");
  }
}

function renderVerdict(claim) {
  const v = checkRefs?.verdict;
  if (!v) return;
  v.textContent = "";
  if (!claim) {
    v.appendChild(el("p", { class: "v-empty" }, icon("info", "i sm"), "Add a payer and a procedure code to check."));
    return;
  }
  v.className = `verdict st-${claim.status}`;
  const found = claimFindings(claim).filter((f) => f.severity !== "info");
  const notes = claimFindings(claim).filter((f) => f.severity === "info");
  const money = claim.expected != null ? `Expect about ${fmtMoney(claim.expected)}${claim.at_risk >= 0.5 ? ` · ${fmtMoney(claim.at_risk)} at risk` : ""}` : "";
  v.append(el("div", { class: "v-top" }, checkStatusPill(claim.status), money ? el("span", { class: "v-money" }, money) : null));
  if (!found.length) {
    v.appendChild(el("p", { class: "v-clear" }, claim.payer_id ? `Nothing learned from ${claim.payer} says this claim will be denied.` : `No remittances from ${claim.payer} yet, so there’s nothing to check it against.`));
  }
  for (const f of found.slice(0, 3)) v.appendChild(findingNode(f, { compact: true }));
  for (const f of notes.slice(0, found.length ? 1 : 2)) v.appendChild(findingNode(f, { compact: true }));
}

/* ------------------------------------------------------------ results */

function findingNode(f, { compact = false, fixCtx = null } = {}) {
  const sev = SEVERITY[f.severity] || SEVERITY.info;
  const showRate = f.rate != null && (f.kind === "rule" || f.kind === "change");
  const links = [
    f.rule ? el("a", { href: `#/rules/${encodeURIComponent(f.rule)}` }, icon("flask", "i xs"), "See the rule") : null,
    f.drift && f.kind !== "rule" ? el("a", { href: `#/drift/${encodeURIComponent(f.drift)}` }, icon("activity", "i xs"), "See the change") : null,
    f.worklist ? el("a", { href: `#/worklist/${encodeURIComponent(f.worklist)}` }, icon("table", "i xs"), "Open the denial") : null,
    f.sent && msClaim(f.sent) ? el("a", { href: `#/claims/${encodeURIComponent(f.sent)}` }, icon("file", "i xs"), "See it in Claims sent") : null,
  ].filter(Boolean);
  return el(
    "div",
    { class: `ck-finding sev-${f.severity}` },
    el("span", { class: "f-sev" }, icon(sev.icon, "i sm")),
    el(
      "div",
      { class: "f-body" },
      el("p", { class: "f-label" }, sev.label, showRate ? ` · ${fmtPct(f.rate, 0)} of lines like this denied` : "", f.line && compact ? ` · ${lineLabel(f.line)}` : ""),
      el("p", { class: "f-title" }, f.title.replace(/\.$/, "")),
      !compact && f.detail ? el("p", { class: "f-detail" }, f.detail) : null,
      f.action ? el("p", { class: "f-fix" }, el("b", {}, "Fix: "), f.action) : null,
      fixCtx && f.fixes?.length ? fixRow(fixCtx.x, f, fixCtx.line) : null,
      links.length ? el("p", { class: "f-links" }, ...links) : null,
    ),
  );
}

/* ---------------------------------------------------------------- fixes */

// One choice per finding: the claim (its file and place in it), the
// finding, and its line.
const fixKey = (x, f, line) => [x.file, x.seq, f.key, line ?? "claim"].join("\u0001");
const FIX_VALUE = /^[A-Za-z0-9./ -]{1,50}$/;

function chooseFix(x, f, line, i, value, { toggle = true } = {}) {
  const c = state.check;
  const k = fixKey(x, f, line);
  const o = f.fixes[i];
  const cur = c.chosen.get(k);
  if (toggle && cur && cur.i === i && value == null) c.chosen.delete(k);
  else c.chosen.set(k, { file: x.file, seq: x.seq, id: x.id, i, label: o.label, routine: o.routine, value: value ?? null, ops: o.ops.map((op) => (op.op === "prior_auth" ? { ...op, value: value ?? "" } : { ...op })) });
  c.asking = null;
}

// Every finding on the current results with its claim and line.
function fixable() {
  const out = [];
  for (const x of state.check.result?.claims || []) {
    for (const f of x.findings) if (f.fixes?.length) out.push({ x, f, line: null });
    x.lines.forEach((l, i) => { for (const f of l.findings) if (f.fixes?.length) out.push({ x, f, line: i }); });
  }
  return out;
}

function refreshFixes(focusSel) {
  renderCheckResults();
  if (focusSel) document.querySelector(focusSel)?.focus({ preventScroll: true });
}

function fixRow(x, f, line) {
  const c = state.check;
  const k = fixKey(x, f, line);
  const cur = c.chosen.get(k);
  const row = el("div", { class: "f-fixes", role: "group", "aria-label": "Fixes to make in the file" });
  f.fixes.forEach((o, i) => {
    const id = `${k}#${i}`;
    const on = cur?.i === i;
    if (o.ask && c.asking === id) {
      const input = el("input", { class: "search-input fix-input", value: cur?.value || "", placeholder: o.ask, "aria-label": o.ask, maxlength: 50, autocomplete: "off", spellcheck: "false" });
      input.addEventListener("input", () => input.setCustomValidity(""));
      row.append(
        el(
          "form",
          {
            class: "fix-ask",
            onsubmit: (e) => {
              e.preventDefault();
              const v = input.value.trim();
              if (!FIX_VALUE.test(v)) {
                input.setCustomValidity("Letters, digits, spaces, hyphens, periods and slashes, up to 50");
                input.reportValidity();
                return;
              }
              chooseFix(x, f, line, i, v, { toggle: false });
              refreshFixes(`[data-fix="${CSS.escape(id)}"]`);
            },
          },
          input,
          el("button", { class: "btn sm primary", type: "submit" }, "Use it"),
          el("button", { class: "btn ghost sm", type: "button", onclick: () => { c.asking = null; refreshFixes(`[data-fix="${CSS.escape(id)}"]`); } }, "Cancel"),
        ),
      );
      requestAnimationFrame(() => input.focus());
      return;
    }
    row.append(
      el(
        "button",
        {
          class: `btn sm fix-opt${on ? " on" : ""}`,
          type: "button",
          "aria-pressed": on ? "true" : "false",
          "data-fix": id,
          title: on ? "Chosen: click to undo the choice" : o.routine ? "Routine paperwork, safe to make" : "A change to how the claim is billed: make sure the notes support it",
          onclick: () => {
            if (o.ask && !on) c.asking = id;
            else chooseFix(x, f, line, i);
            refreshFixes(`[data-fix="${CSS.escape(id)}"]`);
          },
        },
        icon(on ? "check" : "wrench", "i xs"),
        on && cur.value ? `${o.label}: ${cur.value}` : o.label,
        o.routine ? el("span", { class: "fix-tag" }, "Routine") : null,
      ),
    );
  });
  return row;
}

// The routine fixes: the first routine option of each finding.
function routineFixes() {
  return fixable()
    .map((r) => ({ ...r, i: r.f.fixes.findIndex((o) => o.routine) }))
    .filter((r) => r.i >= 0);
}

function chooseRoutine() {
  const c = state.check;
  const list = routineFixes();
  const all = list.every((r) => c.chosen.get(fixKey(r.x, r.f, r.line))?.i === r.i);
  for (const r of list) {
    const k = fixKey(r.x, r.f, r.line);
    if (all) c.chosen.delete(k);
    else chooseFix(r.x, r.f, r.line, r.i, null, { toggle: false });
  }
  refreshFixes();
}

// A group's findings the same fix can be made on, with no value to type.
function groupFixes(g) {
  const list = fixable().filter((r) => r.f.key === g.key);
  if (!list.length || list.some((r) => r.f.fixes[0].ask)) return [];
  const label = list[0].f.fixes[0].label;
  return list.every((r) => r.f.fixes[0].label === label) ? list : [];
}

function renderFixBar() {
  const host = checkRefs?.fixbar;
  if (!host) return;
  const c = state.check;
  const n = c.chosen.size;
  host.classList.toggle("on", n > 0);
  host.textContent = "";
  if (!n) return;
  const claims = new Set([...c.chosen.values()].map((v) => `${v.file}\u0001${v.seq}`)).size;
  host.append(
    el("span", { class: "b-count" }, `${plural(n, "fix", "fixes")} chosen on ${plural(claims, "claim")}`),
    el("button", { class: "btn primary", type: "button", onclick: applyFixes, disabled: c.fixing ? "" : null }, icon("wrench", "i sm"), c.fixing ? "Making them…" : "Make the fixes"),
    el("button", { class: "btn ghost", type: "button", onclick: () => { c.chosen = new Map(); c.asking = null; refreshFixes(); } }, "Clear"),
  );
}

async function applyFixes() {
  const c = state.check;
  if (!c.chosen.size || !c.files || c.fixing) return;
  c.fixing = true;
  renderFixBar();
  try {
    const byFile = new Map();
    for (const ch of c.chosen.values()) {
      if (!byFile.has(ch.file)) byFile.set(ch.file, new Map());
      const claims = byFile.get(ch.file);
      if (!claims.has(ch.seq)) claims.set(ch.seq, { claim: ch.seq, id: ch.id, ops: [] });
      claims.get(ch.seq).ops.push(...ch.ops);
    }
    const out = await runFix(c.files.filter((f) => byFile.has(f.name)).map((f) => ({ name: f.name, text: f.text, edits: [...byFile.get(f.name).values()] })));
    const failed = out.filter((r) => r.error);
    const done = out.filter((r) => !r.error);
    const made = done.reduce((n, r) => n + r.changes.length, 0);
    if (!made) throw new Error([...failed.map((r) => `${r.name}: ${r.error}`), ...done.flatMap((r) => r.skipped)].join("; ") || "nothing was changed");
    const next = c.files.map((f) => done.find((r) => r.name === f.name) || f).map((f) => ({ name: f.name, text: f.text })).filter((f) => f.text);
    const log = c.fixlog || { changes: [], held: [], skipped: [] };
    const undo = [...c.undo, { files: c.files, fixlog: c.fixlog }];
    const fixlog = {
      changes: [...log.changes, ...done.flatMap((r) => r.changes.map((ch) => ({ ...ch, file: r.name })))],
      held: [...log.held, ...done.flatMap((r) => r.held.map((h) => ({ ...h, file: r.name })))],
      skipped: [...log.skipped, ...done.flatMap((r) => r.skipped), ...failed.map((r) => `${r.name}: ${r.error}`)],
      emptied: [...(log.emptied || []), ...done.filter((r) => !r.text).map((r) => r.name)],
    };
    const res = await runCheck(next);
    c.undo = undo;
    c.fixlog = fixlog;
    checkDone(res, null, next, true);
    toast(`${plural(made, "change")} made, and checked again`);
    checkRefs?.results.querySelector(".ck-fixed")?.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
  } catch (err) {
    toast(`Couldn’t make the fixes: ${err.message || err}`);
  } finally {
    c.fixing = false;
    renderFixBar();
  }
}

async function undoFixes() {
  const c = state.check;
  const prev = c.undo.at(-1);
  if (!prev) return;
  try {
    const res = await runCheck(prev.files);
    c.undo = c.undo.slice(0, -1);
    c.fixlog = prev.fixlog;
    checkDone(res, null, prev.files, true);
    toast("Last fixes undone");
  } catch (err) {
    toast(`Couldn’t undo: ${err.message || err}`);
  }
}

// demo-claims.837 → demo-claims-corrected.837
const fixedName = (name) => (/-corrected(\.[^.]*)?$/.test(name) ? name : name.replace(/(\.[^.]*)?$/, (ext) => `-corrected${ext}`));

function downloadFixed(f) {
  const csv = !/^\s*(\ufeff)?\s*(ISA|GS|ST)/.test(f.text);
  const a = el("a", { href: URL.createObjectURL(new Blob([f.text], { type: csv ? "text/csv" : "text/plain" })), download: fixedName(f.name) });
  document.body.appendChild(a);
  a.click();
  setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 60000);
}

function fixedCard() {
  const c = state.check;
  const log = c.fixlog;
  if (!log) return null;
  const byClaim = new Map();
  for (const ch of log.changes) {
    const k = `${ch.file}\u0001${ch.claim}`;
    if (!byClaim.has(k)) byClaim.set(k, { claim: ch.claim, what: [] });
    byClaim.get(k).what.push(ch.what);
  }
  const heldN = log.held.length;
  const files = c.files || [];
  return el(
    "section",
    { class: "card ck-fixed", "aria-label": "Corrected batch" },
    el(
      "div",
      { class: "card-head" },
      el(
        "div",
        {},
        el("h3", { class: "card-title" }, "Corrected batch"),
        el("p", { class: "card-sub" }, `${plural(log.changes.length, "change")} on ${plural(byClaim.size, "claim")}${heldN ? `, ${plural(heldN, "claim")} held back` : ""}. Checked again below. Everything else in the file is as it came in.`),
      ),
      el(
        "div",
        { class: "btn-row" },
        el("button", { class: "btn", type: "button", onclick: undoFixes, disabled: c.undo.length ? null : "" }, icon("undo", "i sm"), "Undo"),
        ...files.map((f) => el("button", { class: "btn primary", type: "button", onclick: () => downloadFixed(f) }, icon("download", "i sm"), files.length > 1 ? fixedName(f.name) : `Download ${fixedName(f.name)}`)),
      ),
    ),
    files.length ? null : el("p", { class: "fx-empty" }, "Every claim is held back, so there’s nothing left to send. Undo to bring them back."),
    el(
      "details",
      { class: "fx-list" },
      el("summary", {}, "What changed"),
      el("ul", {}, ...[...byClaim.values()].map((v) => el("li", {}, el("span", { class: "mono strong" }, v.claim), el("span", {}, v.what.join(". "), ".")))),
      log.skipped.length ? el("p", { class: "fx-skipped" }, icon("alert", "i xs"), `Not made: ${log.skipped.join("; ")}.`) : null,
    ),
  );
}

// Claims sent and not settled: waiting, overdue, or rejected.
const openSent = () => (matching()?.ready ? matching().claims.filter((c) => ["waiting", "overdue", "rejected"].includes(c.status) || c.issues.includes("rejected")).length : 0);

// A claim sent, by its key: what #/claims/KEY links to from a claim check.
const msClaim = (key) => matching()?.claims.find((x) => x.key === key) || null;

// Arriving at #/claims/KEY: that claim alone, opened on its way so far. Once
// per arrival, so filters changed afterwards stay.
function msRouteToClaim(key) {
  const c = msClaim(key);
  if (!c || state.ms.routed === key) return;
  state.ms = { ...msDefaults(), view: "all", q: c.id, open: new Set([key]), routed: key };
}

function checkFiltered() {
  const c = state.check;
  const res = c.result;
  if (!res) return [];
  const q = c.q.trim().toLowerCase();
  return res.claims.filter((x) => {
    if (c.group) return claimFindings(x).some((f) => f.key === c.group);
    if (c.view === "todo" && !(x.status === "fix" || x.status === "risk")) return false;
    if (c.view === "review" && x.status !== "review") return false;
    if (c.view === "clear" && x.status !== "clear") return false;
    if (c.payer !== "all" && (x.payer_id || `?${x.payer}`) !== c.payer) return false;
    if (q) {
      const hay = [x.id, x.file, x.payer, x.frequency === "7" ? "replacement corrected" : "", CHECK_STATUS[x.status].label, ...x.lines.map((l) => `${l.code} ${l.mods || ""}`), ...claimFindings(x).map((f) => `${f.title} ${f.carc || ""}`)].join(" ").toLowerCase();
      if (!q.split(/\s+/).every((t) => hay.includes(t))) return false;
    }
    return true;
  });
}

function renderCheckResults() {
  if (!checkRefs) return;
  const { results: host, headActions } = checkRefs;
  host.textContent = "";
  headActions.textContent = "";
  const res = state.check.result;
  renderFixBar();
  if (!res) return;
  const s = res.summary;
  if (res.claims.length) {
    const routine = routineFixes();
    const allRoutine = routine.length && routine.every((r) => state.check.chosen.get(fixKey(r.x, r.f, r.line))?.i === r.i);
    headActions.append(
      routine.length
        ? el("button", { class: `btn${allRoutine ? " on" : ""}`, type: "button", onclick: chooseRoutine, "aria-pressed": allRoutine ? "true" : "false", title: "Frequency codes, payer claim numbers, and duplicates held back. Coding fixes are chosen claim by claim." }, icon(allRoutine ? "check" : "wrench", "i sm"), allRoutine ? `${plural(routine.length, "routine fix", "routine fixes")} chosen` : `Choose ${plural(routine.length, "routine fix", "routine fixes")}`)
        : null,
      el("button", { class: "btn", type: "button", onclick: openFilingSettings, title: "Days from the date of service to get a claim to each payer" }, icon("clock", "i sm"), "Filing limits"),
      el("button", { class: "btn", type: "button", onclick: copyFixList, disabled: s.fix + s.risk + s.review ? null : "" }, icon("copy", "i sm"), "Copy fix list"),
      el("button", { class: "btn", type: "button", onclick: exportCheck }, icon("download", "i sm"), "Export CSV"),
    );
  }
  const problems = res.files.filter((f) => f.warnings.length);
  const notes = problems.length
    ? el("details", { class: "card ck-notes" }, el("summary", {}, icon("alert", "i sm"), `Reading notes for ${plural(problems.length, "file")}`), el("ul", { class: "notes muted" }, ...problems.flatMap((f) => f.warnings.slice(0, 8).map((w) => el("li", {}, el("span", { class: "mono" }, f.name), `: ${w}`)))))
    : null;
  const fixed = fixedCard();
  if (!res.claims.length && fixed) {
    host.append(fixed);
    return;
  }
  if (!res.claims.length) {
    host.append(el("div", { class: "card empty-state" }, el("h2", {}, "No claims could be read"), el("p", {}, "Payer Drift reads 837P and 837I batches, and CSVs with a payer and a procedure code on each row. Download the CSV template to see the columns.")), notes || "");
    return;
  }
  const tile = (label, ic, value, small, sub) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, sub));
  const toFix = s.fix + s.risk;
  host.append(
    el("h2", { class: "ck-heading" }, `${plural(s.claims, "claim")} checked`, el("span", { class: "muted" }, `${res.files.filter((f) => f.claims).map((f) => f.name).join(", ")} · as of ${fmtDate(res.as_of, "long")}`)),
    el(
      "section",
      { class: "kpis", "aria-label": "Check figures" },
      tile("Fix before sending", "octagon", fmtInt(toFix), `of ${fmtInt(s.claims)}`, toFix ? `${fmtInt(s.fix)} likely denied · ${fmtInt(s.risk)} at risk` : "Nothing learned says these will be denied"),
      tile("Payments at risk", "dollar", fmtMoney(s.at_risk), null, s.expected > 0 ? `of about ${fmtMoney(s.expected)} these claims should pay` : "No payer history to value them"),
      tile("Worth a look", "info", fmtInt(s.review), null, s.review ? "New payers or codes, resent claims, filing deadlines" : "Nothing unusual"),
      tile("Clear to send", "checkCircle", fmtInt(s.clear), null, `${fmtPct(s.claims ? s.clear / s.claims : 0, 0)} of the batch · ${plural(s.lines, "line")} in all`),
    ),
  );
  if (fixed) host.appendChild(fixed);
  if (notes) host.appendChild(notes);

  const groups = s.groups.slice(0, 8);
  if (groups.length) {
    const c = state.check;
    host.appendChild(
      el(
        "section",
        { class: "card ck-groups" },
        el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "What to fix first"), el("p", { class: "card-sub" }, "Each problem once, across every claim it touches, worst first. Fix the cause and the claims under it clear."))),
        el(
          "ul",
          { class: "ck-group-list" },
          ...groups.map((g) =>
            el(
              "li",
              { class: `ck-group sev-${g.severity}${c.group === g.key ? " is-on" : ""}` },
              el("span", { class: "g-sev", title: SEVERITY[g.severity].label }, icon(SEVERITY[g.severity].icon, "i sm")),
              el("div", { class: "g-main" }, el("p", { class: "g-title" }, g.title.replace(/\.$/, "")), g.action ? el("p", { class: "g-fix" }, g.action) : null, groupFixButton(g)),
              el("div", { class: "g-figs" }, el("strong", {}, plural(g.claims, "claim")), el("span", {}, g.at_risk >= 0.5 ? `${fmtMoney(g.at_risk)} at risk` : g.kind === "duplicate" ? "Don’t resend" : SEVERITY[g.severity].label)),
              el(
                "div",
                { class: "g-actions" },
                el("button", { class: "btn sm", type: "button", "aria-pressed": c.group === g.key ? "true" : "false", onclick: () => { c.group = c.group === g.key ? null : g.key; c.open = new Set(); renderCheckResults(); checkRefs.tableHost?.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" }); } }, c.group === g.key ? "Showing" : "Show claims"),
                g.rule ? el("a", { class: "btn ghost sm", href: `#/rules/${encodeURIComponent(g.rule)}` }, "Rule") : g.drift ? el("a", { class: "btn ghost sm", href: `#/drift/${encodeURIComponent(g.drift)}` }, "Change") : null,
              ),
            ),
          ),
        ),
      ),
    );
  }

  const toolbar = el("div", { class: "toolbar wl-toolbar", role: "group", "aria-label": "Claim filters" });
  const tableHost = el("section", { class: "card ck-table-card" });
  host.append(toolbar, tableHost);
  checkRefs.tableHost = tableHost;
  buildCheckToolbar(toolbar);
  renderCheckTable();
}

// Choose a group's fix on every claim it touches.
function groupFixButton(g) {
  const list = groupFixes(g);
  if (!list.length) return null;
  const c = state.check;
  const label = list[0].f.fixes[0].label;
  const all = list.every((r) => c.chosen.get(fixKey(r.x, r.f, r.line))?.i === 0);
  return el(
    "button",
    {
      class: `link-btn g-apply${all ? " on" : ""}`,
      type: "button",
      "aria-pressed": all ? "true" : "false",
      onclick: () => {
        for (const r of list) {
          if (all) c.chosen.delete(fixKey(r.x, r.f, r.line));
          else chooseFix(r.x, r.f, r.line, 0, null, { toggle: false });
        }
        refreshFixes(`.g-apply[data-group="${CSS.escape(g.key)}"]`);
      },
      "data-group": g.key,
    },
    icon(all ? "check" : "wrench", "i xs"),
    all ? `Chosen: ${label}${list.length > 1 ? ` on all ${list.length}` : ""}` : `${label}${list.length > 1 ? ` on all ${list.length}` : ""}`,
  );
}

function buildCheckToolbar(host) {
  const c = state.check;
  const res = c.result;
  const counts = { todo: res.summary.fix + res.summary.risk, review: res.summary.review, clear: res.summary.clear, all: res.summary.claims };
  const seg = el(
    "div",
    { class: "seg wl-seg", role: "group", "aria-label": "Claims by verdict" },
    ...Object.entries(CHECK_VIEWS).map(([k, label]) =>
      el("button", { type: "button", "aria-pressed": !c.group && c.view === k ? "true" : "false", onclick: () => { c.view = k; c.group = null; renderCheckResults(); } }, label, el("span", { class: "n" }, fmtInt(counts[k]))),
    ),
  );
  const payers = [...new Map(res.claims.map((x) => [x.payer_id || `?${x.payer}`, x.payer])).entries()];
  const sel = el("select", { class: "select", "aria-label": "Filter by payer", onchange: (e) => { c.payer = e.target.value; renderCheckTable(); } }, el("option", { value: "all" }, "All payers"), ...payers.map(([id, name]) => el("option", { value: id }, name)));
  sel.value = c.payer;
  const search = el("input", { class: "search-input", type: "search", placeholder: "Claim, code, payer, reason…", "aria-label": "Search claims", value: c.q, oninput: (e) => { c.q = e.target.value; renderCheckTable(); } });
  host.append(seg, sel, el("div", { class: "search-wrap" }, icon("search", "i sm"), search));
  checkRefs.search = search;
}

function renderCheckTable() {
  const host = checkRefs?.tableHost;
  if (!host) return;
  host.textContent = "";
  const c = state.check;
  const list = checkFiltered();
  const group = c.group ? c.result.summary.groups.find((g) => g.key === c.group) : null;
  host.appendChild(
    el(
      "div",
      { class: "card-head" },
      el("div", {}, el("h3", { class: "card-title" }, group ? plural(list.length, "claim") : `${plural(list.length, "claim")}${c.view === "all" ? "" : ` · ${CHECK_VIEWS[c.view].toLowerCase()}`}`), el("p", { class: "card-sub" }, group ? group.title.replace(/\.$/, "") : "Worst first. Open a claim to see each line, why it’s flagged and how to fix it.")),
      group ? el("button", { class: "chip-filter", type: "button", onclick: () => { c.group = null; renderCheckResults(); } }, "Clear filter", icon("x", "i xs")) : null,
    ),
  );
  if (!list.length) {
    host.appendChild(el("div", { class: "wl-empty" }, icon(c.view === "todo" && !c.q ? "checkCircle" : "search"), el("p", {}, c.view === "todo" && !c.q && c.payer === "all" ? "Nothing to fix: no claim in this batch matches a payer rule or change." : "No claims match these filters.")));
    return;
  }
  const rows = [];
  for (const x of list.slice(0, c.shown)) {
    const key = x.id + x.file;
    const open = c.open.has(key);
    const worst = claimFindings(x).filter((f) => f.severity !== "info").sort((a, b) => "fix risk note".indexOf(a.severity) - "fix risk note".indexOf(b.severity));
    const toggle = () => { if (c.open.has(key)) c.open.delete(key); else c.open.add(key); renderCheckTable(); host.querySelector(`[data-key="${CSS.escape(key)}"]`)?.focus(); };
    rows.push(
      el(
        "tr",
        { class: `ck-row${open ? " is-open" : ""}`, tabindex: 0, "data-key": key, "aria-expanded": open ? "true" : "false", onclick: toggle, onkeydown: (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } } },
        el("td", {}, checkStatusPill(x.status)),
        el("td", {}, el("div", { class: "strong mono" }, x.id), el("div", { class: "sub" }, x.frequency === "7" ? "Replacement claim" : x.file)),
        el("td", {}, x.payer, x.payer_id ? null : el("div", { class: "sub" }, "No history")),
        el("td", {}, x.dos ? fmtDate(x.dos) : el("span", { class: "faint" }, "—")),
        el("td", { class: "ck-codes" }, ...x.lines.slice(0, 4).map((l) => el("span", { class: `code-chip w-${lineWorst(l)}` }, lineLabel(l))), x.lines.length > 4 ? el("span", { class: "faint" }, ` +${x.lines.length - 4}`) : null),
        el("td", { class: "num" }, fmtMoney(x.billed, { cents: true })),
        el("td", { class: "num" }, x.at_risk >= 0.5 ? el("span", { class: "strong" }, fmtMoney(x.at_risk)) : el("span", { class: "faint" }, "—")),
        el("td", { class: "wrap ck-why" }, worst.length ? worst[0].title.replace(/\.$/, "") : el("span", { class: "faint" }, "Nothing flagged"), worst.length > 1 ? el("span", { class: "faint" }, ` · +${worst.length - 1} more`) : null),
        el("td", { class: "chev" }, icon("right", "i sm")),
      ),
    );
    if (open) rows.push(el("tr", { class: "ck-detail-row" }, el("td", { colspan: 9 }, claimDetail(x))));
  }
  host.appendChild(
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table wl-table ck-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Verdict"), el("th", {}, "Claim"), el("th", {}, "Payer"), el("th", {}, "Service date"), el("th", {}, "Lines"), el("th", { class: "num" }, "Billed"), el("th", { class: "num" }, "At risk"), el("th", {}, "What was found"), el("th", { "aria-label": "Open" }))),
        el("tbody", {}, ...rows),
      ),
    ),
  );
  if (list.length > c.shown) host.appendChild(el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { c.shown += 200; renderCheckTable(); } }, `Show more (${fmtInt(list.length - c.shown)} remaining)`)));
}

function claimDetail(x) {
  const lineBlock = (l, i) =>
    el(
      "div",
      { class: "ck-line" },
      el(
        "div",
        { class: "l-head" },
        el("span", { class: "l-n" }, String(i + 1)),
        el("span", { class: `code-chip w-${lineWorst(l)}` }, lineLabel(l)),
        el("span", { class: "muted" }, procedureLabel(l.code)),
        el("span", { class: "l-money" }, `${fmtMoney(l.billed, { cents: true })} billed`, l.expected != null ? ` · expect ${fmtMoney(l.expected, { cents: true })}` : "", l.dos && l.dos !== x.dos ? ` · ${fmtDate(l.dos)}` : ""),
      ),
      l.findings.length ? el("div", { class: "l-findings" }, ...l.findings.map((f) => findingNode(f, { fixCtx: { x, line: i } }))) : el("p", { class: "l-ok" }, icon("check", "i xs"), "Nothing flagged on this line"),
    );
  return el(
    "div",
    { class: "ck-detail" },
    x.findings.length ? el("div", { class: "l-findings claim-level" }, ...x.findings.map((f) => findingNode(f, { fixCtx: { x, line: null } }))) : null,
    ...x.lines.map(lineBlock),
  );
}

function procedureLabel(code) {
  for (const p of state.report.payers) {
    const hit = p.codes?.find((c) => c.code === code);
    if (hit) return hit.label;
  }
  return state.report.worklist?.codes?.[code] || "";
}

function fixListText() {
  const res = state.check.result;
  const out = [`Claims to fix before sending · checked ${fmtDate(res.as_of, "long")}`, ""];
  for (const x of res.claims.filter((c) => c.status !== "clear")) {
    out.push(`${x.id} · ${x.payer}${x.dos ? ` · ${fmtDate(x.dos, "long")}` : ""} · ${CHECK_STATUS[x.status].label}${x.at_risk >= 0.5 ? `, ${fmtMoney(x.at_risk)} at risk` : ""}`);
    const order = ["fix", "risk", "note"];
    for (const f of claimFindings(x).filter((f) => f.severity !== "info").sort((a, b) => order.indexOf(a.severity) - order.indexOf(b.severity))) {
      out.push(`  ${f.line ? `${lineLabel(f.line)}: ` : ""}${f.title.replace(/\.$/, "")}.`);
      if (f.action) out.push(`  Fix: ${f.action}`);
    }
    out.push("");
  }
  const s = res.summary;
  out.push(`${fmtInt(s.fix + s.risk)} of ${plural(s.claims, "claim")} to fix, ${fmtMoney(s.at_risk)} of about ${fmtMoney(s.expected)} at risk.`);
  return out.join("\n");
}

async function copyFixList() {
  await copyText(fixListText());
  toast("Fix list copied");
}

function exportCheck() {
  const res = state.check.result;
  const esc = (v) => {
    const s = String(v ?? "");
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const head = ["verdict", "claim", "file", "payer", "payer_id", "date_of_service", "line", "code", "modifiers", "units", "billed", "expected", "at_risk", "finding_severity", "finding", "detail", "fix", "reason", "rule"];
  const rows = [];
  for (const x of res.claims) {
    const base = [x.status, x.id, x.file, x.payer, x.payer_id || ""];
    for (const f of x.findings) rows.push([...base, x.dos || "", "", "", "", "", x.billed.toFixed(2), x.expected?.toFixed(2) ?? "", x.at_risk.toFixed(2), f.severity, f.title, f.detail, f.action, f.carc || "", f.rule || ""]);
    x.lines.forEach((l, i) => {
      const lb = [...base, l.dos || "", i + 1, l.code, (l.mods || "").split(":").join(" "), l.units, l.billed.toFixed(2), l.expected?.toFixed(2) ?? "", l.at_risk.toFixed(2)];
      if (!l.findings.length) rows.push([...lb, "", "", "", "", "", ""]);
      for (const f of l.findings) rows.push([...lb, f.severity, f.title, f.detail, f.action, f.carc || "", f.rule || ""]);
    });
  }
  const csv = [head, ...rows].map((row) => row.map(esc).join(",")).join("\n");
  const a = el("a", { href: URL.createObjectURL(new Blob([csv], { type: "text/csv" })), download: `claim-check-${res.as_of}.csv` });
  document.body.appendChild(a);
  a.click();
  setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 60000);
}

/* =========================================================== claims sent */

let msRefs = null;
let msCache = null;

const MS_KIND = {
  batch_rejected: { label: "Batch rejected (999)", icon: "octagon" },
  rejected: { label: "Rejected (277CA)", icon: "ban" },
  lost_batch: { label: "Batch never answered", icon: "folder" },
  no_response: { label: "No answer", icon: "clock" },
  no_remittances: { label: "No remittances yet", icon: "info" },
  missing_lines: { label: "Lines left off", icon: "grid" },
  recoded: { label: "Paid as another code", icon: "copy" },
  slow: { label: "Slower than usual", icon: "activity" },
};
const MS_STATUS = {
  rejected: { label: "Rejected", icon: "octagon", cls: "st-bad" },
  overdue: { label: "Overdue", icon: "alert", cls: "st-bad" },
  waiting: { label: "Waiting", icon: "clock", cls: "st-wait" },
  paid: { label: "Paid", icon: "checkCircle", cls: "st-good" },
  partial: { label: "Partly decided", icon: "alert", cls: "st-work" },
  denied: { label: "Denied", icon: "ban", cls: "st-bad" },
};
const MS_ISSUE = {
  rejected: "Not sent again",
  no_ack: "Never acknowledged",
  no_response: "No answer in time",
  slow: "Past the payer’s old time",
  resubmitted: "Corrected claim",
  missing_lines: "Lines left off",
  recoded: "Paid as another code",
  other_payer: "Answered by another payer",
  no_remittances: "No remittances from this payer",
};
const MS_LINE = {
  waiting: { label: "Waiting", cls: "st-wait", icon: "clock" },
  paid: { label: "Paid", cls: "st-good", icon: "checkCircle" },
  denied: { label: "Denied", cls: "st-bad", icon: "ban" },
  missing: { label: "No decision", cls: "st-bad", icon: "alert" },
  recoded: { label: "Paid as another code", cls: "st-work", icon: "copy" },
};
const MS_VIEWS = { rejected: "Rejected", overdue: "Overdue", issues: "Answered, not as sent", waiting: "Waiting", all: "All" };
// A claim's way from being sent to being decided: what each step was, and
// whether it went well.
const MS_STEP = {
  sent: { label: "Sent", cls: "st-wait", icon: "upload" },
  resent: { label: "Sent again", cls: "st-wait", icon: "rotate" },
  corrected: { label: "Corrected claim sent", cls: "st-wait", icon: "rotate" },
  voided: { label: "Void sent", cls: "st-wait", icon: "x" },
  batch_accepted: { label: "Batch accepted · 999", cls: "st-good", icon: "check" },
  batch_rejected: { label: "Batch rejected · 999", cls: "st-bad", icon: "octagon" },
  received: { label: "Received · 277CA", cls: "st-wait", icon: "arrowRight" },
  accepted: { label: "Accepted · 277CA", cls: "st-good", icon: "checkCircle" },
  rejected: { label: "Rejected · 277CA", cls: "st-bad", icon: "ban" },
  not_found: { label: "Not found · 277CA", cls: "st-bad", icon: "search" },
  error: { label: "No answer possible · 277CA", cls: "st-bad", icon: "alert" },
  paid: { label: "Paid", cls: "st-good", icon: "dollar" },
  denied: { label: "Denied", cls: "st-bad", icon: "ban" },
  partial: { label: "Partly decided", cls: "st-work", icon: "alert" },
  reversed: { label: "Payment reversed", cls: "st-work", icon: "rotate" },
};
const msRejected = (c) => c.status === "rejected";
const NEEDS_REMITTANCES_SENT = "Claims sent are matched with the remittances that answer them: add them together with your 835s or remittance CSV, or add those on the Data page first.";

const matching = () => state.report.matching || null;
const msUrl = (p) => `#/claims/${encodeURIComponent(p.id)}`;
const msPayerName = (id) => matching()?.payers.find((p) => p.payer_id === id)?.payer || payerName(id);
const filingDays = (payerId) => Number(work.data.settings.payer_filing?.[payerId]) || Number(work.data.settings.filing_days) || 90;
const filingDeadline = (c) => (c.dos ? toMs(c.dos) + filingDays(c.payer_id) * DAY : null);
const msAnswered = (c) => c.status !== "waiting" && c.status !== "overdue" && c.status !== "rejected";
const lineName = (l) => l.code + (l.mods ? `-${l.mods.replace(/:/g, "-")}` : "");

function msRows() {
  const m = matching();
  if (!m?.ready) return [];
  const key = `${wlAsOf()}|${work.data.settings.filing_days}|${JSON.stringify(work.data.settings.payer_filing || {})}`;
  if (msCache?.m === m && msCache.key === key) return msCache.rows;
  const now = wlAsOf();
  const rows = m.claims.map((c) => {
    const due = filingDeadline(c);
    return { c, due, left: due == null || msAnswered(c) ? null : Math.round((due - now) / DAY), view: c.status === "rejected" ? "rejected" : c.status === "overdue" ? "overdue" : c.status === "waiting" ? "waiting" : "issues" };
  });
  msCache = { m, key, rows };
  return rows;
}

function msDefaultView() {
  const rows = msRows();
  return ["rejected", "overdue", "issues", "waiting"].find((v) => rows.some((r) => r.view === v)) || "all";
}

function claimsPage(route) {
  const m = matching();
  // Arriving from a claim check link filters to its claim; arriving
  // without one after that starts from the page's own view again.
  if (route.id) msRouteToClaim(route.id);
  else if (state.ms.routed) state.ms = msDefaults();
  const page = el("main", { class: "page", id: "main" });
  const head = el("div", { class: "btn-row" });
  const t = m?.totals;
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("file", "i sm"), "Claims sent"),
        el("h1", {}, "Every claim, ", el("em", {}, "answered"), "."),
        el("p", {}, "The claims you sent (837s or a claims CSV) are matched with the 999 and 277CA acknowledgments that say where each one got to, and with the remittances that answer them. Payer Drift learns how long each payer takes to answer and flags what it hasn’t: batches and claims rejected before a payer took them, claims past their time, batches that never arrived, lines left off a remittance and lines paid under another code."),
        m?.ready ? el("p", { class: "source-line" }, icon("file", "i sm"), `${plural(t.sent, "claim")} sent ${fmtDate(m.first_sent, "long")} to ${fmtDate(m.last_sent, "long")} · ${m.acks ? `acknowledged through ${fmtDate(m.acks.last, "long")} · ` : ""}matched with remittances through ${fmtDate(m.as_of, "long")}`) : null,
      ),
      head,
    ),
  );
  if (!m) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "No claim matching in this report"), el("p", {}, "This report was made by an older version of Payer Drift.")));
    return page;
  }
  const intake = el("section", { class: "card intake ms-intake", id: "claims-sent" });
  const scrollToIntake = () => intake.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
  head.append(
    ...[
      el("button", { class: `btn${m.ready ? "" : " primary"}`, type: "button", onclick: scrollToIntake }, icon("upload", "i sm"), m.ready ? "Add claims sent" : "Add the claims you sent"),
      m.ready ? el("button", { class: "btn", type: "button", onclick: openFilingSettings }, icon("clock", "i sm"), "Filing limits") : null,
      m.claims.length ? el("button", { class: "btn", type: "button", onclick: () => exportClaims(null) }, icon("download", "i sm"), "Export CSV") : null,
    ].filter(Boolean),
  );
  msRefs = { page, intake };
  if (!m.ready) {
    page.appendChild(
      el(
        "div",
        { class: "card empty-state ms-empty" },
        el("div", { class: "dz-icon" }, icon("file")),
        el("h2", {}, "Add the claims you sent"),
        el("p", {}, "Remittances only show the claims a payer answered. Add the 837s you sent, or a claims CSV with the date each was sent, to find the ones it never answered, batches it never received and lines it left off."),
      ),
      intake,
    );
    buildMsIntake();
    return page;
  }

  const rate = t.sent ? t.answered / t.sent : 0;
  const tile = (label, ic, value, small, sub) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, sub));
  const lineIssues = t.missing_lines + t.recoded_lines;
  const a = m.acks;
  page.appendChild(
    el(
      "section",
      { class: `kpis${a ? " ms-kpis-5" : ""}`, "aria-label": "Claim matching figures" },
      a
        ? tile(
            "Rejected",
            "octagon",
            fmtMoney(a.rejected_billed),
            null,
            a.rejected
              ? `${plural(a.rejected, "claim")} not sent again · ${fmtPct(a.claims ? a.accepted_first / a.claims : 0, 1)} accepted the first time`
              : `Every rejection was sent again · ${fmtPct(a.claims ? a.accepted_first / a.claims : 0, 1)} accepted the first time`,
          )
        : null,
      tile("Overdue", "alert", fmtMoney(t.overdue_billed), null, t.overdue ? `${plural(t.overdue, "claim")} past the payer’s usual time` : "Every claim is inside its payer’s time"),
      tile("Waiting", "clock", fmtMoney(t.waiting_billed), null, `${plural(t.waiting, "claim")} not answered yet, still on time`),
      tile("Answered", "checkCircle", fmtPct(rate, 1), null, `${fmtInt(t.answered)} of ${fmtInt(t.sent)}${t.median_days != null ? ` · median ${plural(Math.round(t.median_days), "day")}` : ""}`),
      tile("Lines not paid as sent", "grid", fmtInt(lineIssues), null, lineIssues ? [t.missing_lines ? `${fmtInt(t.missing_lines)} left off` : null, t.recoded_lines ? `${fmtInt(t.recoded_lines)} paid as another code` : null].filter(Boolean).join(" · ") : "Every answered line was decided as sent"),
    ),
  );

  const listHost = el("section", { class: "rules-list ms-list", "aria-label": "What the matching found" });
  const toolbar = el("div", { class: "toolbar wl-toolbar", role: "group", "aria-label": "Claim filters" });
  const tableHost = el("section", { class: "card ck-table-card ms-table-card" });
  page.append(listHost, el("div", { class: "ms-grid" }, msAgingCard(m), msPayersCard(m)));
  if (m.claims.length) page.append(toolbar, tableHost);
  const um = msUnmatchedCard(m);
  if (um) page.append(um);
  page.append(msMethodCard(m), intake);
  Object.assign(msRefs, { listHost, toolbar, tableHost });
  if (state.ms.view == null) state.ms.view = msDefaultView();
  renderMsPatterns();
  if (m.claims.length) {
    buildMsToolbar();
    renderMsTable();
  }
  buildMsIntake();
  if (route.id) requestAnimationFrame(() => focusMsPattern(route.id));
  return page;
}

function renderMsPatterns() {
  const host = msRefs.listHost;
  const m = matching();
  host.textContent = "";
  if (!m.patterns.length) {
    host.appendChild(
      el(
        "div",
        { class: "card empty-state up-clear" },
        el("div", { class: "dz-icon" }, icon("checkCircle")),
        el("h2", {}, "Every claim answered as sent"),
        el("p", {}, `No claim is past its payer’s usual time, and every answered line was decided as sent. ${plural(m.totals.waiting, "claim")} are waiting, all on time.`),
      ),
    );
    return;
  }
  host.append(...m.patterns.map((p, i) => msCard(p, i)));
}

function msCard(p, i) {
  const kind = MS_KIND[p.kind] || MS_KIND.no_response;
  const drift = p.drift ? driftById(p.drift) : null;
  const unanswered = ["batch_rejected", "rejected", "lost_batch", "no_response", "no_remittances", "slow"].includes(p.kind);
  const rows = msRows().filter((r) => r.c.pattern === i);
  const now = wlAsOf();
  const oldestDue = rows.reduce((a, r) => (r.due != null && (a == null || r.due < a) ? r.due : a), null);
  const pastFiling = unanswered ? rows.filter((r) => r.due != null && r.due < now).length : 0;
  const sev = p.severity === "high" ? "high" : p.severity === "medium" ? "medium" : "low";
  let evidence = null;
  const codes = p.codes || [];
  if (codes.length) {
    const max = Math.max(...codes.map((c) => c.amount), 1);
    evidence = el(
      "div",
      { class: "up-ev ms-ev", role: "table", "aria-label": "Lines by code" },
      el("div", { class: "up-ev-row up-ev-head", role: "row" }, el("span", { role: "columnheader" }, p.kind === "recoded" ? "Billed → paid as" : "Code"), el("span", { role: "columnheader" }, p.kind === "recoded" ? "Allowed less than the code billed" : "Billed, with no decision"), el("span", { role: "columnheader", class: "num" }, "Lines"), el("span", { role: "columnheader", class: "num" }, p.kind === "recoded" ? "Less" : "Billed")),
      ...codes.slice(0, 6).map((c) =>
        el(
          "div",
          { class: "up-ev-row", role: "row" },
          el("span", { class: "up-ev-code", role: "cell" }, el("b", { class: "mono" }, c.paid_as ? `${c.code} → ${c.paid_as}` : c.code), el("span", {}, procedureLabel(c.code))),
          el("span", { class: "up-ev-bar", role: "cell" }, el("span", { class: "up-bar", "aria-hidden": "true" }, el("i", { style: { width: `${Math.max(2, (c.amount / max) * 100)}%` } }))),
          el("span", { class: "num", role: "cell" }, fmtInt(c.lines)),
          el("span", { class: "num strong", role: "cell" }, fmtMoney(c.amount)),
        ),
      ),
      codes.length > 6 ? el("p", { class: "up-ev-more faint" }, `+ ${plural(codes.length - 6, "more code")}`) : null,
    );
  } else if (p.kind === "lost_batch" || (unanswered && rows.length)) {
    const shown = rows.slice(0, 5);
    // What the 999 found wrong, segment by segment.
    const errs = p.kind === "batch_rejected" ? rows[0]?.c.history.find((h) => h.kind === "batch_rejected")?.errors || [] : [];
    evidence = el(
      "div",
      { class: "ms-claims-mini" },
      errs.length ? el("div", { class: "ms-errs", role: "list", "aria-label": "Errors in the 999" }, ...errs.map((e) => el("div", { class: "ms-err", role: "listitem" }, icon("octagon", "i xs"), el("span", { class: "mono" }, e)))) : null,
      ...shown.map((r) => el("div", { class: "ms-mini-row" }, el("span", { class: "mono strong" }, r.c.id), el("span", { class: "muted" }, r.c.dos ? `service ${fmtDate(r.c.dos)}` : ""), el("span", { class: "muted" }, r.c.sent_on ? `sent ${fmtDate(r.c.sent_on)}` : ""), el("span", { class: "num" }, fmtMoney(r.c.billed, { cents: true })))),
      rows.length > shown.length ? el("p", { class: "up-ev-more faint" }, `+ ${plural(rows.length - shown.length, "more claim")}`) : null,
    );
  }
  const moneyLabel = p.kind === "recoded" ? "allowed less than billed codes" : p.kind === "missing_lines" ? "billed with no decision" : p.kind === "slow" ? "billed, paid later than before" : p.kind === "batch_rejected" || p.kind === "rejected" ? "billed, not on file with the payer" : "billed, never answered";
  return el(
    "article",
    { class: `card rule up-card ms-card sev-${sev}`, "data-id": p.id, id: `claims-${p.id.replace(/[^A-Za-z0-9]+/g, "-")}` },
    el(
      "div",
      { class: "rule-main" },
      el(
        "div",
        { class: "rule-top" },
        p.payer_id && payerById(p.payer_id) ? el("a", { class: "rt-payer", href: `#/payer/${encodeURIComponent(p.payer_id)}` }, icon("building", "i xs"), p.payer) : el("span", { class: "rt-payer" }, icon(p.payer_id ? "building" : "database", "i xs"), p.payer),
        el("span", { class: "faint" }, "·"),
        el("span", { class: "up-cause" }, icon(kind.icon, "i xs"), kind.label),
        p.severity === "info" ? null : el("span", { class: `badge ${sev}` }, icon(SEV[sev].icon), p.severity === "high" ? "Act now" : "Follow up"),
      ),
      el("h2", {}, p.title),
      el("p", { class: "up-detail" }, p.detail),
      evidence,
      el("div", { class: "rule-fix" }, icon("bulb", "i sm"), el("p", {}, el("b", {}, p.kind === "slow" ? "What to do. " : "Fix. "), p.fix)),
    ),
    el(
      "aside",
      { class: "rule-side" },
      el("div", {}, el("div", { class: "rs-money" }, fmtMoney(p.amount)), el("div", { class: "rs-sub" }, moneyLabel)),
      el(
        "dl",
        { class: "rs-facts" },
        el("div", {}, el("dt", {}, p.kind === "recoded" || p.kind === "missing_lines" ? "Lines" : "Claims"), el("dd", {}, p.kind === "recoded" || p.kind === "missing_lines" ? `${fmtInt(p.lines)} on ${plural(p.claims, "claim")}` : fmtInt(p.claims))),
        p.batch ? el("div", {}, el("dt", {}, "Batch"), el("dd", { class: "mono" }, p.batch)) : null,
        el("div", {}, el("dt", {}, unanswered ? "Sent" : "Since"), el("dd", {}, p.since ? (p.last && p.last !== p.since ? `${fmtDate(p.since)} → ${fmtDate(p.last)}` : fmtDate(p.since, "long")) : "—")),
        unanswered && oldestDue != null
          ? el("div", {}, el("dt", {}, "Filing limit"), el("dd", {}, pastFiling ? `Passed for ${plural(pastFiling, "claim")}` : `${leftText(Math.round((oldestDue - now) / DAY))} for the oldest`))
          : el("div", {}, el("dt", {}, "Oldest service"), el("dd", {}, p.oldest_dos ? fmtDate(p.oldest_dos) : "—")),
      ),
      el(
        "div",
        { class: "rs-actions" },
        el("button", { class: "btn", type: "button", onclick: () => showMsPatternClaims(i) }, icon("table", "i sm"), `Show ${plural(p.claims, "claim")}`),
        el("button", { class: "btn", type: "button", onclick: () => exportClaims(i) }, icon("download", "i sm"), "Export the list"),
        el("button", { class: "btn ghost", type: "button", onclick: () => copyText(msCallList(p, rows)).then((ok) => ok !== false && toast("Claim list copied")) }, icon("copy", "i sm"), "Copy for a status call"),
        drift ? el("a", { class: "btn ghost", href: `#/drift/${encodeURIComponent(drift.id)}` }, icon("activity", "i sm"), "See the slowdown") : null,
      ),
    ),
  );
}

// A plain list to read out or paste into a portal's status request.
function msCallList(p, rows) {
  const lines = rows.map((r) => {
    const c = r.c;
    const ack = c.ack;
    const payerNo = c.payer_claim_id || ack?.payer_claim_id;
    const bits = [c.id, c.dos ? `service ${c.dos}` : null, c.sent_on ? `sent ${c.sent_on}` : null, `billed ${cents(c.billed)}`, payerNo ? `your claim ${payerNo}` : null, ack && !msAnswered(c) ? `${ack.by}: ${ack.text}${ack.on ? ` (${ack.on})` : ""}${ack.trace ? `, trace ${ack.trace}` : ""}` : null];
    const odd = c.lines.filter((l) => l.status === "missing" || l.status === "recoded").map((l) => (l.paid_as ? `${lineName(l)} paid as ${l.paid_as}` : `${lineName(l)} has no decision`));
    return `- ${bits.filter(Boolean).join(" · ")}${odd.length ? ` · ${odd.join(", ")}` : ""}`;
  });
  return [`${p.payer}: ${p.title}`, p.batch ? `Batch ${p.batch}${p.file ? ` in ${p.file}` : ""}` : null, "", ...lines].filter((x) => x !== null).join("\n");
}

function showMsPatternClaims(i) {
  Object.assign(state.ms, { pattern: i, view: "all", payer: "all", q: "", shown: 50, open: new Set() });
  if (msRefs?.search) msRefs.search.value = "";
  msRefs.toolbar.textContent = "";
  buildMsToolbar();
  renderMsTable();
  msRefs.tableHost.scrollIntoView({ behavior: state.reduceMotion ? "auto" : "smooth", block: "start" });
}

function focusMsPattern(id) {
  const card = msRefs?.listHost?.querySelector(`[data-id="${CSS.escape(id)}"]`);
  const row = card ? null : msRefs?.tableHost?.querySelector(`[data-key="${CSS.escape(id)}"]`);
  if (row) {
    // Below the sticky header, with the toolbar above it in view.
    const y = row.getBoundingClientRect().top + window.scrollY - 250;
    window.scrollTo({ top: Math.max(0, y), behavior: state.reduceMotion ? "auto" : "smooth" });
    row.focus({ preventScroll: true });
    return;
  }
  if (!card) return;
  card.scrollIntoView({ block: "start", behavior: state.reduceMotion ? "auto" : "smooth" });
  card.classList.add("flash");
  setTimeout(() => card.classList.remove("flash"), 2200);
}

// Claims waiting, by days since sent: a bar per age, billed amount.
function msAgingCard(m) {
  const host = el("div", { class: "chart ms-aging" });
  // Axis labels without the unit, which the axis note gives once.
  const rows = m.aging.map((a) => ({ label: a.label.replace(/^Over (\d+) days$/, "$1+").replace(/ days$/, ""), long: a.label, value: a.billed, n: a.claims }));
  // As tall as the payer table beside it, about a row per payer.
  const height = Math.max(220, Math.min(420, 57 * m.payers.length + 40));
  const card = chartCard({
    title: "Waiting, by days since sent",
    sub: `${plural(m.totals.waiting + m.totals.overdue, "claim")} not answered · ${fmtMoney(m.totals.waiting_billed + m.totals.overdue_billed)} billed`,
    host,
    draw: () => barChart(host, { rows, height, axis: (v) => fmtAxis(v, "money"), label: "Claims waiting by days since sent", unit: "days since sent", tip: (r) => [`${fmtMoney(r.value)} billed`, plural(r.n, "claim"), r.long] }),
    table: () => ({ head: ["Days since sent", "Claims", "Billed"], rows: rows.map((r) => [r.long, fmtInt(r.n), fmtMoney(r.value)]), num: [1, 2] }),
  });
  return card;
}

function msPayersCard(m) {
  const acks = !!m.acks;
  const head = ["Payer", "Sent", "Answered", "Median days", "Overdue after", "Waiting", "Overdue", ...(acks ? ["Rejected"] : [])];
  const rows = m.payers.map((p) => {
    const slowed = p.slowed ? driftById(p.slowed.drift) : null;
    const basis = p.basis === "sent" ? "" : p.basis === "service" ? " from service" : "";
    return el(
      "tr",
      {},
      el("td", {}, el("div", { class: "strong" }, p.known ? el("a", { href: `#/payer/${encodeURIComponent(p.payer_id)}` }, p.payer) : p.payer), slowed ? el("a", { class: "sub ms-slow", href: `#/drift/${encodeURIComponent(slowed.id)}` }, icon("activity", "i xs"), `Slower since ${fmtDate(p.slowed.onset)} (was ${p.slowed.before_after} days)`) : !p.known ? el("div", { class: "sub" }, "No remittances from this payer") : null),
      el("td", { class: "num" }, fmtInt(p.sent)),
      el("td", { class: "num" }, p.sent ? fmtPct(p.answered / p.sent, 1) : "—"),
      el("td", { class: "num" }, p.median_days != null ? `${fmtInt(Math.round(p.median_days))}${basis}` : "—"),
      el("td", { class: "num" }, el("span", { title: p.basis === "default" ? "No answers to learn from yet" : `Learned from ${plural(p.learned_from, "answer")}; corrected claims ${p.corrected_after} days` }, `${p.overdue_after} days`)),
      el("td", { class: "num" }, p.waiting ? el("div", {}, fmtMoney(p.waiting_billed), el("div", { class: "sub" }, fmtInt(p.waiting))) : el("span", { class: "faint" }, "—")),
      el("td", { class: "num" }, p.overdue ? el("div", { class: "strong" }, fmtMoney(p.overdue_billed), el("div", { class: "sub" }, fmtInt(p.overdue))) : el("span", { class: "faint" }, "—")),
      acks ? el("td", { class: "num" }, p.rejected ? el("div", { class: "strong" }, fmtMoney(p.rejected_billed), el("div", { class: "sub" }, fmtInt(p.rejected))) : el("span", { class: "faint" }, "—")) : null,
    );
  });
  return el(
    "section",
    { class: "card ms-payers" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Each payer’s time to answer"), el("p", { class: "card-sub" }, "Learned from the claims it answered: overdue past the time 95% of answers took, plus a quarter (at least a week). Corrected claims get their own, longer time."))),
    el("div", { class: "table-x" }, el("table", { class: "data-table" }, el("thead", {}, el("tr", {}, ...head.map((h, i) => el("th", { class: i ? "num" : null }, h)))), el("tbody", {}, ...rows))),
  );
}

function msFiltered(except) {
  const f = state.ms;
  const q = f.q.trim().toLowerCase();
  return msRows().filter((r) => {
    if (except !== "view" && f.view !== "all" && r.view !== f.view) return false;
    if (f.payer !== "all" && r.c.payer_id !== f.payer) return false;
    if (f.pattern != null && r.c.pattern !== f.pattern) return false;
    if (q) {
      const ack = r.c.ack;
      const hay = `${r.c.id} ${r.c.payer_claim_id || ""} ${r.c.payer} ${r.c.batch} ${r.c.lines.map((l) => `${l.code} ${l.mods || ""}`).join(" ")}${ack ? ` ${ack.payer_claim_id || ""} ${ack.trace || ""} ${(ack.codes || []).join(" ")} ${ack.text}` : ""}`.toLowerCase();
      if (!q.split(/\s+/).every((w) => hay.includes(w))) return false;
    }
    return true;
  });
}

function buildMsToolbar() {
  const host = msRefs.toolbar;
  const f = state.ms;
  const base = msFiltered("view");
  const counts = { all: base.length };
  for (const k of ["rejected", "overdue", "issues", "waiting"]) counts[k] = base.filter((r) => r.view === k).length;
  // Rejections come from acknowledgments: without them the tab is empty.
  const views = Object.entries(MS_VIEWS).filter(([k]) => k !== "rejected" || matching().acks || counts.rejected);
  const redo = () => { f.shown = 50; host.textContent = ""; buildMsToolbar(); renderMsTable(); };
  const seg = el(
    "div",
    { class: "seg wl-seg", role: "group", "aria-label": "Claims by status" },
    ...views.map(([k, label]) => el("button", { type: "button", "aria-pressed": f.view === k ? "true" : "false", onclick: () => { f.view = k; redo(); } }, label, el("span", { class: "n" }, fmtInt(counts[k])))),
  );
  const payers = [...new Set(msRows().map((r) => r.c.payer_id))];
  const sel = el("select", { class: "select", "aria-label": "Filter by payer", onchange: (e) => { f.payer = e.target.value; redo(); } }, el("option", { value: "all" }, "All payers"), ...payers.map((id) => el("option", { value: id }, msPayerName(id))));
  sel.value = f.payer;
  const search = el("input", { class: "search-input", type: "search", placeholder: matching().acks ? "Claim, batch, code, status…" : "Claim, batch, code…", "aria-label": "Search claims sent", value: f.q, oninput: (e) => { f.q = e.target.value; f.shown = 50; renderMsTable(); } });
  const pat = f.pattern != null ? matching().patterns[f.pattern] : null;
  host.append(
    ...[
      seg,
      sel,
      pat ? el("button", { class: "chip-filter", type: "button", title: pat.title, onclick: () => { f.pattern = null; f.view = msDefaultView(); redo(); } }, el("span", {}, pat.title), icon("x", "i xs")) : null,
      el("div", { class: "search-wrap" }, icon("search", "i sm"), search),
    ].filter(Boolean),
  );
  msRefs.search = search;
}

function msStatusPill(c) {
  const s = MS_STATUS[c.status] || MS_STATUS.waiting;
  return el("span", { class: `pill ${s.cls}` }, icon(s.icon, "i xs"), s.label);
}

// Where an unanswered claim got to, from its latest acknowledgment.
function msAckLine(c) {
  const a = c.ack;
  if (!a || msAnswered(c)) return null;
  const step = MS_STEP[a.stage] || MS_STEP.received;
  const when = a.on ? fmtDate(a.on) : "";
  const text =
    a.stage === "accepted" ? `Accepted by ${a.by_payer ? "the payer" : a.by} ${when}`
    : a.stage === "received" ? `${a.by_payer ? "Received by the payer" : `Only ${a.by} has it`} · ${when}`
    : a.stage === "batch_accepted" ? `Batch accepted ${when}, no 277CA`
    : a.stage === "batch_rejected" ? `Batch rejected by ${a.by} ${when}`
    : `${a.by_payer ? "Payer" : a.by}: ${a.text}`;
  return el("div", { class: `ms-ack ${step.cls}`, title: `${a.by}${a.on ? `, ${fmtDate(a.on, "long")}` : ""}: ${a.text}${a.codes?.length ? ` (${a.codes.join(", ")})` : ""}` }, icon(step.icon, "i xs"), el("span", {}, text));
}

function msFilingCell(r) {
  if (r.left == null) return el("span", { class: "faint" }, msAnswered(r.c) ? "Answered" : "—");
  const by = `by ${fmtDate(isoDay(r.due))}`;
  if (r.left < 0) return el("div", {}, el("div", { class: "when" }, "Passed"), el("div", { class: "sub" }, "Resend with proof it was sent"));
  return el("div", { class: r.left <= 14 ? "soon" : null }, el("div", { class: "when" }, r.left <= 14 ? icon("clock", "i xs") : null, leftText(r.left)), el("div", { class: "sub" }, by));
}

function renderMsTable() {
  const host = msRefs?.tableHost;
  if (!host) return;
  host.textContent = "";
  const f = state.ms;
  const list = msFiltered();
  const pat = f.pattern != null ? matching().patterns[f.pattern] : null;
  const billed = sumOf(list, (r) => r.c.billed);
  const n = list.length;
  const title = { rejected: `${plural(n, "claim")} rejected, not sent again`, overdue: plural(n, "overdue claim"), waiting: `${plural(n, "claim")} waiting`, issues: `${plural(n, "claim")} answered, not as sent` }[f.view] || plural(n, "claim");
  host.appendChild(
    el(
      "div",
      { class: "card-head" },
      el(
        "div",
        {},
        el("h3", { class: "card-title" }, title),
        el("p", { class: "card-sub" }, list.length ? `${fmtMoney(billed)} billed${pat ? ` · ${pat.title}` : ""}. Oldest first; open a claim to see its way from sending to a decision, and each line.` : "Open a claim to see its way from sending to a decision, and each line."),
      ),
      list.length ? el("button", { class: "btn sm", type: "button", onclick: () => exportClaims(f.pattern, list) }, icon("download", "i sm"), "Export these") : null,
    ),
  );
  if (!list.length) {
    host.appendChild(el("div", { class: "wl-empty" }, icon(f.q ? "search" : "checkCircle"), el("p", {}, f.q || f.payer !== "all" ? "No claims match these filters." : f.view === "overdue" ? "No claim is past its payer’s usual time." : f.view === "rejected" ? "Every rejected claim was sent again." : "No claims here.")));
    return;
  }
  const out = [];
  for (const r of list.slice(0, f.shown)) {
    const c = r.c;
    const open = f.open.has(c.key);
    const toggle = () => { if (f.open.has(c.key)) f.open.delete(c.key); else f.open.add(c.key); renderMsTable(); host.querySelector(`[data-key="${CSS.escape(c.key)}"]`)?.focus(); };
    const waitCell = msAnswered(c)
      ? el("div", {}, el("div", {}, `Answered ${fmtDate(c.answered_on)}`), el("div", { class: "sub" }, `${plural(c.days, "day")} after sending`))
      : msRejected(c)
      ? el("div", { class: "strong" }, el("div", {}, `${plural(c.days, "day")} since`), el("div", { class: "sub" }, c.ack?.on ? `rejected ${fmtDate(c.ack.on)}` : "rejected"))
      : el("div", { class: c.status === "overdue" ? "strong" : null }, el("div", {}, `${plural(c.days, "day")}${c.dated_by_service ? " since service" : ""}`), c.expected_by ? el("div", { class: "sub" }, `${c.status === "overdue" ? "expected by" : "expect by"} ${fmtDate(c.expected_by)}`) : null);
    out.push(
      el(
        "tr",
        { class: `ck-row${open ? " is-open" : ""}`, tabindex: 0, "data-key": c.key, "aria-expanded": open ? "true" : "false", onclick: toggle, onkeydown: (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); toggle(); } } },
        el("td", {}, el("div", { class: "strong mono" }, c.id), c.payer_claim_id || c.ack?.payer_claim_id ? el("div", { class: "sub mono" }, c.payer_claim_id || c.ack.payer_claim_id) : c.submissions > 1 ? el("div", { class: "sub" }, `${c.submissions} submissions`) : null),
        el("td", {}, c.payer),
        el("td", {}, c.dos ? fmtDate(c.dos) : el("span", { class: "faint" }, "—")),
        el("td", {}, c.sent_on ? el("div", {}, fmtDate(c.sent_on), el("div", { class: "sub mono" }, c.batch)) : el("span", { class: "faint" }, "—")),
        el("td", { class: "num" }, cents(c.billed)),
        el("td", {}, msStatusPill(c), msAckLine(c), c.issues.filter((x) => x !== "no_response" && x !== "rejected").length ? el("div", { class: "ms-issues" }, ...c.issues.filter((x) => x !== "no_response" && x !== "rejected").map((x) => el("span", { class: "token" }, MS_ISSUE[x] || x))) : null),
        el("td", {}, waitCell),
        el("td", {}, msFilingCell(r)),
        el("td", { class: "chev" }, icon("right", "i sm")),
      ),
    );
    if (open) out.push(el("tr", { class: "ck-detail-row" }, el("td", { colspan: 9 }, msClaimDetail(r))));
  }
  host.appendChild(
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table wl-table ck-table ms-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Claim"), el("th", {}, "Payer"), el("th", {}, "Service"), el("th", {}, "Sent"), el("th", { class: "num" }, "Billed"), el("th", {}, "Status"), el("th", {}, "Time"), el("th", {}, "Filing limit"), el("th", { "aria-label": "Open" }))),
        el("tbody", {}, ...out),
      ),
    ),
  );
  if (list.length > f.shown) host.appendChild(el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { f.shown += 200; renderMsTable(); } }, `Show more (${fmtInt(list.length - f.shown)} remaining)`)));
}

function msLineWhy(l, c) {
  if (c && msRejected(c) && l.status === "waiting") return c.ack?.stage === "batch_rejected" ? "Never reached the payer: the clearinghouse rejected the whole batch." : "Not decided: the claim was rejected before the payer took it in.";
  if (l.status === "recoded") return `Billed ${l.code}; the payer decided it as ${l.paid_as}${l.reported ? " and said so on the remittance (SVC06)" : " (a line of the same day, not reported as a recode)"}. Allowed ${cents(l.allowed || 0)}${l.expected != null ? `, where ${l.code} would have been allowed ${cents(l.expected)}` : ""}.`;
  if (l.status === "missing") return "No remittance has a decision on this line, paid or denied, though the rest of the claim was decided.";
  if (l.status === "denied") return l.reason ? `Denied: ${l.reason}.` : "Denied.";
  if (l.status === "paid") return `Allowed ${cents(l.allowed || 0)}, paid ${cents(l.paid || 0)}.`;
  return "Waiting for the payer’s decision.";
}

function msClaimDetail(r) {
  const c = r.c;
  const m = matching();
  const p = c.pattern != null ? m.patterns[c.pattern] : null;
  const fact = (k, v) => (v ? el("div", {}, el("dt", {}, k), el("dd", {}, v)) : null);
  const facts = el(
    "dl",
    { class: "ms-facts" },
    fact("Sent", c.sent_on ? fmtDate(c.sent_on, "long") : "Date not in the file (counted from the date of service)"),
    fact("Batch", el("span", { class: "mono" }, `${c.batch} · ${c.file}`)),
    c.submissions > 1 ? fact("Submissions", c.history.some((h) => h.kind === "resent") ? `${c.submissions}: sent again after a rejection` : `${c.submissions}: the latest corrects the first`) : null,
    msAnswered(c) ? fact("Answered", `${fmtDate(c.answered_on, "long")}${c.answered_by ? ` by ${c.answered_by}` : ""}`) : msRejected(c) ? fact("Rejected", `${c.ack?.on ? fmtDate(c.ack.on, "long") : "—"}${c.ack?.by ? ` by ${c.ack.by}` : ""}`) : fact("Expected by", c.expected_by ? fmtDate(c.expected_by, "long") : null),
    c.payer_claim_id || c.ack?.payer_claim_id ? fact("Payer’s claim number", el("span", { class: "mono" }, c.payer_claim_id || c.ack.payer_claim_id)) : null,
    c.ack?.trace ? fact("Clearinghouse trace", el("span", { class: "mono" }, c.ack.trace)) : null,
    !msAnswered(c) && r.due != null ? fact("Filing limit", `${fmtDate(isoDay(r.due), "long")} (${filingDays(c.payer_id)} days from service)`) : null,
  );
  const lineBlock = (l, i) => {
    const s = msRejected(c) && l.status === "waiting" ? { label: "Not on file", cls: "st-bad", icon: "octagon" } : MS_LINE[l.status] || MS_LINE.waiting;
    return el(
      "div",
      { class: "ck-line ms-line" },
      el(
        "div",
        { class: "l-head" },
        el("span", { class: "l-n" }, String(i + 1)),
        el("span", { class: "code-chip" }, lineName(l)),
        el("span", { class: "muted" }, procedureLabel(l.code)),
        el("span", { class: `pill ${s.cls}` }, icon(s.icon, "i xs"), l.status === "recoded" ? `Paid as ${l.paid_as}` : s.label),
        el("span", { class: "l-money" }, `${fmtInt(l.units)} unit${l.units === 1 ? "" : "s"} · billed ${cents(l.billed)}${l.paid != null ? ` · paid ${cents(l.paid)}` : ""}`),
      ),
      el("p", { class: "up-why" }, icon(s.icon, "i xs"), el("span", {}, msLineWhy(l, c))),
    );
  };
  return el("div", { class: "ck-detail ms-detail" }, facts, msJourney(c), ...c.lines.map(lineBlock), p ? el("p", { class: "ms-pat-link" }, el("a", { href: msUrl(p) }, p.title.replace(/\.$/, ""), " →")) : null);
}

const msRefTitle = (h) => (h.kind.startsWith("batch") ? "999 group and set control numbers" : h.kind === "received" ? "Clearinghouse trace number" : ["accepted", "paid", "denied", "partial", "reversed"].includes(h.kind) ? "Payer’s claim number" : "Reference");

// Every step of the claim: each submission, what the clearinghouse and the
// payer acknowledged, and the remittance that answered it.
function msJourney(c) {
  const steps = c.history || [];
  if (steps.length < 2 && !steps.some((h) => MS_STEP[h.kind]?.cls !== "st-wait")) return null;
  const now = wlAsOf();
  const open = !msAnswered(c);
  return el(
    "div",
    { class: "ms-journey" },
    el("h5", {}, "Its way so far"),
    el(
      "ol",
      { class: "ms-steps" },
      ...steps.map((h) => {
        const s = MS_STEP[h.kind] || MS_STEP.sent;
        return el(
          "li",
          { class: `ms-step ${s.cls}` },
          el("span", { class: "ms-dot", "aria-hidden": "true" }, icon(s.icon, "i xs")),
          el("time", { class: "ms-when", datetime: h.on || "" }, h.on ? fmtDate(h.on) : "—"),
          el(
            "div",
            { class: "ms-what" },
            el("div", { class: "ms-step-head" }, el("b", {}, s.label), h.by ? el("span", { class: "muted" }, h.by) : null, ...(h.codes || []).map((k) => el("span", { class: "token mono" }, k)), h.reference && !(h.text || "").includes(h.reference) ? el("span", { class: "faint mono ms-ref", title: msRefTitle(h) }, h.reference) : null),
            h.text && h.text !== s.label ? el("p", {}, h.text) : null,
            h.errors?.length ? el("ul", { class: "ms-step-errs" }, ...h.errors.map((e) => el("li", { class: "mono" }, e))) : null,
          ),
        );
      }),
      open
        ? el(
            "li",
            { class: "ms-step ms-step-now" },
            el("span", { class: "ms-dot", "aria-hidden": "true" }, icon(msRejected(c) ? "octagon" : "clock", "i xs")),
            el("time", { class: "ms-when", datetime: isoDay(now) }, "Now"),
            el("div", { class: "ms-what" }, el("div", { class: "ms-step-head" }, el("b", {}, msRejected(c) ? "Not on file with the payer" : c.status === "overdue" ? "Overdue" : "Waiting")), el("p", {}, msRejected(c) ? "Correct it and send it as a new claim." : c.expected_by ? `${c.status === "overdue" ? "Expected" : "Expect an answer"} by ${fmtDate(c.expected_by, "long")}.` : "No answer yet.")),
          )
        : null,
    ),
  );
}

function msUnmatchedCard(m) {
  const u = m.unmatched;
  if (!u.claims) return null;
  return el(
    "section",
    { class: "card ms-unmatched" },
    el(
      "div",
      { class: "card-head" },
      el("div", {}, el("h3", { class: "card-title" }, `${plural(u.claims, "paid claim")} with no claim sent on file`), el("p", { class: "card-sub" }, `${fmtMoney(u.paid)} paid. Sent on paper or through another clearinghouse, or the claim number changed. Add those claims to match them; nothing is wrong with the payment.`)),
    ),
    el("div", { class: "ms-chips" }, ...u.by_payer.map((p) => el("span", { class: "token" }, `${p.payer} · ${fmtInt(p.claims)}`))),
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Claim"), el("th", {}, "Payer"), el("th", {}, "Service"), el("th", {}, "Paid on"), el("th", { class: "num" }, "Billed"), el("th", { class: "num" }, "Paid"))),
        el("tbody", {}, ...u.rows.slice(0, 12).map((x) => el("tr", {}, el("td", {}, el("div", { class: "mono strong" }, x.id), el("div", { class: "sub mono" }, x.payer_claim_id)), el("td", {}, x.payer), el("td", {}, x.dos ? fmtDate(x.dos) : "—"), el("td", {}, fmtDate(x.remit)), el("td", { class: "num" }, cents(x.billed)), el("td", { class: "num" }, cents(x.paid))))),
      ),
    ),
    u.claims > 12 ? el("p", { class: "faint ms-more" }, `${plural(u.claims - 12, "more claim")} in the export.`) : null,
  );
}

function msMethodCard(m) {
  return el(
    "section",
    { class: "card ms-method" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "How claims are matched"), el("p", { class: "card-sub" }, "The same in the browser, the dashboard and the command line (payer-drift match)."))),
    el("div", { class: "ms-method-body" }, ...m.method.split(/\n\n+/).map((para) => el("p", {}, para))),
  );
}

function buildMsIntake() {
  const host = msRefs.intake;
  const r = state.report;
  const server = state.mode === "server";
  const canRead = server || state.engine !== "missing";
  const demo = r.meta.synthetic;
  const progress = el("i", {});
  const status = el("p", { class: "dz-status", "aria-live": "polite" }, !canRead ? "This copy of the dashboard can’t read files where it’s open now." : demo ? "The demo practice’s claims sent are loaded. Drop yours with your remittances." : "837 files or a claims CSV with the date each claim was sent, and the 999s and 277CAs that came back");
  const ui = { status, progress, dz: null };
  const take = (files) => addFiles(files, ui, false);
  const pick = () => {
    const input = el("input", { type: "file", multiple: true, accept: ".837,.999,.277,.ack,.edi,.x12,.txt,.dat,.clm,.csv,.tsv,.835,.era,text/csv,text/plain", style: { display: "none" }, onchange: (e) => { take([...e.target.files]); input.remove(); } });
    document.body.appendChild(input);
    input.click();
  };
  const dz = el(
    "div",
    {
      class: `dropzone${canRead ? "" : " disabled"}`,
      ondragover: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.add("over"); },
      ondragleave: () => dz.classList.remove("over"),
      ondrop: (e) => { if (!canRead) return; e.preventDefault(); dz.classList.remove("over"); dropped(e.dataTransfer).then(take); },
    },
    el("div", { class: "dz-icon" }, icon("file")),
    el("h4", {}, canRead ? "Drop the claims you sent" : "Reading files needs the live dashboard"),
    status,
    canRead
      ? el("div", { class: "btn-row" }, el("button", { class: "btn primary", type: "button", onclick: pick }, icon("file", "i sm"), "Choose files"), el("button", { class: "btn", type: "button", onclick: downloadClaimsTemplate }, icon("download", "i sm"), "Claims template"))
      : el("p", { class: "muted" }, "Open the ", el("a", { href: LIVE_DEMO_URL.replace("#/data", "#/claims"), target: "_blank", rel: "noopener" }, "live demo"), ", or run ", el("code", {}, "payer-drift serve"), " on your computer."),
    el("div", { class: "progress" }, progress),
  );
  ui.dz = dz;
  const row = (what, where) => el("tr", {}, el("td", {}, what), el("td", { class: "mono example" }, where));
  host.append(
    el("div", { class: "intake-drop" }, dz, el("div", { class: "privacy-note" }, icon("lock", "i sm"), el("span", {}, el("strong", {}, server ? "Stays on this computer. " : "Stays in your browser. "), "Claims are matched where your remittances are read. Patient names and member IDs in an 837 are never read."))),
    el(
      "div",
      { class: "up-cols" },
      el("h4", {}, "What is read"),
      el("p", { class: "muted" }, "From 837P files, the batches you sent. A claims CSV works too: the claim check’s template, with a column for the date each claim was sent (submitted, sent or bill date). Add the 999s and 277CAs your clearinghouse and payers sent back to see which claims were rejected before a payer took them, and where a missing claim stopped."),
      el(
        "div",
        { class: "table-x" },
        el(
          "table",
          { class: "data-table col-table" },
          el("thead", {}, el("tr", {}, el("th", {}, "What"), el("th", {}, "837 segment or CSV column"))),
          el(
            "tbody",
            {},
            row("Claim number (matched to the remittance’s CLP01)", "CLM01 · claim_id"),
            row("Payer", "NM1*PR · payer_name, payer_id"),
            row("Date sent", "BHT04, else GS04 · submitted"),
            row("Batch", "BHT03, else ISA13"),
            row("Corrected or voided, and the claim it replaces", "CLM05-3 (7, 8) · REF*F8"),
            row("Lines: code, modifiers, units, billed, date of service", "SV1, DTP*472 · procedure_code, …"),
            row("999: batch accepted or rejected, and each syntax error", "AK1, AK2, IK3, IK4, IK5"),
            row("277CA: claim received, accepted or rejected, by whom", "HL 20 · NM1, TRN*2, STC, REF*1K"),
          ),
        ),
      ),
    ),
  );
}

// Every line of the claims listed, or of one pattern, for a status request.
function exportClaims(patternIndex, rows) {
  const m = matching();
  const esc = (v) => {
    const s = String(v ?? "");
    return /[",\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const head = ["payer", "payer_id", "claim", "sent_on", "batch", "file", "date_of_service", "claim_billed", "status", "issues", "days", "expected_by", "filing_deadline", "answered_on", "payer_claim_id", "acknowledgment", "acknowledged_by", "acknowledged_on", "acknowledgment_codes", "procedure_code", "modifiers", "units", "billed", "line_status", "paid_as", "allowed", "paid", "expected_allowed", "detail"];
  const list = rows || msRows().filter((r) => patternIndex == null || r.c.pattern === patternIndex);
  const out = [];
  for (const r of list) {
    const c = r.c;
    for (const l of c.lines) {
      out.push([c.payer, c.payer_id, c.id, c.sent_on || "", c.batch, c.file, c.dos || "", c.billed.toFixed(2), c.status, c.issues.join(" "), c.days, c.expected_by || "", r.due != null && !msAnswered(c) ? isoDay(r.due) : "", c.answered_on || "", c.payer_claim_id || c.ack?.payer_claim_id || "", c.ack?.text || "", c.ack?.by || "", c.ack?.on || "", (c.ack?.codes || []).join(" "), l.code, (l.mods || "").replace(/:/g, " "), l.units, l.billed.toFixed(2), l.status, l.paid_as || "", l.allowed != null ? l.allowed.toFixed(2) : "", l.paid != null ? l.paid.toFixed(2) : "", l.expected != null ? l.expected.toFixed(2) : "", msLineWhy(l, c)]);
    }
  }
  const p = patternIndex != null ? m.patterns[patternIndex] : null;
  const slug = p ? `${p.payer}-${p.kind}`.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") : "follow-up";
  saveCsv([head, ...out].map((row) => row.map(esc).join(",")).join("\n"), `claims-${slug}.csv`);
  toast(`${plural(list.length, "claim")} exported`);
}

// The claims last checked, again: after the filing limits change.
async function recheckClaims() {
  const c = state.check;
  if (!c.files) return;
  try {
    checkDone(await runCheck(c.files), null, c.files, true);
  } catch {
    // The old results stay; checking again by hand shows the error.
  }
}

function openFilingSettings() {
  if (document.querySelector(".modal-backdrop")) return;
  const prevFocus = document.activeElement;
  const s = work.data.settings;
  // Every payer: those claims were sent to, and those with remittances.
  const seen = new Set();
  const payers = [...(matching()?.payers || []).map((p) => ({ id: p.payer_id, name: p.payer })), ...state.report.payers.map((p) => ({ id: p.id, name: p.name }))].filter((p) => p.id && !seen.has(p.id) && seen.add(p.id));
  const close = () => { backdrop.remove(); prevFocus?.focus?.(); };
  const base = s.filing_days || 90;
  const days = el("input", { class: "search-input num-input", type: "number", min: 1, max: 3650, value: base, "aria-label": "Default filing limit in days", required: "" });
  const per = payers.map((p) => ({ p, input: el("input", { class: "search-input num-input", type: "number", min: 1, max: 3650, placeholder: String(base), value: s.payer_filing?.[p.id] || "", "aria-label": `Filing limit for ${p.name}` }) }));
  days.addEventListener("input", () => { for (const x of per) x.input.placeholder = days.value || "90"; });
  const form = el(
    "form",
    { class: "modal", role: "dialog", "aria-modal": "true", "aria-label": "Filing limits", onsubmit: async (e) => {
      e.preventDefault();
      const d = Math.round(Number(days.value));
      if (!(d >= 1 && d <= 3650)) { days.focus(); return; }
      const payer_filing = {};
      for (const { p, input } of per) { const v = Math.round(Number(input.value)); if (input.value !== "" && v >= 1 && v <= 3650 && v !== d) payer_filing[p.id] = v; }
      if (await work.put({}, { ...work.data.settings, filing_days: d, payer_filing })) {
        toast("Filing limits saved");
        await recheckClaims();
      }
      close();
      render({ keepScroll: true });
    } },
    el("div", { class: "modal-head" }, el("h3", {}, "Filing limits"), el("button", { class: "icon-btn", type: "button", "aria-label": "Close", onclick: close }, icon("x"))),
    el("p", { class: "muted" }, "Days from the date of service to get a claim to the payer. Commercial payers often allow 90 to 180 days, Medicare a year; check each contract. A claim sent in time but never received can usually still be resent with the clearinghouse’s acceptance report as proof."),
    el("label", { class: "fld row" }, el("span", {}, "Every payer, unless set below"), days, el("span", { class: "faint" }, "days")),
    el("div", { class: "per-payer" }, ...per.map(({ p, input }) => el("label", { class: "fld row" }, el("span", {}, p.name), input, el("span", { class: "faint" }, "days")))),
    el("p", { class: "faint small" }, icon(work.backend === "server" ? "database" : "lock", "i xs"), " ", work.where(), "."),
    el("div", { class: "modal-foot" }, el("span", { style: { flex: 1 } }), el("button", { class: "btn", type: "button", onclick: close }, "Cancel"), el("button", { class: "btn primary", type: "submit" }, "Save")),
  );
  const backdrop = el("div", { class: "modal-backdrop", onclick: (e) => { if (e.target === backdrop) close(); }, onkeydown: (e) => { if (e.key === "Escape") { e.preventDefault(); close(); } } }, form);
  document.body.appendChild(backdrop);
  days.focus();
  days.select();
}

// Claims to follow up now: rejected and not sent again, or overdue.
const msToFollow = (m) => (m?.ready ? m.totals.overdue + (m.acks?.rejected || 0) : 0);

function claimsStrip() {
  const m = matching();
  if (!m?.ready) return null;
  const t = m.totals;
  const act = m.patterns.filter((p) => p.severity !== "info");
  if (!t.overdue && !act.length) return null;
  const batches = m.patterns.filter((p) => p.kind === "lost_batch").length;
  const lines = t.missing_lines + t.recoded_lines;
  const rej = m.acks?.rejected || 0;
  if (rej) {
    const lead = t.overdue ? `${plural(rej + t.overdue, "claim")} rejected or never answered · ${fmtMoney(m.acks.rejected_billed + t.overdue_billed)}` : `${plural(rej, "claim")} rejected, not sent again · ${fmtMoney(m.acks.rejected_billed)}`;
    const rb = m.patterns.filter((p) => p.kind === "batch_rejected").length;
    return el(
      "a",
      { class: "card wl-strip ms-strip", href: "#/claims" },
      el("span", { class: "ws-icon" }, icon("file")),
      el(
        "span",
        { class: "ws-text" },
        el("strong", {}, lead),
        el("span", {}, [rb ? plural(rb, "batch rejected", "batches rejected") : null, `${plural(rej, "claim")} rejected`, t.overdue ? `${plural(t.overdue, "claim")} overdue` : null, batches ? plural(batches, "batch never answered", "batches never answered") : null, lines ? `${plural(lines, "line")} not paid as sent` : null].filter(Boolean).join(" · ")),
      ),
      el("span", { class: "btn" }, "See claims sent", icon("arrowRight", "i sm")),
    );
  }
  return el(
    "a",
    { class: "card wl-strip ms-strip", href: "#/claims" },
    el("span", { class: "ws-icon" }, icon("file")),
    el(
      "span",
      { class: "ws-text" },
      el("strong", {}, t.overdue ? `${plural(t.overdue, "claim")} sent and never answered · ${fmtMoney(t.overdue_billed)}` : `${plural(lines, "line")} not paid as sent`),
      el("span", {}, [batches ? plural(batches, "batch never answered", "batches never answered") : null, lines && t.overdue ? `${plural(lines, "line")} not paid as sent` : null, `${plural(t.waiting, "claim")} waiting on time`].filter(Boolean).join(" · ")),
    ),
    el("span", { class: "btn" }, "See claims sent", icon("arrowRight", "i sm")),
  );
}

function driftClaimsLink(d) {
  const m = matching();
  const i = m?.patterns.findIndex((p) => p.drift === d.id);
  if (i == null || i < 0) return null;
  const p = m.patterns[i];
  return el(
    "a",
    { class: "dh-drift as-btn", href: msUrl(p) },
    icon("file", "i sm"),
    el("span", {}, el("strong", {}, `${p.title}. `), `${fmtMoney(p.amount)} billed. They aren’t overdue yet: the overdue line allows for the slowdown.`),
    icon("arrowRight", "i sm"),
  );
}

function payerClaimsCard(p) {
  const m = matching();
  const row = m?.payers.find((x) => x.payer_id === p.id);
  if (!row) return null;
  const pats = m.patterns.filter((x) => x.payer_id === p.id);
  return el(
    "section",
    { class: "card payer-claims", style: { marginTop: "18px" } },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Claims sent"), el("p", { class: "card-sub" }, `${fmtInt(row.sent)} sent · ${row.median_days != null ? `answers in ${plural(Math.round(row.median_days), "day")} (median), overdue after ${row.overdue_after} days` : `overdue after ${row.overdue_after} days`} · ${fmtInt(row.waiting)} waiting${row.overdue ? ` · ${fmtInt(row.overdue)} overdue (${fmtMoney(row.overdue_billed)})` : ""}${row.rejected ? ` · ${fmtInt(row.rejected)} rejected, not sent again (${fmtMoney(row.rejected_billed)})` : ""}`))),
    pats.length
      ? el("div", { class: "mini-drifts" }, ...pats.map((x) => el("a", { class: "mini-drift", href: msUrl(x) }, el("span", { class: "mr-icon" }, icon((MS_KIND[x.kind] || MS_KIND.no_response).icon, "i sm")), el("span", {}, el("div", { class: "t" }, x.title), el("div", { class: "faint", style: { fontSize: "12px", marginTop: "4px" } }, `${fmtMoney(x.amount)} · ${plural(x.claims, "claim")}`)))))
      : null,
  );
}

/* ============================================================= analytics */

let anRefs = null;

const AN_RANGES = [[3, "3 months"], [6, "6 months"], [12, "12 months"], ["all", "All"]];
const SLOTS = 8;

const analytics = () => state.report.analytics || null;
const anField = (name) => analytics().fields.indexOf(name);
const monthMs = (key) => { const [y, m] = key.split("-").map(Number); return Date.UTC(y, m - 1, 1); };
const monthName = (key, long) => { const [y, m] = key.split("-").map(Number); return long ? `${MONTHS_LONG[m - 1]} ${y}` : `${MONTHS[m - 1]} ’${String(y).slice(2)}`; };
const monthShort = (key, i) => { const [y, m] = key.split("-").map(Number); return m === 1 || i === 0 ? `${MONTHS[m - 1]} ’${String(y).slice(2)}` : MONTHS[m - 1]; };

// Payer colors follow the payer, in the fixed order of the analytics
// (most paid first). Past the palette, payers share one "Other".
function anSeriesOf(idx) {
  const a = analytics();
  const many = a.payers.length > SLOTS;
  const own = many ? SLOTS - 1 : SLOTS;
  const out = [];
  const other = [];
  for (const i of idx) {
    if (i < own) out.push({ name: a.payers[i].name, id: a.payers[i].id, color: `var(--c${i + 1})`, idx: [i] });
    else other.push(i);
  }
  if (other.length) out.push({ name: other.length === 1 ? a.payers[other[0]].name : `${other.length} other payers`, id: "other", color: "var(--neutral)", idx: other });
  return out;
}

function anPeriod() {
  const a = analytics();
  const from = toMs(a.from), through = toMs(a.through);
  const complete = a.months.map((k) => {
    const [y, m] = k.split("-").map(Number);
    return from <= Date.UTC(y, m - 1, 1) && through >= Date.UTC(y, m, 0);
  });
  let last = complete.lastIndexOf(true);
  let first = complete.indexOf(true);
  if (last < 0) { last = a.months.length - 1; first = 0; }
  const avail = last - first + 1;
  const n = state.an.range === "all" ? avail : Math.min(state.an.range, avail);
  const start = last - n + 1;
  const pn = Math.min(n, start - first);
  return { start, end: last, n, prev: pn >= Math.ceil(n / 2) && pn > 0 ? { start: start - pn, end: start - 1, n: pn } : null, partial: last < a.months.length - 1 ? a.months[a.months.length - 1] : null, partialFirst: start === first && first > 0 ? a.months[0] : null };
}

function anPayerIdx() {
  const a = analytics();
  const all = a.payers.map((_, i) => i);
  return state.an.payer === "all" ? all : all.filter((i) => a.payers[i].id === state.an.payer);
}

function anTotals(idx, m0, m1) {
  const a = analytics();
  const t = Object.fromEntries(a.fields.map((f) => [f, 0]));
  const hist = a.day_edges.map(() => 0);
  for (const p of idx) {
    for (let m = m0; m <= m1; m++) {
      const row = a.cells[p][m];
      a.fields.forEach((f, k) => { t[f] += row[k]; });
      a.days[p][m].forEach((v, k) => { hist[k] += v; });
    }
  }
  t.hist = hist;
  t.median = histMedian(hist, a.day_edges);
  t.clean_rate = t.claims ? t.clean / t.claims : null;
  t.denial_rate = t.claims ? t.denied_claims / t.claims : null;
  return t;
}

function histMedian(hist, edges) {
  const n = hist.reduce((s, v) => s + v, 0);
  if (!n) return null;
  let acc = 0;
  for (let k = 0; k < hist.length; k++) {
    if (acc + hist[k] >= n / 2) {
      const lo = edges[k], hi = edges[k + 1] ?? edges[k];
      return lo + ((n / 2 - acc) / Math.max(1, hist[k])) * (hi - lo);
    }
    acc += hist[k];
  }
  return edges[edges.length - 1];
}

// The change from the earlier period: sums per month, rates in points.
function anDelta(cur, prev, kind, upIsGood, per) {
  if (prev == null || cur == null) return null;
  let diff, text;
  if (kind === "money" || kind === "count") {
    if (!prev) return null;
    diff = cur / prev - 1;
    text = `${fmtPct(Math.abs(diff), 1)}${per ? " a month" : ""}`;
  } else if (kind === "rate") {
    diff = cur - prev;
    text = `${(Math.abs(diff) * 100).toFixed(1)} pts`;
  } else {
    diff = cur - prev;
    text = plural(Math.round(Math.abs(diff) * 10) / 10, "day");
  }
  if (Math.abs(diff) < (kind === "rate" ? 0.0005 : kind === "days" ? 0.25 : 0.0005)) return { node: el("span", { class: "an-delta" }, "No change"), better: null };
  const up = diff > 0;
  const better = up === upIsGood;
  return { node: el("span", { class: `an-delta ${better ? "better" : "worse"}`, title: better ? "Better than before" : "Worse than before" }, icon(up ? "arrowUp" : "arrowDown", "i xs"), el("b", {}, text)), better };
}

function analyticsPage() {
  const a = analytics();
  const page = el("main", { class: "page an-page", id: "main" });
  page.appendChild(
    el(
      "div",
      { class: "page-head" },
      el(
        "div",
        {},
        el("span", { class: "eyebrow" }, icon("activity", "i sm"), "Analytics"),
        el("h1", {}, "How the practice ", el("em", {}, "gets paid"), "."),
        el("p", {}, "Payments, first-pass results, denials and time to payment, month by month and payer by payer, from the remittances themselves. Months are counted by the date the remittance was paid."),
      ),
    ),
  );
  if (!a?.ready) {
    page.appendChild(el("div", { class: "card empty-state" }, el("h2", {}, "No analytics yet"), el("p", {}, a ? "Add remittances on the Data page to see them here." : "This report was made by an older version of Payer Drift.")));
    return page;
  }
  const filters = el("div", { class: "toolbar an-filters", role: "group", "aria-label": "Analytics filters" });
  const body = el("div", { class: "an-body" });
  page.append(filters, body);
  anRefs = { page, filters, body };
  buildAnFilters();
  renderAnalytics();
  return page;
}

function buildAnFilters() {
  const host = anRefs.filters;
  const a = analytics();
  host.textContent = "";
  const f = state.an;
  const redo = () => { buildAnFilters(); renderAnalytics(); };
  const seg = el(
    "div",
    { class: "seg", role: "group", "aria-label": "Period" },
    ...AN_RANGES.map(([k, label]) => el("button", { type: "button", "aria-pressed": f.range === k ? "true" : "false", onclick: () => { f.range = k; redo(); } }, label)),
  );
  const sel = el("select", { class: "select", "aria-label": "Payer", onchange: (e) => { f.payer = e.target.value; redo(); } }, el("option", { value: "all" }, "All payers"), ...a.payers.map((p) => el("option", { value: p.id }, p.name)));
  sel.value = f.payer;
  const per = anPeriod();
  host.append(
    seg,
    sel,
    el(
      "p",
      { class: "an-range faint" },
      icon("clock", "i xs"),
      `${monthName(a.months[per.start], true)} to ${monthName(a.months[per.end], true)}`,
      per.prev ? ` · compared with the ${per.prev.n === 1 ? "month" : `${per.prev.n} months`} before` : " · no earlier months to compare",
      per.partial ? ` · ${monthName(per.partial, true).split(" ")[0]} isn’t counted until it ends (data through ${fmtDate(a.through)})` : "",
      per.partialFirst ? ` · ${monthName(per.partialFirst, true)} isn’t counted: the remittances start on ${fmtDate(a.from)}` : "",
    ),
  );
}

function renderAnalytics() {
  const a = analytics();
  const host = anRefs.body;
  host.textContent = "";
  const per = anPeriod();
  const idx = anPayerIdx();
  const cur = anTotals(idx, per.start, per.end);
  const prev = per.prev ? anTotals(idx, per.prev.start, per.prev.end) : null;
  const perMonth = (t, n, f) => (t ? t[f] / n : null);
  const unequal = per.prev && per.prev.n !== per.n;
  const tile = (label, ic, value, small, sub, delta) =>
    el("div", { class: "card kpi" }, el("div", { class: "k-label" }, label, icon(ic, "i sm")), el("div", { class: "k-row" }, el("div", { class: "k-value" }, value, small ? el("small", {}, small) : null)), el("div", { class: "k-delta" }, delta ? delta.node : null, el("span", {}, sub)));
  const vs = per.prev ? "vs before" : "";
  host.appendChild(
    el(
      "section",
      { class: "kpis an-kpis", "aria-label": "Figures for the period" },
      tile("Paid", "dollar", fmtMoney(cur.paid), null, per.prev ? vs : `${fmtMoney(cur.paid / per.n)} a month`, anDelta(perMonth(cur, per.n, "paid"), perMonth(prev, per.prev?.n, "paid"), "money", true, unequal)),
      tile("Claims decided", "file", fmtInt(cur.claims), null, per.prev ? vs : "first decisions", anDelta(perMonth(cur, per.n, "claims"), perMonth(prev, per.prev?.n, "claims"), "count", true, unequal)),
      tile("Clean the first time", "checkCircle", cur.clean_rate != null ? fmtPct(cur.clean_rate, 1) : "—", null, per.prev ? vs : "no denial on any line", anDelta(cur.clean_rate, prev?.clean_rate, "rate", true)),
      tile("Denial rate", "ban", cur.denial_rate != null ? fmtPct(cur.denial_rate, 1) : "—", null, per.prev ? vs : "of claims, first decisions", anDelta(cur.denial_rate, prev?.denial_rate, "rate", false)),
      tile("Days to pay", "clock", cur.median != null ? fmtInt(Math.round(cur.median)) : "—", "median", per.prev ? vs : "from service to payment", anDelta(cur.median, prev?.median, "days", false)),
      tile("Recovered", "rotate", fmtMoney(cur.recovered), null, per.prev ? vs : `${plural(cur.recovered_claims, "claim")} paid again`, anDelta(perMonth(cur, per.n, "recovered"), perMonth(prev, per.prev?.n, "recovered"), "money", true, unequal)),
    ),
  );

  const series = anSeriesOf(idx);
  const months = a.months.slice(per.start, per.end + 1);
  const legend = series.length > 1 ? el("div", { class: "legend an-legend", "aria-label": "Payers" }, ...series.map((s) => el("span", {}, el("i", { class: "sw", style: { background: s.color } }), s.name))) : null;
  const sumOver = (s, m, f) => s.idx.reduce((acc, p) => acc + a.cells[p][m][anField(f)], 0);

  // Paid by month, stacked by payer.
  const paidHost = el("div", { class: "chart" });
  const paidSeries = series.map((s) => ({ ...s, values: months.map((_, j) => sumOver(s, per.start + j, "paid")) }));
  const paidCard = chartCard({
    title: "Paid by month",
    sub: `${fmtMoney(cur.paid)} in ${per.n === 1 ? "one month" : `${per.n} months`}${series.length > 1 ? ", by payer" : ""}`,
    legend,
    host: paidHost,
    draw: () => stackedBars(paidHost, { months, series: paidSeries, height: 260, label: "Paid by month", fmt: (v) => fmtMoney(v), axis: (v) => fmtAxis(v, "money") }),
    table: () => ({ head: ["Month", ...paidSeries.map((s) => s.name), ...(paidSeries.length > 1 ? ["Total"] : [])], rows: months.map((k, j) => [monthName(k, true), ...paidSeries.map((s) => fmtMoney(s.values[j])), ...(paidSeries.length > 1 ? [fmtMoney(sumOf(paidSeries, (s) => s.values[j]))] : [])]), num: paidSeries.map((_, i) => i + 1).concat(paidSeries.length > 1 ? [paidSeries.length + 1] : []) }),
  });

  // Days to pay, as a distribution.
  const daysHost = el("div", { class: "chart" });
  const edges = a.day_edges;
  const dayRows = cur.hist.map((v, k) => ({ label: k === edges.length - 1 ? `${edges[k]}+` : `${edges[k]}–${edges[k + 1] - 1}`, value: v, n: v, from: edges[k], to: edges[k + 1] }));
  const totalDays = sumOf(dayRows, (r) => r.value) || 1;
  const within30 = sumOf(dayRows.filter((r) => r.to != null && r.to <= 30), (r) => r.value) / totalDays;
  const daysCard = chartCard({
    title: "Days from service to payment",
    sub: cur.median != null ? `Median ${plural(Math.round(cur.median), "day")} · ${fmtPct(within30, 0)} paid within 30 days` : "No dates of service",
    host: daysHost,
    draw: () => barChart(daysHost, { rows: dayRows, dense: true, height: 260, axis: (v) => fmtInt(v), label: "Claims by days to payment", unit: "days from service", marker: cur.median != null ? { at: cur.median, edges, label: `Median ${Math.round(cur.median)} days` } : null, tip: (r) => [`${fmtInt(r.value)} claims`, `${fmtPct(r.value / totalDays, 1)} of claims`, `${r.label} days`] }),
    table: () => ({ head: ["Days", "Claims", "Share"], rows: dayRows.map((r) => [r.label, fmtInt(r.value), fmtPct(r.value / totalDays, 1)]), num: [1, 2] }),
  });

  // Denial rate by month, a line per payer.
  const rateHost = el("div", { class: "chart" });
  const rateSeries = series.map((s) => ({ ...s, values: months.map((_, j) => { const n = sumOver(s, per.start + j, "claims"); return n >= 5 ? sumOver(s, per.start + j, "denied_claims") / n : null; }) }));
  const overall = series.length > 1 ? months.map((_, j) => { const t = anTotals(idx, per.start + j, per.start + j); return t.claims ? t.denied_claims / t.claims : null; }) : null;
  const rateCard = chartCard({
    title: "Denial rate by month",
    sub: `Share of claims with a denial on any line, first decisions${overall ? " · dashed: all payers" : ""}`,
    legend: legend ? legend.cloneNode(true) : null,
    host: rateHost,
    draw: () => multiLine(rateHost, { months, series: rateSeries, overall, height: 260, label: "Denial rate by month" }),
    table: () => ({ head: ["Month", ...rateSeries.map((s) => s.name), ...(overall ? ["All payers"] : [])], rows: months.map((k, j) => [monthName(k, true), ...rateSeries.map((s) => (s.values[j] == null ? "—" : fmtPct(s.values[j], 1))), ...(overall ? [overall[j] == null ? "—" : fmtPct(overall[j], 1)] : [])]), num: rateSeries.map((_, i) => i + 1).concat(overall ? [rateSeries.length + 1] : []) }),
  });

  const sent = anSentCard(per, idx);
  host.append(el("div", { class: "an-grid" }, paidCard, rateCard));
  host.append(anCausesCard(idx, per, cur));
  host.append(el("div", { class: `an-grid${sent ? "" : " one"}` }, daysCard, sent));
  host.append(anPayersCard(per));
  host.append(anCodesCard(idx, per));
}

// A chart card with a chart or a table view of the same numbers.
function chartCard({ title, sub, legend, host, draw, table }) {
  let mode = "chart";
  const body = el("div", { class: "cc-body" });
  const tableView = () => {
    const t = table();
    return el("div", { class: "table-x cc-table" }, el("table", { class: "data-table" }, el("thead", {}, el("tr", {}, ...t.head.map((h, i) => el("th", { class: t.num.includes(i) ? "num" : null }, h)))), el("tbody", {}, ...t.rows.map((r) => el("tr", {}, ...r.map((v, i) => el("td", { class: t.num.includes(i) ? "num" : null }, v)))))));
  };
  const show = () => {
    body.textContent = "";
    if (mode === "chart") body.append(...[legend, host].filter(Boolean));
    else body.append(tableView());
    btns.forEach((b) => b.setAttribute("aria-pressed", b.dataset.mode === mode ? "true" : "false"));
  };
  const btns = ["chart", "table"].map((k) => el("button", { type: "button", "data-mode": k, "aria-pressed": k === mode ? "true" : "false", onclick: () => { mode = k; show(); } }, icon(k === "chart" ? "activity" : "table", "i xs"), k === "chart" ? "Chart" : "Table"));
  const card = el(
    "section",
    { class: "card an-chart" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, title), sub ? el("p", { class: "card-sub" }, sub) : null), el("div", { class: "seg sm", role: "group", "aria-label": `${title}: chart or table` }, ...btns)),
    body,
  );
  body.append(...[legend, host].filter(Boolean));
  // Draw once the chart has a width, and again when the width changes.
  let drawnAt = 0;
  new ResizeObserver(() => {
    const w = Math.round(host.clientWidth);
    if (mode !== "chart" || !w || w === drawnAt) return;
    drawnAt = w;
    draw();
  }).observe(host);
  return card;
}

const barPath = (x, y, w, h, r = 4) => {
  if (h <= 0 || w <= 0) return "";
  r = Math.min(r, w / 2, h);
  return `M${x},${y + h}V${y + r}Q${x},${y} ${x + r},${y}H${x + w - r}Q${x + w},${y} ${x + w},${y + r}V${y + h}Z`;
};

function chartFrame(host, height, label, lo, hi, axis, leftPad = 54, bottom = 28) {
  host.textContent = "";
  const width = Math.max(300, host.clientWidth || 600);
  const M = { t: 16, r: 12, b: bottom, l: leftPad };
  const W = width - M.l - M.r, H = height - M.t - M.b;
  const dom = niceDomain(lo, hi, 4, true);
  const Y = (v) => M.t + H - ((v - dom.lo) / (dom.hi - dom.lo || 1)) * H;
  const svg = sv("svg", { viewBox: `0 0 ${width} ${height}`, height, role: "img", "aria-label": label });
  for (let v = dom.lo; v <= dom.hi + dom.step / 2; v += dom.step) {
    svg.appendChild(sv("line", { x1: M.l, x2: M.l + W, y1: Y(v), y2: Y(v), stroke: "var(--grid)", "stroke-width": 1 }));
    svg.appendChild(sv("text", { x: M.l - 10, y: Y(v) + 4, "text-anchor": "end", class: "axis-text" }, axis(v)));
  }
  svg.appendChild(sv("line", { x1: M.l, x2: M.l + W, y1: M.t + H, y2: M.t + H, stroke: "var(--axis)", "stroke-width": 1 }));
  const tip = el("div", { class: "tooltip an-tip", role: "status", "aria-live": "polite" });
  host.append(svg, tip);
  return { svg, tip, width, M, W, H, Y, dom };
}

// Hover and arrow keys over columns: a highlight band and a tooltip.
function columnHover(host, f, n, x, band, fill) {
  const { svg, tip, width, M, H } = f;
  const hl = sv("rect", { x: 0, y: M.t, width: band, height: H, fill: "var(--line)", opacity: 0, "pointer-events": "none" });
  svg.insertBefore(hl, svg.firstChild);
  let cur = -1;
  const show = (i) => {
    if (i < 0 || i >= n) return;
    cur = i;
    hl.setAttribute("x", x(i) - band / 2);
    hl.setAttribute("opacity", 1);
    tip.textContent = "";
    fill(i, tip);
    tip.classList.add("show");
    const scale = host.clientWidth / width;
    const left = x(i) * scale;
    const tw = tip.offsetWidth || 180;
    tip.style.left = `${left + 16 + tw > host.clientWidth ? Math.max(0, left - tw - 16) : left + 16}px`;
    tip.style.top = `${M.t * scale}px`;
  };
  const hide = () => { hl.setAttribute("opacity", 0); tip.classList.remove("show"); };
  const hit = sv("rect", { x: M.l, y: M.t, width: f.W, height: H, fill: "transparent" });
  svg.appendChild(hit);
  const at = (evt) => {
    const rect = svg.getBoundingClientRect();
    const mx = ((evt.clientX - rect.left) / rect.width) * width;
    let best = 0, bd = Infinity;
    for (let i = 0; i < n; i++) { const d = Math.abs(x(i) - mx); if (d < bd) { bd = d; best = i; } }
    return best;
  };
  hit.addEventListener("pointermove", (e) => show(at(e)));
  hit.addEventListener("pointerleave", hide);
  host.tabIndex = 0;
  host.onkeydown = (e) => {
    if (e.key === "ArrowRight" || e.key === "ArrowLeft") { e.preventDefault(); show(Math.max(0, Math.min(n - 1, (cur < 0 ? n - 1 : cur) + (e.key === "ArrowRight" ? 1 : -1)))); }
    else if (e.key === "Escape") hide();
  };
  host.onblur = hide;
}

const ttRow = (color, name, value, dashed) => el("div", { class: "tt-row" }, el("span", { class: `tt-key${dashed ? " dashed" : ""}`, style: { background: dashed ? "none" : color, borderColor: color } }), el("span", { class: "tt-name" }, name), el("b", {}, value));

function monthAxis(f, months, x) {
  const every = Math.max(1, Math.ceil(months.length / Math.max(2, Math.floor(f.W / 58))));
  months.forEach((k, i) => {
    if (i % every && i !== months.length - 1) return;
    if (i === months.length - 1 && i % every && (months.length - 1) % every < every / 2) return;
    f.svg.appendChild(sv("text", { x: x(i), y: f.M.t + f.H + 18, "text-anchor": "middle", class: "axis-text" }, monthShort(k, i)));
  });
}

function stackedBars(host, { months, series, height, label, fmt, axis }) {
  const n = months.length;
  const totals = months.map((_, j) => sumOf(series, (s) => s.values[j]));
  const f = chartFrame(host, height, label, 0, Math.max(...totals, 1) * 1.08, axis);
  const band = f.W / n;
  const bw = Math.min(46, Math.max(6, band * 0.62));
  const x = (i) => f.M.l + band * (i + 0.5);
  for (let j = 0; j < n; j++) {
    let base = f.Y(0);
    const top = series.map((s, k) => s.values[j] > 0 ? k : -1).filter((k) => k >= 0).pop();
    series.forEach((s, k) => {
      const v = s.values[j];
      if (!(v > 0)) return;
      const hh = f.Y(0) - f.Y(v);
      const y = base - hh;
      const gap = k === top ? 0 : 2;
      const shown = Math.max(0, hh - gap);
      if (shown > 0) {
        if (k === top) f.svg.appendChild(sv("path", { d: barPath(x(j) - bw / 2, y, bw, hh), fill: s.color }));
        else f.svg.appendChild(sv("rect", { x: x(j) - bw / 2, y: y + gap, width: bw, height: shown, fill: s.color }));
      }
      base = y;
    });
  }
  monthAxis(f, months, x);
  columnHover(host, f, n, x, band, (i, tip) => {
    tip.append(el("div", { class: "tt-label" }, monthName(months[i], true)));
    if (series.length > 1) {
      for (const s of [...series].reverse()) tip.append(ttRow(s.color, s.name, fmt(s.values[i])));
      tip.append(el("div", { class: "tt-total" }, el("span", {}, "Total"), el("b", {}, fmt(totals[i]))));
    } else tip.append(el("div", { class: "tt-value" }, el("span", { class: "tt-key", style: { background: series[0].color } }), fmt(totals[i])));
  });
}

function barChart(host, { rows, height, axis, label, tip, marker, dense, unit, color = "var(--series)" }) {
  const n = rows.length;
  const f = chartFrame(host, height, label, 0, Math.max(...rows.map((r) => r.value), 1) * 1.1, axis, 54, unit ? 44 : 28);
  if (unit) f.svg.appendChild(sv("text", { x: f.M.l + f.W, y: height - 4, "text-anchor": "end", class: "axis-text" }, unit));
  const band = f.W / n;
  // A histogram's bins touch but for the 2px gap; other bars stand apart.
  const bw = Math.max(3, dense ? band - 2 : Math.min(40, band * 0.56));
  const x = (i) => f.M.l + band * (i + 0.5);
  rows.forEach((r, i) => {
    const hh = f.Y(0) - f.Y(r.value);
    if (hh > 0) f.svg.appendChild(sv("path", { d: barPath(x(i) - bw / 2, f.Y(r.value), bw, hh), fill: color }));
  });
  const every = Math.max(1, Math.ceil(n / Math.max(2, Math.floor(f.W / 46))));
  rows.forEach((r, i) => { if (i % every === 0) f.svg.appendChild(sv("text", { x: x(i), y: f.M.t + f.H + 18, "text-anchor": "middle", class: "axis-text" }, r.label)); });
  if (marker) {
    // Place the median inside its bucket, in proportion.
    const k = Math.max(0, marker.edges.findLastIndex((e) => marker.at >= e));
    const lo = marker.edges[k], hi = marker.edges[k + 1] ?? lo + 1;
    const mx = f.M.l + band * (k + Math.min(1, (marker.at - lo) / (hi - lo)));
    f.svg.appendChild(sv("line", { x1: mx, x2: mx, y1: f.M.t - 2, y2: f.M.t + f.H, stroke: "var(--ink)", "stroke-width": 1, "stroke-dasharray": "3 3", opacity: 0.6 }));
    const right = mx < f.M.l + f.W - 110;
    f.svg.appendChild(sv("text", { x: mx + (right ? 6 : -6), y: f.M.t + 10, "text-anchor": right ? "start" : "end", class: "onset-text" }, marker.label));
  }
  columnHover(host, f, n, x, band, (i, t) => {
    const lines = tip(rows[i]);
    t.append(el("div", { class: "tt-value" }, el("span", { class: "tt-key", style: { background: color } }), lines[0]), ...lines.slice(1).map((s) => el("div", { class: "tt-label" }, s)));
  });
}

function multiLine(host, { months, series, overall, height, label }) {
  const n = months.length;
  const vals = series.flatMap((s) => s.values).concat(overall || []).filter((v) => v != null);
  const f = chartFrame(host, height, label, 0, Math.min(1, Math.max(...vals, 0.01) * 1.15), (v) => fmtPct(v, 0), 46);
  const band = f.W / n;
  const x = (i) => f.M.l + band * (i + 0.5);
  const path = (values) => {
    let d = "", pen = false;
    values.forEach((v, i) => {
      if (v == null) { pen = false; return; }
      d += `${pen ? "L" : "M"}${x(i).toFixed(1)},${f.Y(v).toFixed(1)}`;
      pen = true;
    });
    return d;
  };
  if (overall) f.svg.appendChild(sv("path", { d: path(overall), fill: "none", stroke: "var(--ink-2)", "stroke-width": 1.5, "stroke-dasharray": "5 4", "stroke-linejoin": "round" }));
  for (const s of series) {
    f.svg.appendChild(sv("path", { d: path(s.values), fill: "none", stroke: s.color, "stroke-width": 2, "stroke-linejoin": "round", "stroke-linecap": "round" }));
    if (n <= 14) s.values.forEach((v, i) => { if (v != null) f.svg.appendChild(sv("circle", { cx: x(i), cy: f.Y(v), r: 2.5, fill: s.color })); });
  }
  monthAxis(f, months, x);
  const dots = series.map((s) => { const c = sv("circle", { r: 4.5, fill: s.color, stroke: "var(--surface)", "stroke-width": 2, opacity: 0, "pointer-events": "none" }); f.svg.appendChild(c); return c; });
  columnHover(host, f, n, x, band, (i, tip) => {
    series.forEach((s, k) => { const v = s.values[i]; dots[k].setAttribute("opacity", v == null ? 0 : 1); if (v != null) { dots[k].setAttribute("cx", x(i)); dots[k].setAttribute("cy", f.Y(v)); } });
    tip.append(el("div", { class: "tt-label" }, monthName(months[i], true)));
    const order = series.map((s, k) => ({ s, v: s.values[i], k })).sort((p, q) => (q.v ?? -1) - (p.v ?? -1));
    for (const { s, v } of order) tip.append(ttRow(s.color, s.name, v == null ? "—" : fmtPct(v, 1)));
    if (overall) tip.append(ttRow("var(--ink-2)", "All payers", overall[i] == null ? "—" : fmtPct(overall[i], 1), true));
  });
  host.addEventListener("pointerleave", () => dots.forEach((d) => d.setAttribute("opacity", 0)));
}

function anCausesCard(idx, per, cur) {
  const a = analytics();
  const set = new Set(idx);
  const by = a.categories.map((c) => ({ ...c, lines: 0, amount: 0 }));
  for (const [p, m, k, n, amt] of a.causes) if (set.has(p) && m >= per.start && m <= per.end) { by[k].lines += n; by[k].amount += amt; }
  const rows = by.filter((c) => c.lines).sort((x, y) => y.amount - x.amount);
  const reasons = a.reasons.map((r) => ({ ...r, lines: 0, amount: 0 }));
  for (const [p, m, k, n, amt] of a.reason_cells) if (set.has(p) && m >= per.start && m <= per.end) { reasons[k].lines += n; reasons[k].amount += amt; }
  const top = reasons.filter((r) => r.lines).sort((x, y) => y.amount - x.amount).slice(0, 8);
  const total = sumOf(rows, (r) => r.amount) || 1;
  const max = Math.max(...rows.map((r) => r.amount), 1);
  return el(
    "section",
    { class: "card an-causes" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Why claims are denied"), el("p", { class: "card-sub" }, rows.length ? `${fmtMoney(cur.denied)} denied on ${plural(cur.denied_lines, "line")}, grouped by the cause of the largest denial on each line` : "No denials in this period")), rows.length ? el("a", { class: "btn ghost sm", href: "#/worklist" }, "Worklist", icon("arrowRight", "i sm")) : null),
    el("div", { class: "an-causes-body" }, rows.length
      ? el(
          "div",
          { class: "an-bars", role: "table", "aria-label": "Denied amount by cause" },
          ...rows.map((r) =>
            el(
              "div",
              { class: "an-bar-row", role: "row" },
              el("span", { class: "an-bar-name", role: "cell" }, el("b", {}, r.label), el("span", { class: "faint" }, r.team)),
              el("span", { class: "an-bar-cell", role: "cell" }, el("span", { class: "an-bar", "aria-hidden": "true" }, el("i", { style: { width: `${Math.max(1.5, (r.amount / max) * 100)}%` } }))),
              el("span", { class: "num", role: "cell" }, el("b", {}, fmtMoney(r.amount)), el("span", { class: "faint an-share-n" }, fmtPct(r.amount / total, 0))),
            ),
          ),
        )
      : el("div", { class: "wl-empty" }, icon("checkCircle"), el("p", {}, "Nothing denied in this period.")),
    top.length
      ? el(
          "div",
          { class: "an-reasons" },
          el("h4", {}, "Top reason codes"),
          ...top.map((r) => el("div", { class: "an-reason" }, el("span", { class: "token" }, r.key), el("span", { class: "an-reason-label", title: r.label }, r.label), el("span", { class: "num" }, plural(r.lines, "line")), el("span", { class: "num strong" }, fmtMoney(r.amount)))),
        )
      : null),
  );
}

function anPayersCard(per) {
  const a = analytics();
  const all = a.payers.map((_, i) => i);
  const series = anSeriesOf(all);
  const colorOf = (i) => series.find((s) => s.idx.includes(i))?.color || "var(--neutral)";
  const totalPaid = anTotals(all, per.start, per.end).paid || 1;
  const rows = all.map((i) => ({ i, p: a.payers[i], t: anTotals([i], per.start, per.end), b: per.prev ? anTotals([i], per.prev.start, per.prev.end) : null })).filter((r) => r.t.claims || r.t.paid);
  const pts = (cur, prev, upIsGood) => {
    if (cur == null || prev == null) return null;
    const d = cur - prev;
    if (Math.abs(d) < 0.0005) return null;
    const better = d > 0 === upIsGood;
    return el("span", { class: `an-chg ${better ? "better" : "worse"}` }, icon(d > 0 ? "arrowUp" : "arrowDown", "i xs"), `${(Math.abs(d) * 100).toFixed(1)}`);
  };
  return el(
    "section",
    { class: "card an-payers" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Payers compared"), el("p", { class: "card-sub" }, `The same period for every payer${per.prev ? ", with the change in points from the months before" : ""}. Open a payer for its codes and reasons.`))),
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table an-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Payer"), el("th", { class: "num" }, "Claims"), el("th", { class: "num" }, "Paid"), el("th", {}, "Share of paid"), el("th", { class: "num" }, "Clean"), el("th", { class: "num" }, "Denial rate"), el("th", { class: "num" }, "Days to pay"), el("th", { class: "num" }, "Recovered"))),
        el(
          "tbody",
          {},
          ...rows.map(({ i, p, t, b }) =>
            el(
              "tr",
              { class: state.an.payer === p.id ? "is-sel" : null },
              el("td", {}, el("span", { class: "an-payer" }, el("i", { class: "sw", style: { background: colorOf(i) } }), payerById(p.id) ? el("a", { href: `#/payer/${encodeURIComponent(p.id)}` }, p.name) : p.name)),
              el("td", { class: "num" }, fmtInt(t.claims)),
              el("td", { class: "num strong" }, fmtMoney(t.paid)),
              el("td", {}, el("span", { class: "an-share" }, el("span", { class: "up-bar", "aria-hidden": "true" }, el("i", { style: { width: `${Math.max(1, (t.paid / totalPaid) * 100)}%`, background: colorOf(i) } })), el("span", { class: "tnum" }, fmtPct(t.paid / totalPaid, 0)))),
              el("td", { class: "num" }, t.clean_rate != null ? fmtPct(t.clean_rate, 1) : "—", pts(t.clean_rate, b?.clean_rate, true)),
              el("td", { class: "num" }, t.denial_rate != null ? fmtPct(t.denial_rate, 1) : "—", pts(t.denial_rate, b?.denial_rate, false)),
              el("td", { class: "num" }, t.median != null ? fmtInt(Math.round(t.median)) : "—"),
              el("td", { class: "num" }, t.recovered >= 1 ? fmtMoney(t.recovered) : el("span", { class: "faint" }, "—")),
            ),
          ),
        ),
      ),
    ),
  );
}

function anCodesCard(idx, per) {
  const a = analytics();
  const set = new Set(idx);
  const by = a.codes.map((code) => ({ code, lines: 0, units: 0, billed: 0, paid: 0, dl: 0, da: 0 }));
  const prev = a.codes.map(() => ({ lines: 0, dl: 0 }));
  for (const [p, m, k, n, u, b, pd, dl, da] of a.code_cells) {
    if (!set.has(p)) continue;
    if (m >= per.start && m <= per.end) Object.assign(by[k], { lines: by[k].lines + n, units: by[k].units + u, billed: by[k].billed + b, paid: by[k].paid + pd, dl: by[k].dl + dl, da: by[k].da + da });
    else if (per.prev && m >= per.prev.start && m <= per.prev.end) { prev[k].lines += n; prev[k].dl += dl; }
  }
  const rows = by.map((r, k) => ({ ...r, rate: r.lines ? r.dl / r.lines : null, prevRate: prev[k].lines >= 10 ? prev[k].dl / prev[k].lines : null })).filter((r) => r.lines).sort((x, y) => y.paid - x.paid);
  const shown = rows.length <= state.an.codesShown + 3 ? rows : rows.slice(0, state.an.codesShown);
  const chg = (r) => {
    if (r.rate == null || r.prevRate == null) return null;
    const d = r.rate - r.prevRate;
    if (Math.abs(d) < 0.005) return null;
    return el("span", { class: `an-chg ${d > 0 ? "worse" : "better"}` }, icon(d > 0 ? "arrowUp" : "arrowDown", "i xs"), `${(Math.abs(d) * 100).toFixed(1)}`);
  };
  return el(
    "section",
    { class: "card an-codes" },
    el("div", { class: "card-head" }, el("div", {}, el("h3", { class: "card-title" }, "Procedure codes"), el("p", { class: "card-sub" }, `What each code billed and earned${state.an.payer === "all" ? " across payers" : ` with ${a.payers[idx[0]]?.name}`}, most paid first. Denial rate is by line${per.prev ? ", with the change in points" : ""}.`))),
    el(
      "div",
      { class: "table-x" },
      el(
        "table",
        { class: "data-table an-table" },
        el("thead", {}, el("tr", {}, el("th", {}, "Code"), el("th", { class: "num" }, "Lines"), el("th", { class: "num" }, "Billed"), el("th", { class: "num" }, "Paid"), el("th", { class: "num" }, "Paid per unit"), el("th", { class: "num" }, "Denial rate"), el("th", { class: "num" }, "Denied"))),
        el(
          "tbody",
          {},
          ...shown.map((r) =>
            el(
              "tr",
              {},
              el("td", {}, el("span", { class: "an-code" }, el("b", { class: "mono" }, r.code), r.code === "Other" ? null : el("span", { class: "faint" }, procedureLabel(r.code)))),
              el("td", { class: "num" }, fmtInt(r.lines)),
              el("td", { class: "num" }, fmtMoney(r.billed)),
              el("td", { class: "num strong" }, fmtMoney(r.paid)),
              el("td", { class: "num" }, r.units ? cents(r.paid / r.units) : "—"),
              el("td", { class: "num" }, r.rate != null ? fmtPct(r.rate, 1) : "—", chg(r)),
              el("td", { class: "num" }, r.da >= 1 ? fmtMoney(r.da) : el("span", { class: "faint" }, "—")),
            ),
          ),
        ),
      ),
    ),
    rows.length > shown.length ? el("div", { class: "more-row" }, el("button", { class: "btn", type: "button", onclick: () => { state.an.codesShown = 999; renderAnalytics(); } }, `Show all ${fmtInt(rows.length)} codes`)) : null,
  );
}

function anSentCard(per, idx) {
  const a = analytics();
  const s = a.sent;
  if (!s) return null;
  const months = a.months.slice(per.start, per.end + 1);
  const at = new Map(s.months.map((k, j) => [k, j]));
  const ids = new Set(idx.map((i) => a.payers[i].id));
  const slots = a.payers.map((p, i) => i).filter((i) => state.an.payer === "all" || ids.has(a.payers[i].id));
  if (state.an.payer === "all") s.extra_payers.forEach((_, j) => slots.push(a.payers.length + j));
  const rows = months.map((k) => {
    const j = at.get(k);
    let n = 0, billed = 0, dn = 0, ds = 0;
    if (j != null) for (const p of slots) { const c = s.cells[p]?.[j]; if (c) { n += c[0]; billed += c[1]; dn += c[2]; ds += c[3]; } }
    return { label: monthShort(k, months.indexOf(k)), month: k, value: n, billed, lag: dn ? ds / dn : null };
  });
  const n = sumOf(rows, (r) => r.value);
  if (!n) return null;
  const dn = sumOf(rows, (r) => (r.lag != null ? r.value : 0));
  const avgLag = dn ? sumOf(rows, (r) => (r.lag != null ? r.lag * r.value : 0)) / dn : null;
  const host = el("div", { class: "chart" });
  return chartCard({
      title: "Claims sent by month",
      sub: `${plural(n, "claim")} · ${fmtMoney(sumOf(rows, (r) => r.billed))} billed${avgLag != null ? ` · sent ${plural(Math.round(avgLag * 10) / 10, "day")} after service, on average` : ""}`,
      host,
      draw: () => barChart(host, { rows, height: 260, axis: (v) => fmtInt(v), label: "Claims sent by month", tip: (r) => [plural(r.value, "claim"), monthName(r.month, true), `${fmtMoney(r.billed)} billed`, ...(r.lag != null ? [`${plural(Math.round(r.lag * 10) / 10, "day")} from service, on average`] : [])] }),
      table: () => ({ head: ["Month", "Claims", "Billed", "Days from service"], rows: rows.map((r) => [monthName(r.month, true), fmtInt(r.value), fmtMoney(r.billed), r.lag != null ? (Math.round(r.lag * 10) / 10).toFixed(1) : "—"]), num: [1, 2, 3] }),
  });
}

/* =============================================================== palette */

function openPalette() {
  if (document.querySelector(".palette-backdrop")) return;
  const prevFocus = document.activeElement;
  const input = el("input", { type: "text", placeholder: "Search drifts, payers, codes, claim numbers…", "aria-label": "Search", autocomplete: "off", spellcheck: "false" });
  const list = el("div", { class: "palette-list", role: "listbox" });
  let items = [], sel = 0;
  const close = () => { backdrop.remove(); prevFocus?.focus?.(); };
  const pages = [
    { group: "Go to", icon: "activity", title: "Overview", sub: "Drifts, timeline and impact", run: () => go("#/") },
    { group: "Go to", icon: "table", title: "Worklist", sub: "Denied claims to work", run: () => go("#/worklist") },
    { group: "Go to", icon: "dollar", title: "Underpayments", sub: "Paid less than the contract or the payer’s usual rate", run: () => go("#/underpaid") },
    { group: "Go to", icon: "file", title: "Claims sent", sub: "Claims never answered, lost batches, lines left off", run: () => go("#/claims") },
    { group: "Go to", icon: "flask", title: "Rules", sub: "Why each payer denies, and the fix", run: () => go("#/rules") },
    { group: "Go to", icon: "shield", title: "Check claims", sub: "Catch denials before you send", run: () => go("#/check") },
    { group: "Go to", icon: "activity", title: "Analytics", sub: "Payments, denial rates and days to pay by month", run: () => go("#/analytics") },
    { group: "Go to", icon: "grid", title: "Payers", sub: "Learned fingerprints", run: () => go("#/payers") },
    { group: "Go to", icon: "database", title: "Data & method", sub: "Files and how detection works", run: () => go("#/data") },
    { group: "Actions", icon: document.documentElement.dataset.theme === "light" ? "moon" : "sun", title: "Toggle theme", sub: "Switch between light and dark", run: toggleTheme },
  ];
  const all = [
    ...drifts().map((d) => ({ group: "Drifts", icon: (SEV[d.severity] || SEV.low).icon, title: d.headline, sub: `${d.kind_label} · ${impactText(d)}`, run: () => go(`#/drift/${encodeURIComponent(d.id)}`), hay: `${d.headline} ${d.code} ${d.carc} ${d.kind_label} ${d.code_label}` })),
    ...state.report.payers.map((p) => ({ group: "Payers", icon: "building", title: p.name, sub: `${p.state} · ${fmtInt(p.lines)} lines · ${p.cadence}`, run: () => go(`#/payer/${encodeURIComponent(p.id)}`), hay: `${p.name} ${p.id}` })),
    ...pages.map((x) => ({ ...x, hay: `${x.title} ${x.sub}` })),
    ...(matching()?.patterns || []).map((x) => ({ group: "Claims sent", icon: (MS_KIND[x.kind] || MS_KIND.no_response).icon, title: x.title, sub: `${fmtMoney(x.amount)} · ${plural(x.claims, "claim")}`, run: () => go(msUrl(x)), hay: `${x.title} ${x.payer} claims sent unanswered ${x.kind}` })),
    ...upPatterns().map((x) => ({ group: "Underpayments", icon: "dollar", title: x.title, sub: `${fmtMoney(x.owed)} on ${plural(x.claims, "claim")}${x.active ? " · still happening" : ""}`, run: () => go(upUrl(x)), hay: `${x.title} ${x.payer} ${x.codes.join(" ")} underpaid underpayment` })),
    ...ruleList().map((x) => ({ group: "Rules", claim: true, icon: "flask", title: x.headline, sub: `${fmtPct(x.rate, 0)} denied · ${fmtMoney(x.monthly)}/mo · ${x.action}`, run: () => go(ruleUrl(x)), hay: `${x.headline} ${x.carc} ${x.conditions.map((c) => c.label).join(" ")} rule` })),
    ...(state.report.worklist ? worklistRows() : []).map((w) => ({ group: "Denied claims", claim: true, icon: "file", title: `${w.it.claim} · ${w.payer}`, sub: `${w.it.reason} ${codesText(w.it)} · ${fmtMoney(w.it.denied, { cents: true })} · ${w.outcome ? WL_OUTCOME[w.outcome.kind].label : (WL_STATUS[w.status] || WL_STATUS.open).label}`, run: () => go(`#/worklist/${encodeURIComponent(w.it.key)}`), hay: `${w.it.claim} ${w.it.icn || ""}` })),
  ];
  const draw = () => {
    const q = input.value.trim().toLowerCase();
    items = q ? all.filter((x) => q.split(/\s+/).every((t) => x.hay.toLowerCase().includes(t))) : all.filter((x) => !x.claim);
    sel = Math.min(sel, Math.max(0, items.length - 1));
    list.textContent = "";
    if (!items.length) { list.appendChild(el("div", { class: "palette-group" }, "No matches")); return; }
    let group = null;
    items.slice(0, 40).forEach((x, i) => {
      if (x.group !== group) { group = x.group; list.appendChild(el("div", { class: "palette-group" }, group)); }
      list.appendChild(el("div", { class: "palette-item", role: "option", "aria-selected": i === sel ? "true" : "false", onclick: () => { close(); x.run(); }, onmousemove: () => { if (sel !== i) { sel = i; draw(); } } }, el("span", { class: "pi-icon" }, icon(x.icon, "i sm")), el("div", {}, el("div", { class: "pi-title" }, x.title), el("div", { class: "pi-sub" }, x.sub)), i === sel ? icon("arrowRight", "i sm") : el("span", {})));
    });
    list.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  };
  input.addEventListener("input", () => { sel = 0; draw(); });
  input.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown") { e.preventDefault(); sel = Math.min(items.length - 1, sel + 1); draw(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); sel = Math.max(0, sel - 1); draw(); }
    else if (e.key === "Enter") { e.preventDefault(); const x = items[sel]; if (x) { close(); x.run(); } }
    else if (e.key === "Escape") { e.preventDefault(); close(); }
  });
  const backdrop = el(
    "div",
    { class: "palette-backdrop", onclick: (e) => { if (e.target === backdrop) close(); } },
    el("div", { class: "palette", role: "dialog", "aria-modal": "true", "aria-label": "Search" }, el("div", { class: "palette-input" }, icon("search"), input, el("kbd", {}, "Esc")), list, el("div", { class: "palette-foot" }, el("span", {}, el("kbd", {}, "↑"), el("kbd", {}, "↓"), "navigate"), el("span", {}, el("kbd", {}, "↵"), "open"), el("span", {}, el("kbd", {}, "Esc"), "close"))),
  );
  document.body.appendChild(backdrop);
  draw();
  input.focus();
}

/* ================================================================ toasts */

function toast(text) {
  let host = document.querySelector(".toasts");
  if (!host) { host = el("div", { class: "toasts", role: "status", "aria-live": "polite" }); document.body.appendChild(host); }
  const t = el("div", { class: "toast" }, icon("check", "i sm"), text);
  host.appendChild(t);
  setTimeout(() => { t.classList.add("out"); setTimeout(() => t.remove(), 320); }, 2400);
}

/* ================================================================ render */

// On narrow screens the tabs scroll sideways, with the current one in view
// and the clipped edges faded.
function fitNav() {
  const nav = document.querySelector(".nav");
  if (!nav) return;
  nav.classList.remove("scrolls");
  const over = nav.scrollWidth > nav.clientWidth + 1;
  nav.classList.toggle("scrolls", over);
  if (!over) return;
  const cur = nav.querySelector('[aria-current="page"]');
  if (cur) nav.scrollLeft = Math.max(0, cur.offsetLeft - (nav.clientWidth - cur.offsetWidth) / 2);
  const edges = () => {
    nav.classList.toggle("at-start", nav.scrollLeft < 4);
    nav.classList.toggle("at-end", nav.scrollLeft + nav.clientWidth > nav.scrollWidth - 4);
  };
  edges();
  nav.onscroll = edges;
}

function render(opts = {}) {
  const y = window.scrollY;
  const route = parseRoute();
  overviewRefs = null;
  wlRefs = null;
  rulesRefs = null;
  checkRefs = null;
  upRefs = null;
  msRefs = null;
  anRefs = null;
  if (route.name !== "worklist" || !route.key) closeDrawer();
  app.textContent = "";
  app.appendChild(topbar(route));
  let page;
  if (route.name === "worklist") page = worklistPage(route);
  else if (route.name === "rules") page = rulesPage(route);
  else if (route.name === "check") page = checkPage();
  else if (route.name === "underpaid") page = underpaidPage(route);
  else if (route.name === "claims") page = claimsPage(route);
  else if (route.name === "analytics") page = analyticsPage();
  else if (route.name === "payers") page = payersPage();
  else if (route.name === "payer") page = payerPage(route.id);
  else if (route.name === "data") page = dataPage();
  else page = overview(route);
  app.appendChild(page);
  app.appendChild(footer());
  const titles = { overview: "Overview", worklist: "Worklist", rules: "Rules", check: "Check claims", underpaid: "Underpayments", claims: "Claims sent", analytics: "Analytics", payers: "Payers", payer: payerById(route.id)?.name || "Payer", data: "Data & method" };
  document.title = `${titles[route.name] || "Overview"} · Payer Drift`;
  requestAnimationFrame(fitNav);
  if (opts.keepScroll) window.scrollTo(0, y);
  else if (!route.drift) window.scrollTo(0, 0);
  setTimeout(() => { state.animated = true; }, 1300);
}

window.addEventListener("hashchange", () => {
  const route = parseRoute();
  if (route.name === "worklist" && wlRefs && document.body.contains(wlRefs.page)) {
    if (route.key) openDenial(route.key);
    else closeDrawer();
    return;
  }
  if (route.name === "rules" && route.id && rulesRefs && document.body.contains(rulesRefs.page)) {
    focusRule(route.id);
    return;
  }
  if (route.name === "underpaid" && route.id && upRefs && document.body.contains(upRefs.page)) {
    focusPattern(route.id);
    return;
  }
  if (route.name === "claims" && route.id && !msClaim(route.id) && msRefs?.listHost && document.body.contains(msRefs.page)) {
    focusMsPattern(route.id);
    return;
  }
  if (route.name === "overview" && route.drift && overviewRefs && document.body.contains(overviewRefs.feed)) {
    selectDrift(route.drift, true);
    return;
  }
  render();
});

let resizeTimer;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(() => {
    if (overviewRefs && document.body.contains(overviewRefs.feed)) { timeline(overviewRefs.tlHost, filtered()); if (state.chartMode === "chart") renderDetail(true); }
    else if (parseRoute().name === "payer") render({ keepScroll: true });
    fitNav();
  }, 160);
});

window.addEventListener("keydown", (e) => {
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName || "");
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openPalette(); return; }
  const drawer = document.querySelector(".drawer");
  if (drawer && !document.querySelector(".palette-backdrop, .modal-backdrop")) {
    if (e.key === "Tab") {
      // Keep focus inside the open drawer.
      const f = [...drawer.querySelectorAll("button:not([disabled]), a[href], input, textarea, select")].filter((x) => x.offsetParent !== null);
      if (f.length && (e.shiftKey ? document.activeElement === f[0] : document.activeElement === f[f.length - 1])) { e.preventDefault(); (e.shiftKey ? f[f.length - 1] : f[0]).focus(); }
      else if (f.length && !drawer.contains(document.activeElement)) { e.preventDefault(); f[0].focus(); }
      return;
    }
    if (e.key === "Escape") { e.preventDefault(); if (typing) document.activeElement.blur(); else closeDenial(); return; }
    if (!typing && !e.metaKey && !e.ctrlKey && !e.altKey && (e.key === "j" || e.key === "k")) { e.preventDefault(); stepDenial(e.key === "j" ? 1 : -1); return; }
  }
  if (typing || e.metaKey || e.ctrlKey || e.altKey || document.querySelector(".palette-backdrop, .modal-backdrop")) return;
  if (e.key === "/") { const s = overviewRefs?.search || wlRefs?.search || rulesRefs?.search || checkRefs?.search || upRefs?.search || msRefs?.search; if (s) { e.preventDefault(); s.focus(); } }
  else if ((e.key === "j" || e.key === "k") && wlRefs && document.body.contains(wlRefs.page)) {
    const rows = [...wlRefs.tableHost.querySelectorAll("tbody tr")];
    const i = rows.indexOf(document.activeElement);
    const next = rows[Math.max(0, Math.min(rows.length - 1, i < 0 ? 0 : i + (e.key === "j" ? 1 : -1)))];
    if (next) { e.preventDefault(); next.focus(); next.scrollIntoView({ block: "nearest" }); }
  }
  else if (e.key.toLowerCase() === "t") toggleTheme();
  else if ((e.key === "j" || e.key === "k") && overviewRefs) {
    const list = filtered();
    const i = list.findIndex((d) => d.id === state.selected);
    const next = list[Math.max(0, Math.min(list.length - 1, i + (e.key === "j" ? 1 : -1)))];
    if (next) { selectDrift(next.id); overviewRefs.feed.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest", behavior: "smooth" }); }
  }
});

state.reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

(async () => {
  try {
    state.report = await loadReport();
    await work.load();
    render();
    probeEngine();
  } catch (err) {
    console.error(err);
    app.textContent = "";
    app.appendChild(el("main", { class: "page" }, el("div", { class: "card empty-state" }, el("h2", {}, "Could not load the report"), el("p", {}, String(err.message || err)))));
  }
})();
