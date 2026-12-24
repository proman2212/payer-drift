//! Change-point statistics.
//!
//! Each series is a run of time buckets. For a candidate onset `t` we compare
//! two hypotheses: one stable regime across the whole series, or one regime
//! before `t` and another from `t` on. The log-likelihood ratio (LLR) of the
//! best `t` measures how much better "something changed here" explains the
//! data. Binary segmentation applies the same test inside each regime to find
//! later changes, such as a drift that was resolved.

use chrono::NaiveDate;

#[derive(Debug, Clone, Copy)]
pub struct BernBucket {
    pub date: NaiveDate,
    pub n: f64,
    pub k: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct GaussBucket {
    pub date: NaiveDate,
    pub n: f64,
    pub sum: f64,
    pub sumsq: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Split {
    /// Index of the first bucket of the right-hand regime.
    pub idx: usize,
    pub llr: f64,
}

fn xlogp(x: f64, p: f64) -> f64 {
    if x <= 0.0 || p <= 0.0 {
        0.0
    } else {
        x * p.ln()
    }
}

/// Maximised Bernoulli log-likelihood of `k` successes in `n` trials.
pub fn bern_ll(k: f64, n: f64) -> f64 {
    if n <= 0.0 {
        return 0.0;
    }
    let p = (k / n).clamp(0.0, 1.0);
    xlogp(k, p) + xlogp(n - k, 1.0 - p)
}

pub struct SplitRules {
    pub min_n: f64,
    pub min_days: i64,
}

fn span(b: &[impl HasDate]) -> i64 {
    match (b.first(), b.last()) {
        (Some(a), Some(z)) => (z.date() - a.date()).num_days(),
        _ => 0,
    }
}

pub trait HasDate {
    fn date(&self) -> NaiveDate;
}
impl HasDate for BernBucket {
    fn date(&self) -> NaiveDate {
        self.date
    }
}
impl HasDate for GaussBucket {
    fn date(&self) -> NaiveDate {
        self.date
    }
}

pub fn best_bern_split(b: &[BernBucket], rules: &SplitRules) -> Option<Split> {
    if b.len() < 2 {
        return None;
    }
    let total_n: f64 = b.iter().map(|x| x.n).sum();
    let total_k: f64 = b.iter().map(|x| x.k).sum();
    let ll0 = bern_ll(total_k, total_n);
    let (mut nl, mut kl) = (0.0, 0.0);
    let mut best: Option<Split> = None;
    for i in 1..b.len() {
        nl += b[i - 1].n;
        kl += b[i - 1].k;
        let (nr, kr) = (total_n - nl, total_k - kl);
        if nl < rules.min_n || nr < rules.min_n {
            continue;
        }
        if span(&b[..i]) < rules.min_days || span(&b[i..]) < rules.min_days {
            continue;
        }
        let llr = bern_ll(kl, nl) + bern_ll(kr, nr) - ll0;
        if best.is_none_or(|s| llr > s.llr) {
            best = Some(Split { idx: i, llr });
        }
    }
    best
}

pub fn best_mean_split(b: &[GaussBucket], sigma: f64, rules: &SplitRules) -> Option<Split> {
    if b.len() < 2 || sigma <= 0.0 {
        return None;
    }
    let total_n: f64 = b.iter().map(|x| x.n).sum();
    let total_s: f64 = b.iter().map(|x| x.sum).sum();
    let (mut nl, mut sl) = (0.0, 0.0);
    let mut best: Option<Split> = None;
    for i in 1..b.len() {
        nl += b[i - 1].n;
        sl += b[i - 1].sum;
        let (nr, sr) = (total_n - nl, total_s - sl);
        if nl < rules.min_n || nr < rules.min_n {
            continue;
        }
        if span(&b[..i]) < rules.min_days || span(&b[i..]) < rules.min_days {
            continue;
        }
        let d = sl / nl - sr / nr;
        let llr = (nl * nr / total_n) * d * d / (2.0 * sigma * sigma);
        if best.is_none_or(|s| llr > s.llr) {
            best = Some(Split { idx: i, llr });
        }
    }
    best
}

/// Binary segmentation. Returns sorted change indices with their LLRs.
pub fn segment<B: Copy>(
    b: &[B],
    threshold: f64,
    max_changes: usize,
    best: impl Fn(&[B]) -> Option<Split>,
) -> Vec<Split> {
    let mut found: Vec<Split> = Vec::new();
    let mut stack = vec![(0usize, b.len())];
    while let Some((lo, hi)) = stack.pop() {
        if found.len() >= max_changes || hi - lo < 2 {
            continue;
        }
        if let Some(s) = best(&b[lo..hi])
            && s.llr >= threshold
        {
            let idx = lo + s.idx;
            found.push(Split { idx, llr: s.llr });
            stack.push((lo, idx));
            stack.push((idx, hi));
        }
    }
    found.sort_by_key(|s| s.idx);
    found
}

/// Complementary error function (Numerical Recipes `erfcc`, |rel err| < 1.2e-7).
pub fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t
        * (-z * z - 1.26551223
            + t * (1.00002368
                + t * (0.37409196
                    + t * (0.09678418
                        + t * (-0.18628806
                            + t * (0.27886807
                                + t * (-1.13520398
                                    + t * (1.48851587 + t * (-0.82215223 + t * 0.17087277)))))))))
            .exp();
    if x >= 0.0 { r } else { 2.0 - r }
}

/// P-value of a change-point LLR, Bonferroni-corrected for `candidates`
/// possible onsets. Under H0, 2·LLR ~ χ²₁ at a fixed onset.
pub fn p_value(llr: f64, candidates: usize) -> f64 {
    let p = erfc(llr.max(0.0).sqrt());
    (p * candidates.max(1) as f64).min(1.0)
}

/// Wilson score interval (95%).
pub fn wilson(k: f64, n: f64) -> (f64, f64) {
    if n <= 0.0 {
        return (0.0, 0.0);
    }
    let z = 1.959964;
    let p = k / n;
    let denom = 1.0 + z * z / n;
    let centre = (p + z * z / (2.0 * n)) / denom;
    let half = z * ((p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt()) / denom;
    ((centre - half).max(0.0), (centre + half).min(1.0))
}

pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let pos = q * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let w = pos - lo as f64;
    sorted[lo] * (1.0 - w) + sorted[hi] * w
}

/// For a series in time order, which values to keep when looking for level
/// changes: a value is kept when it is within `tol` (relative) of the median
/// of the `window` values before it or of the `window` values after it. An
/// isolated outlier (one line paid for fewer units, a one-off reduction) is
/// far from both and is dropped; the first values after a real step change
/// match the values that follow them and are kept.
pub fn level_consistent(values: &[f64], window: usize, tol: f64) -> Vec<bool> {
    let near = |v: f64, side: &[f64]| {
        if side.is_empty() {
            return false;
        }
        let m = median(side);
        m.abs() < f64::EPSILON || ((v - m) / m).abs() <= tol
    };
    (0..values.len())
        .map(|i| {
            let before = &values[i.saturating_sub(window)..i];
            let after = &values[(i + 1).min(values.len())..(i + 1 + window).min(values.len())];
            (before.is_empty() && after.is_empty())
                || near(values[i], before)
                || near(values[i], after)
        })
        .collect()
}

pub fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    quantile(&v, 0.5)
}

/// Robust noise scale: MAD of first differences, which ignores level shifts.
pub fn robust_sigma(values_in_time_order: &[f64]) -> f64 {
    if values_in_time_order.len() < 3 {
        return 0.0;
    }
    let diffs: Vec<f64> = values_in_time_order
        .windows(2)
        .map(|w| w[1] - w[0])
        .collect();
    let med = median(&diffs);
    let dev: Vec<f64> = diffs.iter().map(|d| (d - med).abs()).collect();
    1.4826 * median(&dev) / std::f64::consts::SQRT_2
}

/// Robust noise scale from within-bucket spread: residuals from each
/// bucket's median, so neither level shifts nor ordering inside a bucket
/// can shrink it. Falls back to first differences when buckets are tiny.
pub fn robust_sigma_grouped<K: PartialEq>(sorted: &[(K, f64)]) -> f64 {
    let mut resid = Vec::new();
    let mut i = 0;
    while i < sorted.len() {
        let mut j = i + 1;
        while j < sorted.len() && sorted[j].0 == sorted[i].0 {
            j += 1;
        }
        if j - i >= 2 {
            let run: Vec<f64> = sorted[i..j].iter().map(|x| x.1).collect();
            let m = median(&run);
            resid.extend(run.iter().map(|x| (x - m).abs()));
        }
        i = j;
    }
    if resid.len() < 30 {
        let xs: Vec<f64> = sorted.iter().map(|x| x.1).collect();
        return robust_sigma(&xs);
    }
    1.4826 * median(&resid)
}

/// Mean and 95% interval of the mean for a set of values.
pub fn mean_ci(values: &[f64]) -> (f64, f64, f64) {
    let n = values.len() as f64;
    if n == 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    let half = 1.96 * (var / n).sqrt();
    (mean, mean - half, mean + half)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(i: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::Duration::days(i)
    }

    #[test]
    fn isolated_outliers_are_dropped_but_steps_are_kept() {
        let mut v = vec![100.0; 40];
        v[7] = 50.0; // one line paid at half
        v.extend(vec![88.5; 40]); // a fee cut
        v[60] = 44.25;
        let keep = level_consistent(&v, 15, 0.15);
        assert!(!keep[7] && !keep[60]);
        assert_eq!(keep.iter().filter(|k| !**k).count(), 2);
    }

    #[test]
    fn finds_bernoulli_step() {
        let b: Vec<BernBucket> = (0..100)
            .map(|i| BernBucket {
                date: day(i * 7),
                n: 30.0,
                k: if i < 60 { 1.0 } else { 12.0 },
            })
            .collect();
        let s = best_bern_split(
            &b,
            &SplitRules {
                min_n: 20.0,
                min_days: 14,
            },
        )
        .unwrap();
        assert_eq!(s.idx, 60);
        assert!(s.llr > 100.0);
    }

    #[test]
    fn stable_series_has_small_llr() {
        let b: Vec<BernBucket> = (0..100)
            .map(|i| BernBucket {
                date: day(i * 7),
                n: 30.0,
                k: if i % 10 == 0 { 2.0 } else { 1.0 },
            })
            .collect();
        let s = best_bern_split(
            &b,
            &SplitRules {
                min_n: 20.0,
                min_days: 14,
            },
        )
        .unwrap();
        assert!(s.llr < 5.0, "llr {}", s.llr);
    }

    #[test]
    fn segmentation_finds_spike_and_recovery() {
        let b: Vec<BernBucket> = (0..90)
            .map(|i| BernBucket {
                date: day(i * 7),
                n: 40.0,
                k: if (40..55).contains(&i) { 10.0 } else { 1.0 },
            })
            .collect();
        let rules = SplitRules {
            min_n: 20.0,
            min_days: 14,
        };
        let cps = segment(&b, 20.0, 3, |s| best_bern_split(s, &rules));
        let idx: Vec<usize> = cps.iter().map(|s| s.idx).collect();
        assert_eq!(idx, vec![40, 55]);
    }

    #[test]
    fn erfc_matches_reference() {
        assert!((erfc(0.0) - 1.0).abs() < 1e-7);
        assert!((erfc(1.0) - 0.157_299_207).abs() < 1e-7);
        assert!((erfc(2.0) - 0.004_677_735).abs() < 1e-8);
    }

    #[test]
    fn wilson_bounds() {
        let (lo, hi) = wilson(10.0, 100.0);
        assert!(lo > 0.05 && lo < 0.06);
        assert!(hi > 0.17 && hi < 0.18);
    }
}
