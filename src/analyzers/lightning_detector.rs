use crate::models::{LightningIndicator, ScriptType};

pub fn detect_lightning_indicator(
    output_values: &[i64],
    output_scripts: &[ScriptType],
    input_sequences: &[i64],
) -> LightningIndicator {
    for (i, &val) in output_values.iter().enumerate() {
        if val == 330 {
            return LightningIndicator::AnchorOutput;
        }
        if val > 100_000 && output_scripts.get(i) == Some(&ScriptType::P2WSH) {
            return LightningIndicator::ChannelOpen;
        }
    }
    for &seq in input_sequences {
        if seq > 0 && seq < 0xFFFF_0000 {
            return LightningIndicator::ForceClose;
        }
    }
    LightningIndicator::NoSignal
}
