# Photosynth

Botanical performance profiling via photosynthesis physiology. A Rust web application that models software functions as leaves, CPU cycles as photons, and classifies computational strategies using plant metabolic pathways (C3, C4, CAM).

## Overview

Photosynth applies plant photosynthesis physiology to software performance profiling:

- **Functions = leaves**: Each function is a leaf in the computational canopy.
- **CPU cycles = photons**: Energy input to the system.
- **C3/C4/CAM pathways**: Classifies functions by their call-pattern physiology.
- **Calvin cycle fixation efficiency**: Measures how effectively a function converts inputs to outputs.
- **Stomatal backpressure**: Models I/O gate backpressure using stomatal conductance dynamics.
- **Chlorophyll fluorescence (NPQ)**: Detects defensive overhead and stress via non-photochemical quenching analogs.

## Installation

```bash
cargo install --path .
```

## Usage

Start the web server:

```bash
cargo run --release
```

The server listens on `http://0.0.0.0:3000`.

### Endpoints

- `GET /` — Info page with API documentation
- `GET /health` — Health check
- `POST /analyze` — Submit a performance profile and receive botanical analysis

### Example

```bash
curl -X POST http://localhost:3000/analyze \
  -H "Content-Type: application/json" \
  -d '{
    "functions": [
      {
        "func_id": "process_request",
        "calls": [
          {"raw_input_size": 100, "prep_time": 0.1, "core_time": 5.0, "gap_ms": 50.0}
        ],
        "calvin_runs": [
          {"input_signature": "ok", "fixation": 1.0, "reduction": 3.0, "regeneration": 1.0, "wasted": 0.2, "output_size": 100}
        ],
        "fluorescence_samples": [
          {"user_time": 9.0, "sys_time": 1.0, "ctx_switches": 5, "page_faults": 2, "output_units": 100, "cycles": 1000}
        ],
        "stomatal_states": [
          {"queue_depth": 5, "error_rate": 0.01, "resource_pressure": 0.1}
        ]
      }
    ]
  }'
```

## Testing

Run all tests:

```bash
cargo test
```

## Architecture

- `src/lib.rs` — Core botanical analysis algorithms and data structures
- `src/main.rs` — Axum web server with HTTP endpoints
- `tests/cli.rs` — Integration tests covering full workflows
