//! Month-by-month figures for the analytics page: what each payer decided,
//! paid and denied, how long it took, and why it denied, by the month of
//! the remittance. Kept as compact arrays per payer and month, so the page
//! can add up any range of months and any set of payers itself.

use crate::codes;
use crate::model::Dataset;
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// The figures in each payer's month, in this order.
pub const FIELDS: &[&str] = &[
    // First decisions on claims (not re-decisions after an appeal or a
    // corrected claim).
    "claims",
    // Decided the first time with no denial on any line (paid, or applied
    // to the patient's deductible).
    "clean",
    // With a denial on at least one line.
    "denied_claims",
    "lines",
    "denied_lines",
    "billed",
    "allowed",
    // Everything paid in the month, re-decisions included.
    "paid",
    "denied",
    // Re-decisions that paid something, and what they paid.
    "recovered_claims",
    "recovered",
    // First decisions with a date of service, and their days to payment.
    "days_n",
    "days_sum",
];

/// Days to payment, in buckets that start at these days (the last is open).
pub const DAY_EDGES: &[i64] = &[
    0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60, 70, 80, 90, 120,
];

/// Codes listed by name; the rest are added up as "Other".
const TOP_CODES: usize = 30;

#[derive(Serialize, Default)]
pub struct Analytics {
    pub ready: bool,
    /// `YYYY-MM`, oldest first.
    pub months: Vec<String>,
    /// The first and last remittance dates: the first and last months may
    /// be partial.
    pub from: Option<NaiveDate>,
    pub through: Option<NaiveDate>,
    /// Most paid first, which is also the order of their series colors.
    pub payers: Vec<Payer>,
    pub fields: &'static [&'static str],
    /// `[payer][month][field]`.
    pub cells: Vec<Vec<Vec<f64>>>,
    pub day_edges: &'static [i64],
    /// `[payer][month][bucket]`: first decisions by days to payment.
    pub days: Vec<Vec<Vec<u32>>>,
    pub categories: Vec<Category>,
    /// `[payer, month, category, lines, amount]` for denied lines, by the
    /// cause of their largest denial reason.
    pub causes: Vec<[f64; 5]>,
    pub reasons: Vec<Reason>,
    /// `[payer, month, reason, lines, amount]`.
    pub reason_cells: Vec<[f64; 5]>,
    /// The codes billed, most billed first; the last is "Other" when the
    /// rest are added up.
    pub codes: Vec<String>,
    /// `[payer, month, code, lines, units, billed, paid, denied lines,
    /// denied amount]`.
    pub code_cells: Vec<[f64; 9]>,
    /// Claims sent, by the month sent, when 837s or claims CSVs are loaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<Sent>,
}

#[derive(Serialize)]
pub struct Payer {
    pub id: String,
    pub name: String,
}

#[derive(Serialize)]
pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    pub team: &'static str,
}

#[derive(Serialize)]
pub struct Reason {
    /// `GROUP-REASON`, e.g. `CO-97`.
    pub key: String,
    pub label: &'static str,
    pub category: &'static str,
}

#[derive(Serialize, Default)]
pub struct Sent {
    /// `YYYY-MM` of the months sent, oldest first.
    pub months: Vec<String>,
    /// `[payer][month][claims, billed, days_n, days_sum]`, with payers in
    /// the order of `Analytics::payers` and then payers with no
    /// remittances, named in `extra_payers`.
    pub cells: Vec<Vec<[f64; 4]>>,
    pub extra_payers: Vec<Payer>,
}

fn month_key(d: NaiveDate) -> (i32, u32) {
    (d.year(), d.month())
}

fn month_list(from: (i32, u32), to: (i32, u32)) -> Vec<(i32, u32)> {
    let mut out = Vec::new();
    let (mut y, mut m) = from;
    while (y, m) <= to {
        out.push((y, m));
        m += 1;
        if m > 12 {
            m = 1;
            y += 1;
        }
    }
    out
}

fn bucket(days: i64) -> usize {
    DAY_EDGES.iter().rposition(|&e| days >= e).unwrap_or(0)
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn build(ds: &Dataset) -> Analytics {
    let (Some(first), Some(last)) = (
        ds.claims.iter().map(|c| c.remit).min(),
        ds.claims.iter().map(|c| c.remit).max(),
    ) else {
        return Analytics::default();
    };
    let months = month_list(month_key(first), month_key(last));
    let mix: HashMap<(i32, u32), usize> = months.iter().enumerate().map(|(i, &m)| (m, i)).collect();
    let nm = months.len();

    // Payers, most paid first.
    let mut paid_by: Vec<(f64, usize)> = vec![(0.0, 0); ds.payers.len()];
    for (i, p) in paid_by.iter_mut().enumerate() {
        p.1 = i;
    }
    for c in &ds.claims {
        paid_by[c.payer as usize].0 += c.paid;
    }
    paid_by.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let order: Vec<usize> = paid_by.iter().map(|p| p.1).collect();
    let mut rank = vec![0usize; ds.payers.len()];
    for (r, &p) in order.iter().enumerate() {
        rank[p] = r;
    }
    let np = order.len();

    let nf = FIELDS.len();
    let field = |name: &str| FIELDS.iter().position(|f| *f == name).expect("a field");
    let (f_claims, f_clean, f_denied_claims, f_lines, f_denied_lines) = (
        field("claims"),
        field("clean"),
        field("denied_claims"),
        field("lines"),
        field("denied_lines"),
    );
    let (f_billed, f_allowed, f_paid, f_denied) = (
        field("billed"),
        field("allowed"),
        field("paid"),
        field("denied"),
    );
    let (f_rec_claims, f_rec, f_days_n, f_days_sum) = (
        field("recovered_claims"),
        field("recovered"),
        field("days_n"),
        field("days_sum"),
    );
    let mut cells = vec![vec![vec![0.0; nf]; nm]; np];
    let mut days = vec![vec![vec![0u32; DAY_EDGES.len()]; nm]; np];

    // Codes, most billed first.
    let mut billed_by_code: HashMap<u32, f64> = HashMap::new();
    for l in &ds.lines {
        if ds.codes.name(l.code) != "(CLAIM)" {
            *billed_by_code
                .entry(l.billed_code.unwrap_or(l.code))
                .or_default() += l.charge;
        }
    }
    let mut code_order: Vec<(u32, f64)> = billed_by_code.into_iter().collect();
    code_order.sort_by(|a, b| {
        b.1.total_cmp(&a.1)
            .then_with(|| ds.codes.name(a.0).cmp(ds.codes.name(b.0)))
    });
    let mut code_ix: HashMap<u32, usize> = HashMap::new();
    let mut codes: Vec<String> = Vec::new();
    for (i, (c, _)) in code_order.iter().enumerate() {
        if i < TOP_CODES || code_order.len() == TOP_CODES + 1 {
            code_ix.insert(*c, codes.len());
            codes.push(ds.codes.name(*c).to_string());
        }
    }
    let other = (code_order.len() > codes.len()).then(|| {
        codes.push("Other".into());
        codes.len() - 1
    });

    let cat_ix: HashMap<&str, usize> = codes::CATEGORIES
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id, i))
        .collect();
    let mut reason_ix: HashMap<String, usize> = HashMap::new();
    let mut reasons: Vec<Reason> = Vec::new();
    let mut causes: BTreeMap<(usize, usize, usize), (f64, f64)> = BTreeMap::new();
    let mut reason_cells: BTreeMap<(usize, usize, usize), (f64, f64)> = BTreeMap::new();
    let mut code_cells: BTreeMap<(usize, usize, usize), [f64; 6]> = BTreeMap::new();

    let readj = ds.readjudicated();
    let ranges = ds.claim_ranges();
    for (ci, c) in ds.claims.iter().enumerate() {
        let p = rank[c.payer as usize];
        let m = mix[&month_key(c.remit)];
        let row = &mut cells[p][m];
        row[f_paid] += c.paid;
        if readj[ci] {
            if c.paid > 0.0 {
                row[f_rec_claims] += 1.0;
                row[f_rec] += c.paid;
            }
            continue;
        }
        row[f_claims] += 1.0;
        row[f_billed] += c.charge;
        if let Some(lag) = c.lag_days() {
            row[f_days_n] += 1.0;
            row[f_days_sum] += lag as f64;
            days[p][m][bucket(lag)] += 1;
        }
        let (s0, s1) = ranges[ci];
        let mut any_denied = false;
        for l in &ds.lines[s0..s1] {
            let (denied, why) = crate::worklist::denial_of(ds, l);
            let is_claim_level = ds.codes.name(l.code) == "(CLAIM)";
            let row = &mut cells[p][m];
            row[f_allowed] += l.allowed;
            if !is_claim_level {
                row[f_lines] += 1.0;
            }
            let line_denied = denied >= 0.5;
            if line_denied {
                any_denied = true;
                row[f_denied] += denied;
                if !is_claim_level {
                    row[f_denied_lines] += 1.0;
                }
                let key = &why[0].0;
                let (g, r) = key.split_once('-').unwrap_or(("", key.as_str()));
                let cat = codes::denial_category(g, r).map_or("other", |c| c.id);
                let e = causes.entry((p, m, cat_ix[cat])).or_default();
                e.0 += 1.0;
                e.1 += denied;
                let ri = *reason_ix.entry(key.clone()).or_insert_with(|| {
                    reasons.push(Reason {
                        key: key.clone(),
                        label: codes::carc_label(r),
                        category: cat,
                    });
                    reasons.len() - 1
                });
                let e = reason_cells.entry((p, m, ri)).or_default();
                e.0 += 1.0;
                e.1 += denied;
            }
            if is_claim_level {
                continue;
            }
            let k = code_ix
                .get(&l.billed_code.unwrap_or(l.code))
                .copied()
                .or(other);
            if let Some(k) = k {
                let e = code_cells.entry((p, m, k)).or_default();
                e[0] += 1.0;
                e[1] += l.units;
                e[2] += l.charge;
                e[3] += l.paid;
                if line_denied {
                    e[4] += 1.0;
                    e[5] += denied;
                }
            }
        }
        let row = &mut cells[p][m];
        if any_denied || c.status == 4 {
            row[f_denied_claims] += 1.0;
        } else {
            row[f_clean] += 1.0;
        }
    }
    for p in cells.iter_mut() {
        for m in p.iter_mut() {
            for v in m.iter_mut() {
                *v = r2(*v);
            }
        }
    }

    Analytics {
        ready: true,
        months: months.iter().map(|(y, m)| format!("{y}-{m:02}")).collect(),
        from: Some(first),
        through: Some(last),
        payers: order
            .iter()
            .map(|&i| Payer {
                id: ds.payers[i].key.clone(),
                name: ds.payers[i].name.clone(),
            })
            .collect(),
        fields: FIELDS,
        cells,
        day_edges: DAY_EDGES,
        days,
        categories: codes::CATEGORIES
            .iter()
            .map(|c| Category {
                id: c.id,
                label: c.label,
                team: c.team,
            })
            .collect(),
        causes: causes
            .into_iter()
            .map(|((p, m, k), (n, a))| [p as f64, m as f64, k as f64, n, r2(a)])
            .collect(),
        reasons,
        reason_cells: reason_cells
            .into_iter()
            .map(|((p, m, k), (n, a))| [p as f64, m as f64, k as f64, n, r2(a)])
            .collect(),
        codes,
        code_cells: code_cells
            .into_iter()
            .map(|((p, m, k), v)| {
                [
                    p as f64,
                    m as f64,
                    k as f64,
                    v[0],
                    r2(v[1]),
                    r2(v[2]),
                    r2(v[3]),
                    v[4],
                    r2(v[5]),
                ]
            })
            .collect(),
        sent: sent(ds, &order),
    }
}

/// Claims sent by month: how many, billed, and days from service to sending.
fn sent(ds: &Dataset, order: &[usize]) -> Option<Sent> {
    let dates: Vec<NaiveDate> = ds.sent.iter().filter_map(|s| s.claim.submitted).collect();
    let (&lo, &hi) = (dates.iter().min()?, dates.iter().max()?);
    let months = month_list(month_key(lo), month_key(hi));
    let mix: HashMap<(i32, u32), usize> = months.iter().enumerate().map(|(i, &m)| (m, i)).collect();
    // Payers as remittances name them, then the rest.
    let keys: Vec<(String, String)> = ds
        .payers
        .iter()
        .map(|p| (p.key.clone(), p.name.clone()))
        .collect();
    let mut slot: HashMap<String, usize> = order
        .iter()
        .enumerate()
        .map(|(r, &p)| (ds.payers[p].key.clone(), r))
        .collect();
    let mut extra: Vec<Payer> = Vec::new();
    let mut cells: Vec<Vec<[f64; 4]>> = vec![vec![[0.0; 4]; months.len()]; order.len()];
    for s in &ds.sent {
        let c = &s.claim;
        let Some(on) = c.submitted else { continue };
        if c.frequency == "8" {
            continue;
        }
        let key = crate::contract::match_payer(&keys, &c.payer_id, &c.payer_name)
            .map(|p| ds.payers[p].key.clone())
            .unwrap_or_else(|| {
                if c.payer_id.trim().is_empty() {
                    crate::contract::normalize_name(&c.payer_name)
                } else {
                    c.payer_id.trim().to_uppercase()
                }
            });
        let pi = *slot.entry(key.clone()).or_insert_with(|| {
            extra.push(Payer {
                id: key.clone(),
                name: if c.payer_name.trim().is_empty() {
                    key.clone()
                } else {
                    crate::model::display_name(&c.payer_name)
                },
            });
            cells.push(vec![[0.0; 4]; months.len()]);
            cells.len() - 1
        });
        let e = &mut cells[pi][mix[&month_key(on)]];
        e[0] += 1.0;
        e[1] += c.billed();
        if let Some(d) = c.dos().filter(|_| !c.is_replacement()) {
            let lag = (on - d).num_days();
            if (0..=730).contains(&lag) {
                e[2] += 1.0;
                e[3] += lag as f64;
            }
        }
    }
    for p in cells.iter_mut() {
        for m in p.iter_mut() {
            m[1] = r2(m[1]);
        }
    }
    Some(Sent {
        months: months.iter().map(|(y, m)| format!("{y}-{m:02}")).collect(),
        cells,
        extra_payers: extra,
    })
}
