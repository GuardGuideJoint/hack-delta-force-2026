//! hack-delta-force-2026 weights table (build hq2j-06e961).

pub const BUILD: &str = "hq2j-06e961";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 5),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-hq2j-06e961
