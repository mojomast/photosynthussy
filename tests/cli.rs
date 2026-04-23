use photosynth::{
    Analyzer, CalvinProfiler, CalvinRun, FluorescenceProfiler, FluorescenceSample,
    FunctionCall, FunctionLeaf, PathwayClassifier, PerformanceProfile, StomatalModel,
    StomatalState,
};

// Integration test 1: Full C4 pathway workflow
#[test]
fn test_c4_workflow() {
    let calls: Vec<FunctionCall> = (0..15)
        .map(|_| FunctionCall {
            raw_input_size: 200,
            prep_time: 6.0,
            core_time: 1.5,
            gap_ms: 40.0,
        })
        .collect();

    let result = PathwayClassifier::classify("batch_processor", &calls);
    assert_eq!(result.pathway, "C4");
    assert!(result.diagnosis.contains("C4"));
}

// Integration test 2: Full CAM pathway workflow
#[test]
fn test_cam_workflow() {
    let mut calls: Vec<FunctionCall> = Vec::new();
    for i in 0..15 {
        calls.push(FunctionCall {
            raw_input_size: 100,
            prep_time: 0.2,
            core_time: 2.0,
            gap_ms: if i < 7 { 1200.0 } else { 10.0 },
        });
    }

    let result = PathwayClassifier::classify("deferred_writer", &calls);
    assert_eq!(result.pathway, "CAM");
    assert!(result.diagnosis.contains("CAM"));
}

// Integration test 3: Full Calvin cycle severe photorespiration workflow
#[test]
fn test_severe_photorespiration_workflow() {
    let runs = vec![
        CalvinRun {
            input_signature: "bad_input".to_string(),
            fixation: 1.0,
            reduction: 1.0,
            regeneration: 1.0,
            wasted: 20.0,
            output_size: 10,
        },
        CalvinRun {
            input_signature: "bad_input".to_string(),
            fixation: 1.0,
            reduction: 1.0,
            regeneration: 1.0,
            wasted: 20.0,
            output_size: 10,
        },
    ];

    let result = CalvinProfiler::diagnose("ru_bis_co", &runs);
    assert!(result.photorespiration_ratio > 0.5);
    assert!(result.diagnosis.contains("SEVERE"));
}

// Integration test 4: Stomatal backpressure under stress
#[test]
fn test_stomatal_backpressure_workflow() {
    let states: Vec<StomatalState> = (0..50)
        .map(|_| StomatalState {
            queue_depth: 200,
            error_rate: 0.8,
            resource_pressure: 0.9,
        })
        .collect();

    let result = StomatalModel::analyze_states("io_gate", &states, 100.0);
    assert!(result.gs < 20.0);
    assert!(result.advice.contains("CLOSURE"));
}

// Integration test 5: Fluorescence stress detection
#[test]
fn test_fluorescence_stress_workflow() {
    let samples = vec![
        FluorescenceSample {
            user_time: 1.0,
            sys_time: 9.0,
            ctx_switches: 500,
            page_faults: 500,
            output_units: 1,
            cycles: 10000,
        },
        FluorescenceSample {
            user_time: 1.0,
            sys_time: 9.0,
            ctx_switches: 500,
            page_faults: 500,
            output_units: 1,
            cycles: 10000,
        },
    ];

    let result = FluorescenceProfiler::diagnose("stressed_func", &samples);
    assert!(result.qp < 0.5);
    assert!(result.npq > 100.0);
    assert!(result.diagnosis.contains("PHOTOSYSTEM STRESS"));
}

// Integration test 6: Full end-to-end analysis
#[test]
fn test_end_to_end_analysis() {
    let profile = PerformanceProfile {
        functions: vec![
            FunctionLeaf {
                func_id: "handler_a".to_string(),
                calls: (0..12)
                    .map(|_| FunctionCall {
                        raw_input_size: 100,
                        prep_time: 0.1,
                        core_time: 5.0,
                        gap_ms: 50.0,
                    })
                    .collect(),
                calvin_runs: vec![
                    CalvinRun {
                        input_signature: "ok".to_string(),
                        fixation: 1.0,
                        reduction: 3.0,
                        regeneration: 1.0,
                        wasted: 0.2,
                        output_size: 100,
                    },
                ],
                fluorescence_samples: vec![
                    FluorescenceSample {
                        user_time: 9.0,
                        sys_time: 1.0,
                        ctx_switches: 5,
                        page_faults: 2,
                        output_units: 100,
                        cycles: 1000,
                    },
                ],
                stomatal_states: vec![
                    StomatalState {
                        queue_depth: 5,
                        error_rate: 0.01,
                        resource_pressure: 0.1,
                    },
                ],
            },
            FunctionLeaf {
                func_id: "handler_b".to_string(),
                calls: (0..12)
                    .map(|_| FunctionCall {
                        raw_input_size: 100,
                        prep_time: 5.0,
                        core_time: 1.0,
                        gap_ms: 40.0,
                    })
                    .collect(),
                calvin_runs: vec![
                    CalvinRun {
                        input_signature: "ok".to_string(),
                        fixation: 1.0,
                        reduction: 2.0,
                        regeneration: 1.0,
                        wasted: 0.1,
                        output_size: 100,
                    },
                ],
                fluorescence_samples: vec![
                    FluorescenceSample {
                        user_time: 8.0,
                        sys_time: 2.0,
                        ctx_switches: 10,
                        page_faults: 5,
                        output_units: 100,
                        cycles: 2000,
                    },
                ],
                stomatal_states: vec![
                    StomatalState {
                        queue_depth: 20,
                        error_rate: 0.0,
                        resource_pressure: 0.2,
                    },
                ],
            },
        ],
    };

    let result = Analyzer::analyze(&profile);
    assert_eq!(result.functions.len(), 2);
    assert_eq!(result.functions[0].pathway.pathway, "C3");
    assert_eq!(result.functions[1].pathway.pathway, "C4");
    assert!(result.overall_diagnosis.contains("C3"));
}
