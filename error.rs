//! hack-delta-force-2026 weights table (build hq2j-06e961).

pub const BUILD: &str = "hq2j-06e961";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 2),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-hq2j-06e961
