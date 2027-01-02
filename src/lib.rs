//! Payer Drift learns each payer's normal remittance behavior from 835 files
//! and flags the moment it changes.

pub mod ack;
pub mod analytics;
pub mod assets;
pub mod check;
pub mod claims;
pub mod codes;
pub mod contract;
pub mod csv;
pub mod detect;
pub mod era;
pub mod fix;
pub mod ingest;
pub mod matching;
pub mod model;
pub mod report;
pub mod rules;
#[cfg(feature = "cli")]
pub mod server;
pub mod stats;
pub mod synth;
pub mod underpay;
pub mod worklist;
pub mod workstate;
pub mod x12;
