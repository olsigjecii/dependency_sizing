use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::thread;
use std::time::{Duration, Instant};

// ==============================================================================
// ❌ VULNERABLE / OVERSIZED DEPENDENCY SIMULATION
// ==============================================================================
// This module simulates a massive library ("MegaChartPro") that does too much.
mod mega_chart_pro {
    use super::*;

    // This struct represents a heavy object with many unused features
    #[allow(dead_code)]
    pub struct Chart {
        chart_type: String,
        data: Vec<i32>,
        // Bloat: Features we don't need for a simple bar chart
        enable_3d_rendering: bool,
        enable_live_updates: bool,
        physics_engine_context: Vec<u8>, 
        gpu_buffer_cache: Vec<u8>,
    }

    impl Chart {
        pub fn new(data: Vec<i32>) -> Self {
            // SIMULATION: Heavy initialization logic
            // In a real scenario, this might be loading heavy config files, 
            // initializing thread pools, or connecting to drivers.
            thread::sleep(Duration::from_millis(500)); // Simulate slow startup

            Chart {
                chart_type: "bar".to_string(),
                data,
                enable_3d_rendering: true, // Defaulting to on, wasting resources
                enable_live_updates: true,
                physics_engine_context: vec![0; 1024 * 10], // Wasted memory
                gpu_buffer_cache: vec![0; 1024 * 10],       // Wasted memory
            }
        }

        pub fn render(&self) -> String {
            // Even the render path checks flags we don't care about
            let _3d_overhead = if self.enable_3d_rendering { " (3D Context Init)" } else { "" };
            format!("MegaChartPro Render: Bar Chart with {} items{}", self.data.len(), _3d_overhead)
        }
    }
}

// ==============================================================================
// ✅ SECURE / RIGHT-SIZED DEPENDENCY SIMULATION
// ==============================================================================
// This module simulates a lightweight library ("SimpleChartsLite").
mod simple_charts_lite {
    pub struct BarChart {
        data: Vec<i32>,
    }

    impl BarChart {
        pub fn new(data: Vec<i32>) -> Self {
            // Instant initialization. No bloat.
            BarChart { data }
        }

        pub fn render(&self) -> String {
            // Direct, simple rendering logic
            format!("SimpleChartsLite Render: Bar Chart with {} items", self.data.len())
        }
    }
}

// ==============================================================================
// HTTP HANDLERS
// ==============================================================================

#[derive(Deserialize)]
struct ChartRequest {
    data: Vec<i32>,
}

#[derive(Serialize)]
struct ChartResponse {
    output: String,
    processing_time_ms: u128,
    note: String,
}

/// ❌ Vulnerable Endpoint: Uses the oversized dependency
async fn vulnerable_handler(req: web::Json<ChartRequest>) -> impl Responder {
    let start = Instant::now();

    // The developer initializes the heavy library just for one request.
    // In Rust, if this struct isn't shared state, we take the hit every time.
    let chart = mega_chart_pro::Chart::new(req.data.clone());
    let output = chart.render();

    let duration = start.elapsed();

    HttpResponse::Ok().json(ChartResponse {
        output,
        processing_time_ms: duration.as_millis(),
        note: "WARNING: High latency detected due to oversized dependency initialization.".to_string(),
    })
}

/// ✅ Secure Endpoint: Uses the right-sized dependency
async fn secure_handler(req: web::Json<ChartRequest>) -> impl Responder {
    let start = Instant::now();

    // Lightweight, focused implementation
    let chart = simple_charts_lite::BarChart::new(req.data.clone());
    let output = chart.render();

    let duration = start.elapsed();

    HttpResponse::Ok().json(ChartResponse {
        output,
        processing_time_ms: duration.as_millis(),
        note: "Success: Efficient processing with minimal footprint.".to_string(),
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting server at http://127.0.0.1:8080");
    println!("❌ Vulnerable (Oversized): POST /vulnerable/chart");
    println!("✅ Secure (Right-sized):   POST /secure/chart");

    HttpServer::new(|| {
        App::new()
            .route("/vulnerable/chart", web::post().to(vulnerable_handler))
            .route("/secure/chart", web::post().to(secure_handler))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}