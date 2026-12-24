//! Minimal, allocation-light X12 tokenizer.
//!
//! The delimiters of an interchange are read from its `ISA` header rather than
//! assumed, so files that use `|`, `^`, `\n` or other separators parse the
//! same as the common `*` / `:` / `~` trio.

use anyhow::{Result, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delimiters {
    pub element: char,
    pub component: char,
    pub segment: char,
}

impl Default for Delimiters {
    fn default() -> Self {
        Self {
            element: '*',
            component: ':',
            segment: '~',
        }
    }
}

/// One X12 segment. Element positions follow X12 notation: `el(1)` is the
/// first element after the segment id (e.g. `CLP01`).
#[derive(Debug, Clone)]
pub struct Segment<'a> {
    pub id: &'a str,
    elements: Vec<&'a str>,
    component: char,
}

impl<'a> Segment<'a> {
    /// Element `i` (1-based), or `""` when absent.
    pub fn el(&self, i: usize) -> &'a str {
        if i == 0 {
            return self.id;
        }
        self.elements.get(i - 1).copied().unwrap_or("").trim()
    }

    /// Component `j` (1-based) of element `i`, or `""` when absent.
    pub fn comp(&self, i: usize, j: usize) -> &'a str {
        let e = self.el(i);
        e.split(self.component)
            .nth(j.saturating_sub(1))
            .unwrap_or("")
            .trim()
    }

    /// All components of element `i`.
    pub fn comps(&self, i: usize) -> Vec<&'a str> {
        let e = self.el(i);
        if e.is_empty() {
            return Vec::new();
        }
        e.split(self.component).map(str::trim).collect()
    }

    pub fn len(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

/// Detect delimiters from the `ISA` segment. The element separator is the
/// byte right after `ISA`; the component separator is ISA16 and the segment
/// terminator is the character that follows it.
pub fn detect_delimiters(input: &str) -> Result<(usize, Delimiters)> {
    let start = match input.find("ISA") {
        Some(i) => i,
        None => {
            // Envelope-less fragment (ST..SE only): fall back to the usual trio.
            if input.contains("ST*835")
                || input.contains("CLP*")
                || input.contains("ST*837")
                || input.contains("CLM*")
            {
                return Ok((0, Delimiters::default()));
            }
            bail!("no ISA header found; not an X12 interchange");
        }
    };
    let bytes: Vec<char> = input[start..].chars().take(200).collect();
    if bytes.len() < 106 {
        bail!("ISA header is truncated");
    }
    let element = bytes[3];
    // Walk 16 element separators; ISA16 is the char right after the 16th.
    let mut seen = 0;
    let mut idx = 0;
    for (i, c) in bytes.iter().enumerate() {
        if *c == element {
            seen += 1;
            if seen == 16 {
                idx = i;
                break;
            }
        }
    }
    if seen < 16 || idx + 2 >= bytes.len() {
        bail!("could not locate ISA16 component separator");
    }
    let component = bytes[idx + 1];
    let segment = bytes[idx + 2];
    if element == component || element == segment || component == segment {
        bail!("ambiguous X12 delimiters in ISA header");
    }
    Ok((
        start,
        Delimiters {
            element,
            component,
            segment,
        },
    ))
}

/// Split an interchange into segments.
pub fn segments(input: &str) -> Result<(Delimiters, Vec<Segment<'_>>)> {
    let (start, d) = detect_delimiters(input)?;
    let body = &input[start..];
    let mut out = Vec::with_capacity(body.len() / 40);
    for raw in body.split(d.segment) {
        let raw = raw.trim_matches(|c: char| {
            c == '\r' || c == '\n' || c == ' ' || c == '\t' || c == '\u{feff}'
        });
        if raw.is_empty() {
            continue;
        }
        let mut parts = raw.split(d.element);
        let id = parts.next().unwrap_or("").trim();
        if id.is_empty() || id.len() > 3 || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        out.push(Segment {
            id,
            elements: parts.collect(),
            component: d.component,
        });
    }
    Ok((d, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ISA: &str = "ISA*00*          *00*          *ZZ*PAYER          *ZZ*PROVIDER       *260303*1200*^*00501*000000001*0*P*:~";

    #[test]
    fn detects_standard_delimiters() {
        let (_, d) = detect_delimiters(ISA).unwrap();
        assert_eq!(
            d,
            Delimiters {
                element: '*',
                component: ':',
                segment: '~'
            }
        );
    }

    #[test]
    fn detects_alternate_delimiters() {
        let alt = ISA.replace('*', "|").replace(':', ">").replace('~', "\n");
        let (_, d) = detect_delimiters(&alt).unwrap();
        assert_eq!(
            d,
            Delimiters {
                element: '|',
                component: '>',
                segment: '\n'
            }
        );
    }

    #[test]
    fn splits_segments_and_components() {
        let text = format!("{ISA}\nSVC*HC:97110:GP*124*58.4**2~");
        let (_, segs) = segments(&text).unwrap();
        let svc = segs.iter().find(|s| s.id == "SVC").unwrap();
        assert_eq!(svc.comp(1, 2), "97110");
        assert_eq!(svc.comp(1, 3), "GP");
        assert_eq!(svc.el(2), "124");
        assert_eq!(svc.el(4), "");
        assert_eq!(svc.el(5), "2");
        assert_eq!(svc.el(9), "");
    }
}
