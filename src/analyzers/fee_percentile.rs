use crate::models::FeePercentileTier;

/// Given the `fee_rate_sat_vb` of a tx and the block statistics p10/p25/p50/p75/p90/p99.
pub fn calculate_fee_percentile(
    fee_rate_sat_vb: Option<f64>,
    p10: f64,
    p25: f64,
    p50: f64,
    p75: f64,
    p90: f64,
    p99: f64,
) -> FeePercentileTier {
    let rate = match fee_rate_sat_vb {
        Some(r) => r,
        None => return FeePercentileTier::BelowP10,
    };

    if rate < p10 {
        FeePercentileTier::BelowP10
    } else if rate < p25 {
        FeePercentileTier::P10ToP25
    } else if rate < p50 {
        FeePercentileTier::P25ToP50
    } else if rate < p75 {
        FeePercentileTier::P50ToP75
    } else if rate < p90 {
        FeePercentileTier::P75ToP90
    } else if rate < p99 {
        FeePercentileTier::P90ToP99
    } else {
        FeePercentileTier::AboveP99
    }
}
