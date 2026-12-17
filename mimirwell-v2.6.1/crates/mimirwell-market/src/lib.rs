pub mod advanced_analytics;
pub mod alternatives;
pub mod analytics;
pub mod asset_location;
pub mod benchmarking;
pub mod etf_overlap;
pub mod lots;
pub mod options_wheel;
pub mod qsbs;
pub mod quotes;
pub mod risk;
pub mod screener;
pub mod xray;
pub mod wash_sale;

pub use benchmarking::{compute_portfolio_benchmark, compute_twr, compute_xirr, PortfolioBenchmarkResult};
pub use alternatives::{
    analyze_alternative_assets, AlternativeAssetInput, AlternativeAssetMetrics, AlternativesSummary,
};
pub use options_wheel::{
    analyze_options_wheel_and_yoc, DividendYocHolding, DividendYocRow, OptionWheelTrade,
    OptionsWheelAndYocResult,
};
pub use analytics::{
    compute_portfolio_analytics, AllocationDrift, BenchmarkPoint, DividendCalendarMonth,
    DividendCalendarPayout, PortfolioAnalytics,
};
pub use asset_location::{
    optimize_asset_location, AssetLocationHolding, AssetLocationRecommendation, AssetLocationResult,
};
pub use etf_overlap::{
    analyze_etf_overlap_and_fees, evaluate_cash_sweep_rules, get_tlh_replacement_pairs,
    CashSweepRecommendation, EtfFeeDragRow, EtfOverlapAndFeeReport, HoldingWeightInput,
    TlhReplacementPair, UnderlyingOverlapRow,
};
pub use lots::{
    find_tlh_candidates, optimize_tax_lots_spec_id, simulate_pre_trade, PreTradeRequest,
    PreTradeSimulation, SpecIdLotRecommendation, TlhCandidate,
};
pub use quotes::{compute_technicals_from_closes, fetch_single_quote, fetch_yahoo_chart_technicals, refresh_portfolio_quotes, refresh_portfolio_quotes_with_settings, ChartTechnicals, QuoteProvider};
pub use risk::{
    compute_portfolio_risk_analysis, CorrelationMatrix, DrawdownStressTest, GeographyExposure,
    OverlapWarning, PortfolioRiskAnalysis,
};
pub use screener::{run_quantitative_screener, ScreenerWeights};
pub use xray::{
    generate_rebalance_basket, RebalanceLeg,
    compute_portfolio_xray, compute_portfolio_xray_from_db, PortfolioXRayResult, RebalanceOrder,
    TreemapHolding,
};
pub use advanced_analytics::{
    compute_advanced_portfolio_analytics, AdvancedPortfolioAnalytics, CorrelationCell,
    DividendReinvestmentEntry, TlhAlert,
};
pub use qsbs::{
    compute_qsbs_and_wash_sale_summary, CrossAccountWashSaleRow, QsbsAndWashSaleSummary,
    QsbsPositionRow,
};
pub use wash_sale::{WashSale, WashSaleEngine, WashSaleStatus};
