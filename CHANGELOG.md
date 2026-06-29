# Changelog

## [0.1.0] - 2024-06-29

### Added
- Initial release
- `TxFeatures` struct with ~50 fields for transaction feature extraction
- 20 classification enums (FeeRateTier, StructuralPattern, ScriptType, etc.)
- 6 analyzer modules: topology, utxo_age_classifier, change_detector, fee_percentile, lightning_detector, btc_price_encoder
- 8 bundled heuristics: consolidation, distribution, coinjoin_detection, urgent_execution, address_reuse, round_value, hft_consolidation, long_term_supply_activation
- `HeuristicRegistry::default_registry()` for zero-config usage
- `BitcoinRpc` trait + `JsonRpcClient` (ureq-based, no async runtime required)
- 91 unit tests + 4 doc tests
