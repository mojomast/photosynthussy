use serde::{Deserialize, Serialize};

// ============================================================================
// Data Structures
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub raw_input_size: usize,
    pub prep_time: f64,
    pub core_time: f64,
    pub gap_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalvinRun {
    pub input_signature: String,
    pub fixation: f64,
    pub reduction: f64,
    pub regeneration: f64,
    pub wasted: f64,
    pub output_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FluorescenceSample {
    pub user_time: f64,
    pub sys_time: f64,
    pub ctx_switches: usize,
    pub page_faults: usize,
    pub output_units: usize,
    pub cycles: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StomatalState {
    pub queue_depth: usize,
    pub error_rate: f64,
    pub resource_pressure: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionLeaf {
    pub func_id: String,
    pub calls: Vec<FunctionCall>,
    pub calvin_runs: Vec<CalvinRun>,
    pub fluorescence_samples: Vec<FluorescenceSample>,
    pub stomatal_states: Vec<StomatalState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceProfile {
    pub functions: Vec<FunctionLeaf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathwayResult {
    pub func_id: String,
    pub pathway: String,
    pub diagnosis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalvinResult {
    pub func_id: String,
    pub photorespiration_ratio: f64,
    pub diagnosis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StomatalResult {
    pub gs: f64,
    pub gs_max: f64,
    pub photosynthesis_rate: f64,
    pub advice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FluorescenceResult {
    pub qp: f64,
    pub npq: f64,
    pub fv_fm: f64,
    pub diagnosis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionAnalysis {
    pub func_id: String,
    pub pathway: PathwayResult,
    pub calvin: CalvinResult,
    pub fluorescence: FluorescenceResult,
    pub stomatal: Option<StomatalResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BotanicalAnalysis {
    pub functions: Vec<FunctionAnalysis>,
    pub overall_diagnosis: String,
}

// ============================================================================
// Pathway Classifier
// ============================================================================

pub struct PathwayClassifier;

impl PathwayClassifier {
    pub fn classify(func_id: &str, calls: &[FunctionCall]) -> PathwayResult {
        if calls.len() < 10 {
            return PathwayResult {
                func_id: func_id.to_string(),
                pathway: "unknown".to_string(),
                diagnosis: format!("{}: insufficient data (<10 calls)", func_id),
            };
        }

        let avg_prep: f64 = calls.iter().map(|c| c.prep_time).sum::<f64>() / calls.len() as f64;
        let avg_core: f64 = calls.iter().map(|c| c.core_time).sum::<f64>() / calls.len() as f64;
        let avg_gap: f64 = calls.iter().map(|c| c.gap_ms).sum::<f64>() / calls.len() as f64;

        // C4: significant prep overhead that reduces core time
        if avg_prep > avg_core * 0.3 && avg_core < avg_prep * 2.0 {
            return PathwayResult {
                func_id: func_id.to_string(),
                pathway: "C4".to_string(),
                diagnosis: format!(
                    "{}: C4 pathway — healthy pre-concentration, monitor ATP cost.",
                    func_id
                ),
            };
        }

        // CAM: long gaps between calls with batch-like size spikes
        // Using median to avoid the mathematical impossibility of outliers
        // exceeding 3x the mean when they constitute >40% of the data.
        let mut gaps: Vec<f64> = calls.iter().map(|c| c.gap_ms).collect();
        gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median_gap = if gaps.len() % 2 == 0 {
            (gaps[gaps.len() / 2 - 1] + gaps[gaps.len() / 2]) / 2.0
        } else {
            gaps[gaps.len() / 2]
        };
        let batch_ratio = if median_gap > 0.0 {
            calls.iter().filter(|c| c.gap_ms > median_gap * 5.0).count() as f64
                / calls.len() as f64
        } else {
            0.0
        };

        if batch_ratio > 0.4 && avg_gap > 100.0 {
            return PathwayResult {
                func_id: func_id.to_string(),
                pathway: "CAM".to_string(),
                diagnosis: format!(
                    "{}: CAM pathway — nocturnal deferral active, watch daytime burst capacity.",
                    func_id
                ),
            };
        }

        // Default: C3
        PathwayResult {
            func_id: func_id.to_string(),
            pathway: "C3".to_string(),
            diagnosis: format!(
                "{}: C3 pathway — consider C4 pre-batching or CAM deferred writes.",
                func_id
            ),
        }
    }
}

// ============================================================================
// Calvin Profiler
// ============================================================================

pub struct CalvinProfiler;

impl CalvinProfiler {
    pub fn photorespiration_ratio(runs: &[CalvinRun]) -> f64 {
        if runs.is_empty() {
            return 0.0;
        }
        let total_productive: f64 = runs
            .iter()
            .map(|r| r.fixation + r.reduction + r.regeneration)
            .sum();
        let total_wasted: f64 = runs.iter().map(|r| r.wasted).sum();
        total_wasted / total_productive.max(1e-9)
    }

    pub fn diagnose(func_id: &str, runs: &[CalvinRun]) -> CalvinResult {
        let pr = Self::photorespiration_ratio(runs);
        let diagnosis = if pr > 0.5 {
            format!(
                "{}: SEVERE photorespiration (PR={:.2}). RuBisCO is grabbing O₂ — add input pre-screening (C4 malate layer).",
                func_id, pr
            )
        } else if pr > 0.2 {
            format!(
                "{}: Moderate photorespiration (PR={:.2}). Consider RuBP regeneration tuning or branch-prediction hints.",
                func_id, pr
            )
        } else {
            format!(
                "{}: Efficient fixation (PR={:.2}). Calvin cycle balanced.",
                func_id, pr
            )
        };

        CalvinResult {
            func_id: func_id.to_string(),
            photorespiration_ratio: pr,
            diagnosis,
        }
    }
}

// ============================================================================
// Stomatal Model
// ============================================================================

#[derive(Debug, Clone)]
pub struct StomatalModel {
    pub gs: f64,
    pub gs_max: f64,
}

impl StomatalModel {
    pub fn new(max_conductance: f64) -> Self {
        Self {
            gs: max_conductance,
            gs_max: max_conductance,
        }
    }

    pub fn update(&mut self, queue_depth: usize, error_rate: f64, resource_pressure: f64) {
        let demand = (queue_depth as f64 / 10.0).min(1.0);
        let stress = error_rate.max(resource_pressure);
        let target = self.gs_max * (demand * (1.0 - stress));
        self.gs += (target - self.gs) * 0.1;
        self.gs = self.gs.max(0.0).min(self.gs_max);
    }

    pub fn photosynthesis_rate(&self, light_availability: f64) -> f64 {
        light_availability.min(self.gs)
    }

    pub fn advise(&self, queue_depth: usize, error_rate: f64) -> String {
        if self.gs < self.gs_max * 0.2 {
            format!(
                "STOMATAL CLOSURE: gₛ={:.1}. Backpressure severe — queue depth {}, stress {:.1}%. Add connection pooling or shard load.",
                self.gs, queue_depth, error_rate * 100.0
            )
        } else if self.gs < self.gs_max * 0.6 {
            format!(
                "STOMATAL PARTIAL CLOSURE: gₛ={:.1}. Throughput constrained by gate, not by demand.",
                self.gs
            )
        } else {
            format!(
                "STOMATA OPEN: gₛ={:.1}. Gate is not the bottleneck.",
                self.gs
            )
        }
    }

    pub fn analyze_states(_func_id: &str, states: &[StomatalState], gs_max: f64) -> StomatalResult {
        let mut model = Self::new(gs_max);
        for state in states {
            model.update(state.queue_depth, state.error_rate, state.resource_pressure);
        }
        let last = states.last().cloned().unwrap_or(StomatalState {
            queue_depth: 0,
            error_rate: 0.0,
            resource_pressure: 0.0,
        });
        let rate = model.photosynthesis_rate(gs_max);
        let advice = model.advise(last.queue_depth, last.error_rate);
        StomatalResult {
            gs: model.gs,
            gs_max: model.gs_max,
            photosynthesis_rate: rate,
            advice,
        }
    }
}

// ============================================================================
// Fluorescence Profiler
// ============================================================================

pub struct FluorescenceProfiler;

impl FluorescenceProfiler {
    pub fn photochemical_quenching(samples: &[FluorescenceSample]) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let total_user: f64 = samples.iter().map(|s| s.user_time).sum();
        let total_sys: f64 = samples.iter().map(|s| s.sys_time).sum();
        let total = total_user + total_sys;
        total_user / total.max(1e-9)
    }

    pub fn npq_index(samples: &[FluorescenceSample]) -> f64 {
        if samples.is_empty() {
            return 0.0;
        }
        let total_ctx: f64 = samples.iter().map(|s| s.ctx_switches as f64).sum();
        let total_pf: f64 = samples.iter().map(|s| s.page_faults as f64).sum();
        let total_out: f64 = samples.iter().map(|s| s.output_units as f64).sum();
        (total_ctx + total_pf * 10.0) / total_out.max(1.0)
    }

    pub fn fv_fm_ratio(samples: &[FluorescenceSample]) -> f64 {
        if samples.len() < 2 {
            return 1.0;
        }
        let dark = &samples[0];
        let light = samples.iter().max_by_key(|s| s.cycles).unwrap_or(dark);
        let dark_yield = dark.output_units as f64 / dark.cycles.max(1) as f64;
        let light_yield = light.output_units as f64 / light.cycles.max(1) as f64;
        light_yield / dark_yield.max(1e-9)
    }

    pub fn diagnose(_func_id: &str, samples: &[FluorescenceSample]) -> FluorescenceResult {
        let qp = Self::photochemical_quenching(samples);
        let npq = Self::npq_index(samples);
        let fvfm = Self::fv_fm_ratio(samples);

        let mut parts = Vec::new();
        if qp < 0.5 {
            parts.push(format!(
                "Low photochemical quenching (qP={:.2}) — most cycles are sys/spin.",
                qp
            ));
        }
        if npq > 100.0 {
            parts.push(format!(
                "High NPQ ({:.1}) — defensive overhead dominating. Check GC/locks/memory.",
                npq
            ));
        }
        if fvfm < 0.6 {
            parts.push(format!(
                "Low Fv/Fm ({:.2}) — peak-load efficiency collapsed vs baseline.",
                fvfm
            ));
        }

        let diagnosis = if parts.is_empty() {
            format!(
                "FLUORESCENCE NORMAL: qP={:.2}, NPQ={:.1}, Fv/Fm={:.2}",
                qp, npq, fvfm
            )
        } else {
            format!("PHOTOSYSTEM STRESS: {}", parts.join(" "))
        };

        FluorescenceResult {
            qp,
            npq,
            fv_fm: fvfm,
            diagnosis,
        }
    }
}

// ============================================================================
// Analyzer
// ============================================================================

pub struct Analyzer;

impl Analyzer {
    pub fn analyze(profile: &PerformanceProfile) -> BotanicalAnalysis {
        let mut analyses = Vec::new();
        for leaf in &profile.functions {
            let pathway = PathwayClassifier::classify(&leaf.func_id, &leaf.calls);
            let calvin = CalvinProfiler::diagnose(&leaf.func_id, &leaf.calvin_runs);
            let fluorescence = FluorescenceProfiler::diagnose(&leaf.func_id, &leaf.fluorescence_samples);
            let stomatal = if !leaf.stomatal_states.is_empty() {
                Some(StomatalModel::analyze_states(
                    &leaf.func_id,
                    &leaf.stomatal_states,
                    100.0,
                ))
            } else {
                None
            };

            analyses.push(FunctionAnalysis {
                func_id: leaf.func_id.clone(),
                pathway,
                calvin,
                fluorescence,
                stomatal,
            });
        }

        let overall_diagnosis = Self::overall_diagnosis(&analyses);
        BotanicalAnalysis {
            functions: analyses,
            overall_diagnosis,
        }
    }

    fn overall_diagnosis(analyses: &[FunctionAnalysis]) -> String {
        if analyses.is_empty() {
            return "No functions analyzed.".to_string();
        }

        let c3_count = analyses
            .iter()
            .filter(|a| a.pathway.pathway == "C3")
            .count();
        let severe_pr = analyses
            .iter()
            .filter(|a| a.calvin.photorespiration_ratio > 0.5)
            .count();
        let high_npq = analyses.iter().filter(|a| a.fluorescence.npq > 100.0).count();
        let closed_stomata = analyses
            .iter()
            .filter(|a| {
                a.stomatal
                    .as_ref()
                    .map_or(false, |s| s.gs < s.gs_max * 0.2)
            })
            .count();

        let mut parts = Vec::new();
        if c3_count > 0 {
            parts.push(format!("{} C3 functions could benefit from C4/CAM optimization.", c3_count));
        }
        if severe_pr > 0 {
            parts.push(format!(
                "{} functions show severe photorespiration.",
                severe_pr
            ));
        }
        if high_npq > 0 {
            parts.push(format!("{} functions under high NPQ stress.", high_npq));
        }
        if closed_stomata > 0 {
            parts.push(format!("{} gates show stomatal closure.", closed_stomata));
        }

        if parts.is_empty() {
            "Overall system photosynthesis healthy.".to_string()
        } else {
            parts.join(" ")
        }
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // --- PathwayClassifier tests ---

    #[test]
    fn test_classify_unknown() {
        let calls: Vec<FunctionCall> = (0..5)
            .map(|_| FunctionCall {
                raw_input_size: 100,
                prep_time: 1.0,
                core_time: 5.0,
                gap_ms: 50.0,
            })
            .collect();
        let result = PathwayClassifier::classify("f", &calls);
        assert_eq!(result.pathway, "unknown");
    }

    #[test]
    fn test_classify_c4() {
        let calls: Vec<FunctionCall> = (0..12)
            .map(|_| FunctionCall {
                raw_input_size: 100,
                prep_time: 5.0,
                core_time: 2.0,
                gap_ms: 50.0,
            })
            .collect();
        let result = PathwayClassifier::classify("f", &calls);
        assert_eq!(result.pathway, "C4");
    }

    #[test]
    fn test_classify_cam() {
        let mut calls: Vec<FunctionCall> = Vec::new();
        for i in 0..12 {
            calls.push(FunctionCall {
                raw_input_size: 100,
                prep_time: 0.5,
                core_time: 2.0,
                gap_ms: if i < 5 { 1200.0 } else { 10.0 },
            });
        }
        let result = PathwayClassifier::classify("f", &calls);
        assert_eq!(result.pathway, "CAM");
    }

    #[test]
    fn test_classify_c3() {
        let calls: Vec<FunctionCall> = (0..12)
            .map(|_| FunctionCall {
                raw_input_size: 100,
                prep_time: 0.1,
                core_time: 5.0,
                gap_ms: 50.0,
            })
            .collect();
        let result = PathwayClassifier::classify("f", &calls);
        assert_eq!(result.pathway, "C3");
    }

    // --- CalvinProfiler tests ---

    #[test]
    fn test_photorespiration_ratio_empty() {
        let runs: Vec<CalvinRun> = vec![];
        assert_eq!(CalvinProfiler::photorespiration_ratio(&runs), 0.0);
    }

    #[test]
    fn test_photorespiration_ratio_zero() {
        let runs = vec![CalvinRun {
            input_signature: "sig".to_string(),
            fixation: 1.0,
            reduction: 2.0,
            regeneration: 1.0,
            wasted: 0.0,
            output_size: 100,
        }];
        assert_eq!(CalvinProfiler::photorespiration_ratio(&runs), 0.0);
    }

    #[test]
    fn test_photorespiration_ratio_high() {
        let runs = vec![
            CalvinRun {
                input_signature: "sig".to_string(),
                fixation: 1.0,
                reduction: 2.0,
                regeneration: 1.0,
                wasted: 4.0,
                output_size: 100,
            },
        ];
        let pr = CalvinProfiler::photorespiration_ratio(&runs);
        assert!((pr - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_calvin_diagnose_severe() {
        let runs = vec![CalvinRun {
            input_signature: "sig".to_string(),
            fixation: 1.0,
            reduction: 1.0,
            regeneration: 1.0,
            wasted: 10.0,
            output_size: 100,
        }];
        let result = CalvinProfiler::diagnose("f", &runs);
        assert!(result.photorespiration_ratio > 0.5);
        assert!(result.diagnosis.contains("SEVERE"));
    }

    // --- StomatalModel tests ---

    #[test]
    fn test_stomatal_open() {
        let mut model = StomatalModel::new(100.0);
        model.update(0, 0.0, 0.0);
        assert!(model.gs > 50.0);
    }

    #[test]
    fn test_stomatal_closure() {
        let mut model = StomatalModel::new(100.0);
        // High stress should close stomata over multiple updates
        for _ in 0..50 {
            model.update(100, 0.9, 0.9);
        }
        assert!(model.gs < 20.0);
    }

    #[test]
    fn test_photosynthesis_rate_limited() {
        let mut model = StomatalModel::new(100.0);
        model.update(0, 0.0, 0.0);
        assert_eq!(model.photosynthesis_rate(50.0), 50.0);
    }

    #[test]
    fn test_stomatal_analyze_states() {
        let states = vec![
            StomatalState {
                queue_depth: 0,
                error_rate: 0.0,
                resource_pressure: 0.0,
            },
            StomatalState {
                queue_depth: 50,
                error_rate: 0.0,
                resource_pressure: 0.0,
            },
        ];
        let result = StomatalModel::analyze_states("gate", &states, 100.0);
        assert!(result.gs > 0.0);
    }

    // --- FluorescenceProfiler tests ---

    #[test]
    fn test_qp_empty() {
        let samples: Vec<FluorescenceSample> = vec![];
        assert_eq!(FluorescenceProfiler::photochemical_quenching(&samples), 0.0);
    }

    #[test]
    fn test_qp_all_user() {
        let samples = vec![FluorescenceSample {
            user_time: 10.0,
            sys_time: 0.0,
            ctx_switches: 0,
            page_faults: 0,
            output_units: 100,
            cycles: 1000,
        }];
        assert!((FluorescenceProfiler::photochemical_quenching(&samples) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_npq_high() {
        let samples = vec![FluorescenceSample {
            user_time: 1.0,
            sys_time: 1.0,
            ctx_switches: 100,
            page_faults: 100,
            output_units: 1,
            cycles: 1000,
        }];
        let npq = FluorescenceProfiler::npq_index(&samples);
        assert!(npq > 100.0);
    }

    #[test]
    fn test_fv_fm_baseline() {
        let samples = vec![FluorescenceSample {
            user_time: 1.0,
            sys_time: 0.0,
            ctx_switches: 0,
            page_faults: 0,
            output_units: 100,
            cycles: 1000,
        }];
        assert_eq!(FluorescenceProfiler::fv_fm_ratio(&samples), 1.0);
    }

    // --- Analyzer tests ---

    #[test]
    fn test_analyze_empty() {
        let profile = PerformanceProfile {
            functions: vec![],
        };
        let result = Analyzer::analyze(&profile);
        assert_eq!(result.overall_diagnosis, "No functions analyzed.");
    }

    #[test]
    fn test_analyze_single_function() {
        let profile = PerformanceProfile {
            functions: vec![FunctionLeaf {
                func_id: "process".to_string(),
                calls: (0..12)
                    .map(|_| FunctionCall {
                        raw_input_size: 100,
                        prep_time: 0.1,
                        core_time: 5.0,
                        gap_ms: 50.0,
                    })
                    .collect(),
                calvin_runs: vec![CalvinRun {
                    input_signature: "sig".to_string(),
                    fixation: 1.0,
                    reduction: 2.0,
                    regeneration: 1.0,
                    wasted: 0.5,
                    output_size: 100,
                }],
                fluorescence_samples: vec![FluorescenceSample {
                    user_time: 8.0,
                    sys_time: 2.0,
                    ctx_switches: 10,
                    page_faults: 5,
                    output_units: 100,
                    cycles: 1000,
                }],
                stomatal_states: vec![StomatalState {
                    queue_depth: 5,
                    error_rate: 0.05,
                    resource_pressure: 0.1,
                }],
            }],
        };
        let result = Analyzer::analyze(&profile);
        assert_eq!(result.functions.len(), 1);
        assert_eq!(result.functions[0].pathway.pathway, "C3");
        assert!(result.functions[0].calvin.photorespiration_ratio < 0.2);
        assert!(result.functions[0].stomatal.is_some());
    }
}
