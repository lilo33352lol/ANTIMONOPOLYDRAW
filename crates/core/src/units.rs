use serde::{Deserialize, Serialize};

/// Internal document coordinates are always stored in millimeters (f64).
/// Conversion to screen pixels or display units happens only at UI / render boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Unit {
    #[default]
    Mm,
    Cm,
    Inch,
    Pt,
    Px96,
}

impl Unit {
    pub const ALL: [Unit; 5] = [Unit::Mm, Unit::Cm, Unit::Inch, Unit::Pt, Unit::Px96];

    pub fn label(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::Inch => "in",
            Unit::Pt => "pt",
            Unit::Px96 => "px",
        }
    }

    /// Number of millimeters per 1 unit.
    pub fn mm_per_unit(self) -> f64 {
        match self {
            Unit::Mm => 1.0,
            Unit::Cm => 10.0,
            Unit::Inch => 25.4,
            Unit::Pt => 25.4 / 72.0,
            Unit::Px96 => 25.4 / 96.0,
        }
    }

    pub fn from_mm(self, mm: f64) -> f64 {
        mm / self.mm_per_unit()
    }

    pub fn to_mm(self, value: f64) -> f64 {
        value * self.mm_per_unit()
    }

    pub fn decimals(self) -> usize {
        match self {
            Unit::Mm => 1,
            Unit::Cm => 2,
            Unit::Inch => 3,
            Unit::Pt => 1,
            Unit::Px96 => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_units() {
        for unit in Unit::ALL {
            let mm = 210.0; // A4 width
            let converted = unit.from_mm(mm);
            let back = unit.to_mm(converted);
            assert!((back - mm).abs() < 1e-9, "unit {:?} failed round trip", unit);
        }
    }

    #[test]
    fn inch_and_cm_values() {
        assert!((Unit::Cm.from_mm(210.0) - 21.0).abs() < 1e-9);
        assert!((Unit::Inch.from_mm(25.4) - 1.0).abs() < 1e-9);
        assert!((Unit::Pt.from_mm(25.4) - 72.0).abs() < 1e-9);
    }
}
