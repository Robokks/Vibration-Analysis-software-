/// 49-parameter catalog. Port of parameters.py.
/// Parameter names are preserved verbatim (they round-trip through the DB).

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum ParameterKind {
    Windowed,
    Harmonic,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum UnitConvert {
    None,
    GToMps2,
    GToDbMps2,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Reduction {
    Max,
    Avg,
}

/// Order selector: which gear order this parameter tracks.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum OrderSelector {
    /// Constant order (e.g. IN_H1 always = 1.0)
    Constant(f64),
    /// Drive mesh order (1× mesh)
    DriveMesh,
    /// Drive mesh × multiplier (harmonics)
    DriveMeshHarmonic(f64),
    /// Layshaft mesh order
    LayshaftMesh,
    LayshaftMeshHarmonic(f64),
    /// Output shaft mesh
    OutputMesh,
    OutputMeshHarmonic(f64),
}

#[derive(Debug, Clone, Serialize)]
pub struct ParameterSpec {
    pub name: String,
    pub kind: ParameterKind,
    pub unit_convert: UnitConvert,
    pub default_full_scale: f64,
    // windowed-only
    pub stat_field: Option<String>,
    pub reduction: Option<Reduction>,
    // harmonic-only
    pub order_selector: Option<OrderSelector>,
    pub tolerance: f64,
}

impl ParameterSpec {
    fn windowed(name: &str, stat_field: &str, reduction: Reduction, unit: UnitConvert, full_scale: f64) -> Self {
        Self {
            name: name.into(),
            kind: ParameterKind::Windowed,
            unit_convert: unit,
            default_full_scale: full_scale,
            stat_field: Some(stat_field.into()),
            reduction: Some(reduction),
            order_selector: None,
            tolerance: 0.5,
        }
    }

    fn harmonic(name: &str, order: OrderSelector, unit: UnitConvert, full_scale: f64) -> Self {
        Self {
            name: name.into(),
            kind: ParameterKind::Harmonic,
            unit_convert: unit,
            default_full_scale: full_scale,
            stat_field: None,
            reduction: None,
            order_selector: Some(order),
            tolerance: 0.5,
        }
    }
}

/// Build the full 49-parameter catalog.
/// Names match the real "Parameters" screen exactly (round-trip through DB).
pub fn build_catalog() -> Vec<ParameterSpec> {
    use Reduction::*; use UnitConvert::*; use OrderSelector::*;
    vec![
        // ---- Windowed base stats (3 unit families × 7 fields × 2 reductions = 42) ----
        // Mean
        ParameterSpec::windowed("Mean max", "mean", Max, None, 10.0),
        ParameterSpec::windowed("Mean Avg", "mean", Avg, None, 10.0),
        ParameterSpec::windowed("Mean max (m/s2)", "mean", Max, GToMps2, 98.07),
        ParameterSpec::windowed("Mean Avg (m/s2)", "mean", Avg, GToMps2, 98.07),
        ParameterSpec::windowed("Mean max (dB)", "mean", Max, GToDbMps2, 139.8),
        ParameterSpec::windowed("Mean Avg (dB)", "mean", Avg, GToDbMps2, 139.8),
        // RMS
        ParameterSpec::windowed("RMS max", "rms", Max, None, 10.0),
        ParameterSpec::windowed("RMS Avg", "rms", Avg, None, 10.0),
        ParameterSpec::windowed("RMS max (m/s2)", "rms", Max, GToMps2, 98.07),
        ParameterSpec::windowed("RMS Avg (m/s2)", "rms", Avg, GToMps2, 98.07),
        ParameterSpec::windowed("RMS max (dB)", "rms", Max, GToDbMps2, 139.8),
        ParameterSpec::windowed("RMS Avg (dB)", "rms", Avg, GToDbMps2, 139.8),
        // Peak
        ParameterSpec::windowed("PK max", "peak", Max, None, 10.0),
        ParameterSpec::windowed("PK Avg", "peak", Avg, None, 10.0),
        ParameterSpec::windowed("PK max (m/s2)", "peak", Max, GToMps2, 98.07),
        ParameterSpec::windowed("PK Avg (m/s2)", "peak", Avg, GToMps2, 98.07),
        ParameterSpec::windowed("PK max (dB)", "peak", Max, GToDbMps2, 139.8),
        ParameterSpec::windowed("PK Avg (dB)", "peak", Avg, GToDbMps2, 139.8),
        // Crest
        ParameterSpec::windowed("Crest max", "crest", Max, None, 10.0),
        ParameterSpec::windowed("Crest Avg", "crest", Avg, None, 10.0),
        // Variance
        ParameterSpec::windowed("Variance max", "variance", Max, None, 100.0),
        ParameterSpec::windowed("Variance Avg", "variance", Avg, None, 100.0),
        // Skewness
        ParameterSpec::windowed("Skewness max", "skewness", Max, None, 3.0),
        ParameterSpec::windowed("Skewness Avg", "skewness", Avg, None, 3.0),
        // Kurtosis
        ParameterSpec::windowed("Kurtosis max", "kurtosis", Max, None, 10.0),
        ParameterSpec::windowed("Kurtosis Avg", "kurtosis", Avg, None, 10.0),

        // ---- Harmonic order peaks (3 unit families × 7 orders = 21) ----
        // IN_H1 (order 1 = fundamental input shaft)
        ParameterSpec::harmonic("IN_H1(g)", Constant(1.0), None, 10.0),
        ParameterSpec::harmonic("IN_H1(m/s2)", Constant(1.0), GToMps2, 98.07),
        ParameterSpec::harmonic("IN_H1(dB)", Constant(1.0), GToDbMps2, 139.8),
        // IN_H2
        ParameterSpec::harmonic("IN_H2(g)", Constant(2.0), None, 10.0),
        ParameterSpec::harmonic("IN_H2(m/s2)", Constant(2.0), GToMps2, 98.07),
        ParameterSpec::harmonic("IN_H2(dB)", Constant(2.0), GToDbMps2, 139.8),
        // Drive mesh
        ParameterSpec::harmonic("DM(g)", DriveMesh, None, 10.0),
        ParameterSpec::harmonic("DM(m/s2)", DriveMesh, GToMps2, 98.07),
        ParameterSpec::harmonic("DM(dB)", DriveMesh, GToDbMps2, 139.8),
        // Drive mesh 2nd harmonic
        ParameterSpec::harmonic("DM_H2(g)", DriveMeshHarmonic(2.0), None, 10.0),
        ParameterSpec::harmonic("DM_H2(m/s2)", DriveMeshHarmonic(2.0), GToMps2, 98.07),
        ParameterSpec::harmonic("DM_H2(dB)", DriveMeshHarmonic(2.0), GToDbMps2, 139.8),
        // Layshaft mesh
        ParameterSpec::harmonic("LS(g)", LayshaftMesh, None, 10.0),
        ParameterSpec::harmonic("LS(m/s2)", LayshaftMesh, GToMps2, 98.07),
        ParameterSpec::harmonic("LS(dB)", LayshaftMesh, GToDbMps2, 139.8),
        // Output mesh
        ParameterSpec::harmonic("OUT(g)", OutputMesh, None, 10.0),
        ParameterSpec::harmonic("OUT(m/s2)", OutputMesh, GToMps2, 98.07),
        ParameterSpec::harmonic("OUT(dB)", OutputMesh, GToDbMps2, 139.8),
        // Output mesh 2nd harmonic
        ParameterSpec::harmonic("OUT_H2(g)", OutputMeshHarmonic(2.0), None, 10.0),
        ParameterSpec::harmonic("OUT_H2(m/s2)", OutputMeshHarmonic(2.0), GToMps2, 98.07),
        ParameterSpec::harmonic("OUT_H2(dB)", OutputMeshHarmonic(2.0), GToDbMps2, 139.8),
    ]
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
