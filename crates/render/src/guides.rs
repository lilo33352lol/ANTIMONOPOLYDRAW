use vf_core::Unit;

/// Computes adaptive "nice" ruler/grid tick spacing using the 1-2-5 sequence
/// so labels never overlap at any zoom level.
pub fn compute_ruler_step(px_per_mm: f64, unit: Unit, min_major_px: f64) -> f64 {
    let px_per_unit = px_per_mm * unit.mm_per_unit();
    let raw_step_units = min_major_px / px_per_unit.max(1e-6);
    let exponent = raw_step_units.log10().floor();
    let base = 10.0_f64.powf(exponent);
    let fraction = raw_step_units / base;

    let nice = if fraction <= 1.0 {
        1.0
    } else if fraction <= 2.0 {
        2.0
    } else if fraction <= 5.0 {
        5.0
    } else {
        10.0
    };

    (nice * base).max(1e-4)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RulerTick {
    pub world_mm: f64,
    pub value_in_unit: f64,
    pub is_major: bool,
}

/// Generate visible ruler ticks across `[min_mm, max_mm]`.
pub fn generate_ticks(
    min_mm: f64,
    max_mm: f64,
    px_per_mm: f64,
    unit: Unit,
    min_major_px: f64,
) -> Vec<RulerTick> {
    let major_step_units = compute_ruler_step(px_per_mm, unit, min_major_px);
    let subdivisions = 5;
    let minor_step_units = major_step_units / subdivisions as f64;
    let minor_step_mm = unit.to_mm(minor_step_units);

    if minor_step_mm <= 1e-6 || !minor_step_mm.is_finite() {
        return Vec::new();
    }

    let start_idx = (min_mm / minor_step_mm).floor() as i64;
    let end_idx = (max_mm / minor_step_mm).ceil() as i64;

    let mut ticks = Vec::new();
    for i in start_idx..=end_idx {
        let world_mm = i as f64 * minor_step_mm;
        let is_major = i.rem_euclid(subdivisions as i64) == 0;
        let value_in_unit = i as f64 * minor_step_units;
        ticks.push(RulerTick {
            world_mm,
            value_in_unit,
            is_major,
        });
    }
    ticks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruler_step_is_always_1_2_5_multiple() {
        let step = compute_ruler_step(2.5, Unit::Mm, 70.0);
        assert!(step > 0.0);
        assert!((step - 50.0).abs() < 1e-6 || (step - 20.0).abs() < 1e-6 || (step - 100.0).abs() < 1e-6);
    }

    #[test]
    fn generates_major_and_minor_ticks() {
        let ticks = generate_ticks(0.0, 210.0, 2.5, Unit::Mm, 80.0);
        assert!(ticks.iter().any(|t| t.is_major));
        assert!(ticks.iter().any(|t| !t.is_major));
    }
}
