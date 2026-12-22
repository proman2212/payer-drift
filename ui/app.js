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
};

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
          r.meta.synthetic ? "Synthetic demo" : "Your data",
          el("span", { class: "faint" }, "·"),
          range,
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
  page.appendChild(el("div", { class: "profile-grid" }, el("div", {}, codeCard, paidCard), el("div", {}, reasons, driftCard)));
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
  const status = el("p", { class: "dz-status", "aria-live": "polite" }, canRead ? "835, ERA, EDI, TXT or CSV · as many files as you like" : "This copy of the dashboard can’t read files where it’s open now.");
  const ui = { status, progress, dz: null };
  const pick = (folder) => {
    const input = el("input", { type: "file", multiple: true, style: { display: "none" }, onchange: (e) => { addFiles([...e.target.files], ui, folder); input.remove(); } });
    if (folder) input.setAttribute("webkitdirectory", "");
    else input.setAttribute("accept", ".835,.edi,.era,.txt,.x12,.dat,.csv,.tsv,text/csv,text/plain");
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
    el("tr", {}, el("td", {}, el("span", { class: "mono file-name", title: f.name }, f.name)), el("td", {}, f.payer || "—"), el("td", {}, fmtDate(f.payment_date)), el("td", { class: "num" }, fmtInt(f.claims)), el("td", { class: "num" }, fmtInt(f.lines)), el("td", { class: "num" }, fmtMoney(f.paid, { cents: true })), el("td", {}, f.warnings ? el("span", { class: "badge medium" }, icon("alert"), String(f.warnings)) : el("span", { class: "faint" }, "OK"))),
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

const READABLE = /\.(835|edi|era|txt|x12|dat|csv|tsv)$/i;

// Files from a drop, including the contents of dropped folders.
async function dropped(dt) {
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
  return out.filter((f) => READABLE.test(f.name) || !f.name.includes("."));
}

async function addFiles(files, ui, fromFolder) {
  files = files.filter((f) => !f.name.startsWith("."));
  if (fromFolder) files = files.filter((f) => READABLE.test(f.name) || !f.name.includes("."));
  if (!files.length) {
    ui.status.textContent = fromFolder ? "No 835 or CSV files in that folder." : "No files to read.";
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

function showLearned(report, read, failed) {
  state.report = report;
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
  let ok = 0, failed = 0, lastWarning = "";
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    ui.status.textContent = `Reading ${f.name} (${i + 1} of ${files.length})…`;
    try {
      const res = await fetch(`api/ingest?name=${encodeURIComponent(f.name)}&rebuild=${i === files.length - 1 ? 1 : 0}`, { method: "POST", headers: { "content-type": "text/plain" }, body: await f.text() });
      const body = await res.json();
      if (res.ok && body.ok) ok++;
      else { failed++; lastWarning = body.warnings?.[0] || ""; }
    } catch {
      failed++;
    }
    ui.progress.style.width = `${((i + 1) / files.length) * 100}%`;
  }
  const report = await loadReport();
  if (!ok) {
    const w = report.warnings[report.warnings.length - 1] || lastWarning;
    ui.status.textContent = `Couldn’t read ${failed === 1 ? files[0].name : `these ${failed} files`} as 835s or a template CSV${w ? `: ${w}` : "."}`;
    return;
  }
  showLearned(report, ok, failed);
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
  if (!state.local) eng.reset();
  const total = files.reduce((a, f) => a + f.size, 0) || 1;
  let ok = 0, failed = 0, done = 0;
  for (let i = 0; i < files.length; i++) {
    const f = files[i];
    ui.status.textContent = `Reading ${f.name} (${i + 1} of ${files.length})…`;
    try {
      if (eng.add(f.name, new Uint8Array(await f.arrayBuffer()))) ok++;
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
  if (!ok) {
    const w = report.warnings[report.warnings.length - 1];
    ui.status.textContent = `Couldn’t read ${failed === 1 ? files[0].name : `these ${failed} files`} as 835s or a template CSV${w ? `: ${w.replace(/^[^:]+:\s*/, "")}` : "."}`;
    if (!state.local) eng.reset();
    return;
  }
  state.local = true;
  showLearned(report, ok, failed);
}

async function restoreDemo() {
  if (state.mode === "server") {
    const res = await fetch("api/demo", { method: "POST" });
    if (!res.ok) return;
    state.report = await loadReport();
  } else {
    state.report = JSON.parse(document.getElementById("pd-data").textContent);
    state.local = false;
    enginePromise?.then((e) => e.reset()).catch(() => {});
  }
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

/* =============================================================== palette */

function openPalette() {
  if (document.querySelector(".palette-backdrop")) return;
  const prevFocus = document.activeElement;
  const input = el("input", { type: "text", placeholder: "Search drifts, payers, codes, reasons…", "aria-label": "Search", autocomplete: "off", spellcheck: "false" });
  const list = el("div", { class: "palette-list", role: "listbox" });
  let items = [], sel = 0;
  const close = () => { backdrop.remove(); prevFocus?.focus?.(); };
  const pages = [
    { group: "Go to", icon: "activity", title: "Overview", sub: "Drifts, timeline and impact", run: () => go("#/") },
    { group: "Go to", icon: "grid", title: "Payers", sub: "Learned fingerprints", run: () => go("#/payers") },
    { group: "Go to", icon: "database", title: "Data & method", sub: "Files and how detection works", run: () => go("#/data") },
    { group: "Actions", icon: document.documentElement.dataset.theme === "light" ? "moon" : "sun", title: "Toggle theme", sub: "Switch between light and dark", run: toggleTheme },
  ];
  const all = [
    ...drifts().map((d) => ({ group: "Drifts", icon: (SEV[d.severity] || SEV.low).icon, title: d.headline, sub: `${d.kind_label} · ${impactText(d)}`, run: () => go(`#/drift/${encodeURIComponent(d.id)}`), hay: `${d.headline} ${d.code} ${d.carc} ${d.kind_label} ${d.code_label}` })),
    ...state.report.payers.map((p) => ({ group: "Payers", icon: "building", title: p.name, sub: `${p.state} · ${fmtInt(p.lines)} lines · ${p.cadence}`, run: () => go(`#/payer/${encodeURIComponent(p.id)}`), hay: `${p.name} ${p.id}` })),
    ...pages.map((x) => ({ ...x, hay: `${x.title} ${x.sub}` })),
  ];
  const draw = () => {
    const q = input.value.trim().toLowerCase();
    items = q ? all.filter((x) => q.split(/\s+/).every((t) => x.hay.toLowerCase().includes(t))) : all;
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

function render(opts = {}) {
  const y = window.scrollY;
  const route = parseRoute();
  overviewRefs = null;
  app.textContent = "";
  app.appendChild(topbar(route));
  let page;
  if (route.name === "payers") page = payersPage();
  else if (route.name === "payer") page = payerPage(route.id);
  else if (route.name === "data") page = dataPage();
  else page = overview(route);
  app.appendChild(page);
  app.appendChild(footer());
  const titles = { overview: "Overview", payers: "Payers", payer: payerById(route.id)?.name || "Payer", data: "Data & method" };
  document.title = `${titles[route.name] || "Overview"} · Payer Drift`;
  if (opts.keepScroll) window.scrollTo(0, y);
  else if (!route.drift) window.scrollTo(0, 0);
  setTimeout(() => { state.animated = true; }, 1300);
}

window.addEventListener("hashchange", () => {
  const route = parseRoute();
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
  }, 160);
});

window.addEventListener("keydown", (e) => {
  const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName || "");
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); openPalette(); return; }
  if (typing || e.metaKey || e.ctrlKey || e.altKey || document.querySelector(".palette-backdrop")) return;
  if (e.key === "/") { const s = overviewRefs?.search; if (s) { e.preventDefault(); s.focus(); } }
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
    render();
    probeEngine();
  } catch (err) {
    app.textContent = "";
    app.appendChild(el("main", { class: "page" }, el("div", { class: "card empty-state" }, el("h2", {}, "Could not load the report"), el("p", {}, String(err.message || err)))));
  }
})();
