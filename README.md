# Dependency Sizing in Rust 🦀

In the Rust ecosystem, where "crates" are incredibly easy to add, it is tempting to pull in massive libraries for simple tasks. While the Rust compiler is good at removing dead code, oversized dependencies still introduce significant risks:

1. **Supply Chain Risk:** More transitive dependencies mean more strangers' code running on your machine (often via `build.rs`).
2. **Compile Times:** "Bloated" crates increase build times for your entire team and CI/CD pipelines.
3. **Attack Surface:** Unused features in complex crates may contain vulnerabilities that scanners flag, forcing you to patch code you don't even use.

Conversely, **undersized** dependencies (the "left-pad" problem) can be abandoned, leaving you to maintain critical infrastructure code yourself.

Let's look at how "Stanley" deals with this in a Rust `actix-web` environment.

### The Scenario: The Charting Microservice

Stanley is building a microservice to render simple bar charts for order statistics.

- **The Oversized Approach:** He initially reaches for `MegaChartPro` (a hypothetical massive crate). It supports 3D rendering, live WebSocket updates, and GPU acceleration—none of which he needs.
- **The Right-Sized Approach:** After realizing the performance and maintenance hit, he switches to `SimpleChartsLite`, which simply generates the necessary SVG XML.

---

### Step 1: The Project Setup

We will build a runnable `actix-web` application. Since `MegaChartPro` and `SimpleChartsLite` are fictional, we will mock them as modules within our application to simulate their behavior (initialization time, memory footprint, and complexity).

**File:** `Cargo.toml`

```toml
[package]
name = "dependency_sizing"
version = "0.1.0"
edition = "2021"

[dependencies]
actix-web = "4"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1", features = ["full"] }

```

**File:** `src/main.rs`

```rust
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

```

---

### Deep Dive: The Rust Context

In the code above, we simulated the issue using `thread::sleep` and memory allocation, but let's translate this to real-world Rust concepts.

#### 1. The "Bloat" Problem

When Stanley used `MegaChartPro` (the mocked vulnerable module), he incurred a 500ms penalty every time a request came in. In the real world, oversized Rust dependencies affect you differently:

- **Compile Time:** A crate like `aws-sdk` or `actix-web` is huge. If you only need to make a simple HTTP GET request, pulling in `reqwest` (which pulls in `tokio`, `hyper`, `openssl`, etc.) might be "oversized" if a smaller synchronous client or std-lib solution would suffice for a CLI tool.
- **Binary Size:** While Rust uses **Dead Code Elimination**, it isn't perfect. Logic involving dynamic dispatch or large generic instantiations can stick around in the binary, swelling its size.

#### 2. The Supply Chain Security Risk

The lesson mentions that oversized libraries increase the "attack surface". In Rust, this is critical.

- Every dependency you add to `Cargo.toml` is a potential entry point for malicious code.
- If `MegaChartPro` depends on 50 other crates, you are now trusting 50 other maintainers.
- If a vulnerability is found in `MegaChartPro`'s "3D rendering" submodule (which you don't use), security scanners like `cargo-audit` will still flag your project as vulnerable, forcing you to scramble for updates.

#### 3. Undersized Dependencies

The "left-pad" incident mentioned in the lesson applies to Rust too. Relying on a "micro-crate" (e.g., a crate just to check if a number is even) creates a trivial dependency that can break your build if the author yanks it from crates.io or abandons it.

### Mitigation Strategies in Rust

How do we fix this?

1. **Evaluate before you `cargo add`:**

- Check the number of dependencies a crate pulls in. Use [lib.rs](https://lib.rs) which provides a "heavy/light" weight metric for crates.
- 2. **Use Feature Flags:**

- Many heavy Rust crates allow you to toggle features.
- _Example:_ `serde = { version = "1.0", default-features = false, features = ["derive"] }`. This disables compiled features you don't need, reducing code and risk.

2. **Audit Regularly:**

- Run `cargo tree` to visualize your dependency graph.
- Run `cargo audit` to check for security advisories in your entire tree.

---

### README: Running the Demonstration

Here is the summary and instructions for the provided lesson.

#### **Lesson: Under/Oversized Dependencies in Rust**

**Summary**
This lesson demonstrates the performance impact and security implications of choosing dependencies that are poorly sized for your project's needs. We compare a simulated "Oversized" charting library against a "Right-sized" implementation within an `actix-web` microservice.

**Setup Instructions**

1. **Initialize the Project:**

```bash
cargo new dependency_sizing
cd dependency_sizing

```

2. **Add Dependencies:**
   Replace the contents of `Cargo.toml` with the TOML provided in the lesson above.
3. **Add Code:**
   Replace the contents of `src/main.rs` with the Rust code provided above.
4. **Run the Server:**

```bash
cargo run

```

**Vulnerability Demonstration (Oversized)**
The `/vulnerable/chart` endpoint simulates using a massive library (`MegaChartPro`) that initializes unnecessary features (3D rendering, physics engines) for a simple task.

1. Open a new terminal.
2. Send a request to the vulnerable endpoint:

```bash
curl -X POST -H "Content-Type: application/json" \
  -d '{"data": [10, 20, 30]}' \
  http://127.0.0.1:8080/vulnerable/chart

```

3. **Observation:** Notice the `processing_time_ms` in the JSON response is around 500ms+. This latency represents the overhead of initializing the bloated dependency.

**Mitigation Demonstration (Right-Sized)**
The `/secure/chart` endpoint uses `SimpleChartsLite`, a purpose-built implementation with no extra baggage.

1. Send a request to the secure endpoint:

```bash
curl -X POST -H "Content-Type: application/json" \
  -d '{"data": [10, 20, 30]}' \
  http://127.0.0.1:8080/secure/chart

```

2. **Observation:** The `processing_time_ms` will be near 0ms. The output is achieved efficiently, reducing the attack surface and resource consumption.

**Next Step:**
Would you like me to show you how to use `cargo tree` to inspect the dependency graph of a real project to spot oversized dependencies?
