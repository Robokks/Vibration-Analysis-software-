/// 49-parameter catalog. Exact port of parameters.py:
///   14 base-stat params (7 stat fields × 2 reductions, unit="none") +
///    8 RMS/PK unit-family params (m/s2 and dB m/s2 × 2 reductions) +
///   27 harmonic params (9 order groups × 3 unit families)
///   = 49 total.
/// Parameter names are preserved verbatim (they round-trip through the DB).

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum ParameterKind { Windowed, Harmonic }

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum UnitConvert { None, GToMps2, GToDbMps2 }

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Reduction { Max, Avg }

/// Which gear-order frequency this harmonic parameter tracks.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum OrderSelector {
    /// Fixed input-shaft order (IN_S1.0)
    Constant(f64),
    /// Input mesh-order harmonic (IN_H1 / IN_H2 / IN_H3)
    MeshOrder(f64),
    /// Final-drive (counter-mesh) harmonic (CM_H1 / CM_H2 / CM_H3)
    FinalDriveMeshOrder(f64),
    /// Layshaft / output-S order (OUT_S1.0)
    LayshaftOrder(f64),
    /// Output-shaft order (OUTPUT_S1.0)
    OutputShaftOrder(f64),
}

#[derive(Debug, Clone, Serialize)]
pub struct ParameterSpec {
    pub name: String,
    pub kind: ParameterKind,
    pub unit_convert: UnitConvert,
    pub default_full_scale: f64,
    pub stat_field: Option<String>,
    pub reduction: Option<Reduction>,
    pub order_selector: Option<OrderSelector>,
    pub tolerance: f64,
}

impl ParameterSpec {
    fn windowed(name: &str, stat_field: &str, reduction: Reduction,
                unit: UnitConvert, full_scale: f64) -> Self {
        Self {
            name: name.into(), kind: ParameterKind::Windowed,
            unit_convert: unit, default_full_scale: full_scale,
            stat_field: Some(stat_field.into()), reduction: Some(reduction),
            order_selector: None, tolerance: 0.5,
        }
    }

    fn harmonic(name: &str, order: OrderSelector, unit: UnitConvert, full_scale: f64) -> Self {
        Self {
            name: name.into(), kind: ParameterKind::Harmonic,
            unit_convert: unit, default_full_scale: full_scale,
            stat_field: None, reduction: None,
            order_selector: Some(order), tolerance: 0.5,
        }
    }
}

pub fn build_catalog() -> Vec<ParameterSpec> {
    use Reduction::*; use UnitConvert::*; use OrderSelector::*;

    // ── 14 base-stat params (all 7 stat fields, unit="none", 2 reductions each) ─
    let mut v = vec![
        ParameterSpec::windowed("Mean max",      "mean",     Max, None, 10.0),
        ParameterSpec::windowed("Mean Avg",      "mean",     Avg, None, 10.0),
        ParameterSpec::windowed("Variance max",  "variance", Max, None, 10.0),
        ParameterSpec::windowed("Variance Avg",  "variance", Avg, None, 10.0),
        ParameterSpec::windowed("Skewness max",  "skewness", Max, None, 10.0),
        ParameterSpec::windowed("Skewness Avg",  "skewness", Avg, None, 10.0),
        ParameterSpec::windowed("Kurtosis max",  "kurtosis", Max, None, 30.0),
        ParameterSpec::windowed("Kurtosis Avg",  "kurtosis", Avg, None, 30.0),
        ParameterSpec::windowed("RMS max",       "rms",      Max, None, 10.0),
        ParameterSpec::windowed("RMS Avg",       "rms",      Avg, None, 10.0),
        ParameterSpec::windowed("PK max",        "peak",     Max, None, 20.0),
        ParameterSpec::windowed("PK Avg",        "peak",     Avg, None, 20.0),
        ParameterSpec::windowed("Crest max",     "crest",    Max, None,  5.0),
        ParameterSpec::windowed("Crest Avg",     "crest",    Avg, None,  5.0),
    ];

    // ── 8 RMS/PK unit-family params (m/s2 and dB m/s2 × 2 reductions) ──────────
    for (label, field) in [("RMS", "rms"), ("PK", "peak")] {
        v.push(ParameterSpec::windowed(&format!("{label} max (m/s2)"),    field, Max, GToMps2,    98.07));
        v.push(ParameterSpec::windowed(&format!("{label} Avg (m/s2)"),    field, Avg, GToMps2,    98.07));
        v.push(ParameterSpec::windowed(&format!("{label} max (dB m/s2)"), field, Max, GToDbMps2, 139.8));
        v.push(ParameterSpec::windowed(&format!("{label} Avg (dB m/s2)"), field, Avg, GToDbMps2, 139.8));
    }

    // ── 27 harmonic params (9 order groups × 3 unit families) ───────────────────
    // Unit suffix matches Python: "none"→"g", "g_to_mps2"→"m/s2", "g_to_db_mps2"→"dB m/s2"
    let harmonic_groups: &[(&str, OrderSelector, f64)] = &[
        ("IN_H1",      MeshOrder(1.0),            20.0),
        ("IN_H2",      MeshOrder(2.0),            20.0),
        ("IN_H3",      MeshOrder(3.0),            20.0),
        ("CM_H1",      FinalDriveMeshOrder(1.0),  20.0),
        ("CM_H2",      FinalDriveMeshOrder(2.0),  20.0),
        ("CM_H3",      FinalDriveMeshOrder(3.0),  20.0),
        ("IN_S1.0",    Constant(1.0),             20.0),
        ("OUT_S1.0",   LayshaftOrder(1.0),        20.0),
        ("OUTPUT_S1.0",OutputShaftOrder(1.0),     20.0),
    ];
    for (label, order, base_fs) in harmonic_groups {
        let mps2 = base_fs * 9.80665;
        v.push(ParameterSpec::harmonic(&format!("{label}(g)"),       order.clone(), None,      *base_fs));
        v.push(ParameterSpec::harmonic(&format!("{label}(m/s2)"),    order.clone(), GToMps2,     mps2));
        v.push(ParameterSpec::harmonic(&format!("{label}(dB m/s2)"), order.clone(), GToDbMps2, 139.8));
    }

    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_49_parameters() {
        assert_eq!(build_catalog().len(), 49);
    }

    #[test]
    fn all_names_unique() {
        let catalog = build_catalog();
        let mut names: Vec<&str> = catalog.iter().map(|p| p.name.as_str()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 49);
    }
}
