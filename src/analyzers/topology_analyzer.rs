use crate::models::{IoScaleTier, StructuralPattern};

pub fn analyze_topology(input_count: i32, output_count: i32) -> (StructuralPattern, IoScaleTier) {
    let total_io = input_count + output_count;

    let scale = if total_io <= 2 {
        IoScaleTier::Minimal
    } else if total_io <= 4 {
        IoScaleTier::Basic
    } else if total_io <= 10 {
        IoScaleTier::Low
    } else if total_io <= 25 {
        IoScaleTier::Medium
    } else if total_io <= 50 {
        IoScaleTier::High
    } else if total_io <= 100 {
        IoScaleTier::Institutional
    } else if total_io <= 500 {
        IoScaleTier::Wholesale
    } else {
        IoScaleTier::Massive
    };

    let is_consolidation = input_count >= 3 && output_count <= 2;
    let is_distribution = input_count <= 2 && output_count >= 5;
    let is_simple_send = input_count <= 2 && output_count <= 2;
    let is_sweep = input_count >= 2 && output_count == 1;
    let is_extreme_fan_out = input_count <= 2 && output_count >= 20;
    let is_extreme_fan_in = input_count >= 20 && output_count <= 3;
    let is_symmetric_complex = input_count > 3
        && output_count > 3
        && (input_count as f64 / output_count as f64).abs() < 2.0;

    let pattern = if is_extreme_fan_out {
        StructuralPattern::ExtremeFanOut
    } else if is_extreme_fan_in {
        StructuralPattern::ExtremeFanIn
    } else if is_sweep {
        StructuralPattern::TotalSweep
    } else if is_distribution {
        StructuralPattern::Distribution
    } else if is_consolidation {
        StructuralPattern::Consolidation
    } else if is_symmetric_complex {
        StructuralPattern::SymmetricComplex
    } else if is_simple_send {
        StructuralPattern::SimpleSend
    } else {
        StructuralPattern::AsymmetricComplex
    };

    (pattern, scale)
}
