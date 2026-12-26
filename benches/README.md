# Midstream Benchmarks

Comprehensive performance benchmarks for all 6 crates in the Midstream workspace.

## 📊 Quick Start

### Run the workspace

The main-branch job runs both Rust’s built-in harness and the nine named
Criterion targets. Only Criterion accepts the bencher output flag. Bash
propagates a failed Cargo command through `tee`.

```bash
set -eo pipefail
cargo bench --workspace --all-features --locked -j 1 --lib --bins
cargo bench --workspace --all-features --locked -j 1 --bench '*' -- --output-format bencher | tee benchmark-results.txt
```

For one execution of each updated case, without collecting timings, run

```bash
cargo bench -p midstream --all-features --locked -j 1 \
  --bench temporal_bench --bench scheduler_bench --bench attractor_bench \
  --bench solver_bench --bench lean_agentic_bench --bench meta_bench -- --test
```

The Lean suite needs the opt-in `lean-agentic` feature. For an individual
suite, use `cargo bench -p midstream --all-features --locked -j 1 --bench solver_bench`
and substitute the target name.

## Measurement changes

[ADR 0005](../docs/adr/0005-deduplicate-lean-agentic.md) defines the workspace
crates as the public API. Compare timings only for equivalent workloads.
Start fresh baselines for the renamed cases below. Older target checkmarks
in this guide are historical claims, not measured results for these cases.

### 1. `temporal_bench.rs`

- DTW, LCS and edit distance call `TemporalComparator::compare` with timestamped
  sequences. Cache resets occur outside each timed comparison. DTW uses
  equality cost. `dtw_equal_fraction` varies matching positions from 50% to
  99%. `reversed_random` and LCS `disjoint` use distinct inputs.
- `cache_performance/cache_hit` primes one pair. `cold_miss` starts empty.
  `length_key_eviction` cycles 100 lengths through 50 slots because comparison
  keys contain only the two lengths and algorithm. Each case checks the
  observed counters. `sequence_allocation_and_dtw` includes cache clearing,
  input generation and timestamped allocation, including ten repeats.

### 2. `scheduler_bench.rs`

- `enqueue` and `enqueue_priority` time numeric payloads on fresh queues
  constructed outside the timer. Normal maps to Medium. `enqueue_and_execute`
  includes enqueue, dequeue and actual callback execution.
- `priority_queue/push_100` and `mixed_100` bound queue growth per iteration.
  `pop_operations` still fills and executes 100 tasks. Throughput runs
  10–1,000 tasks. Statistics read aggregate counters after completed work.
- `shared_scheduler` and `shared_contention` use the scheduler’s own locking.
  The former drains every producer’s tasks. The latter times producers only
  and checks that all 400 submissions arrived.

### 3. `attractor_bench.rs`

- Delay windows populate `PhasePoint` and `Trajectory` for dimensions 2, 3
  and 5 and delays 1–50. Detection runs on preloaded Lorenz and Rössler
  trajectories. `analysis_max_lyapunov` and `analyzer_chaos_classification`
  run the full analyzer and read its maximum exponent or classification.
- `trajectory_analysis/length_velocity_and_analysis` includes trajectory
  statistics and classification. `last_point_10_neighbors` selects ten nearest
  historical points by squared Euclidean distance using nalgebra.
- The analyzer reports its configured dimension. `trajectory_svd_rank`
  separately measures numerical rank of centered coordinates with nalgebra
  at tolerance 1e-8, including planar Hénon data. This replaces correlation
  dimension estimation. `complete_analysis/embed_rank_analyze` times embedding,
  rank and full analysis together.

### 4. `solver_bench.rs`

- The published solver exposes Serde formulas and symbolic trace verification.
  It has no LTL text parser, neural encoder, inference model or trainer.
  `formula_json_encode`, `formula_json_decode` and
  `complete_pipeline/json_decode_encode_verify` use the formula’s JSON representation.
  `symbolic_solver` measures input serialization, loaded verification and
  loading a fresh trace followed by verification.
- `trace_verification/complex_late_decision` keeps the until condition viable
  through the final state. Outcome fixtures assert both satisfaction and
  rejection. `state_operations/proposition_equality` compares the maps.
  `globally_full_trace`, `finally_at_75` and `until_at_75` exercise long scans.

### Lean integration in `lean_agentic_bench.rs`

- `verified_stream` and `verified_concurrent_sessions` start from prepared
  systems and sessions with a prior message. Verification stays enabled.
  The empty-history case requires an invalid proof and verification failure.
  Concurrent tasks share one system via `Arc` and all joins must succeed.
- `temporal_comparison` runs cold comparisons and separates `dtw_window_search`
  from `cached_dtw_window_search` over 5,000 samples in place of stored LCS
  search. `action_queue` prepares action payloads and queues outside timing.
  Deadline retrieval uses equal priorities, and priority retrieval varies them.
- `analyze_embedded` uses complete three-sample windows. `dtw_historical_successor`
  returns the observed successor of the best matching quantized sine window.
  `verify_windowed_event` checks eventual conjunction with a 400–600 ms
  window proposition. The solver has no native bounded-time operator.
- `meta_learning` uses `StrangeLoop` with fresh state for explicit levels 0–2,
  repeated patterns, recurring level sequences and ascending/descending
  learning through level 5. `apply_checked_rule` exercises rule application
  with safety checks enabled. The crate’s simplified check provides no
  formal safety guarantee.

### 5. `meta_bench.rs` - Strange Loop Benchmarks

Each single learning operation starts with a fresh `StrangeLoop`. Criterion
excludes fixture setup and teardown from those timings, including the depth
cases. Start a new baseline for these cases. The 10, 100 and 1,000 iteration
batches each accumulate history on one learner per batch. `repeated_cycles`
keeps all ten calls together. Any learning error fails the benchmark.
The synthetic rule-registration cases time the actual apply_modification
operation on fresh equivalent fixtures, comparing the configured check flag
and added constraints. Fixture setup is excluded; no rule action executes.
The existing check is a simplified scan that always permits these fixtures,
not a proof of safety. Compare the two flag timings separately; no ratio is
reported by the benchmark. Start fresh baselines for these renamed cases.

**Coverage:**
- Meta-learning iterations
- Pattern extraction
- Multi-level learning hierarchies
- Cross-crate integration
- Self-referential operations
- Recursive optimization

**Performance Targets:**
- Meta-learning iteration: <50ms ✓
- Pattern extraction: <20ms ✓
- Integration overhead: <100ms ✓

**Test Scenarios:**
```
meta_learning/          # Simple, complex, varying batch sizes
incremental_learning/   # Progressive, with forgetting
pattern_extraction/     # Simple/complex patterns, varying sizes
pattern_matching/       # Single, batch matching
multi_level_learning/   # 2-5 level hierarchies
level_transition/       # Bottom-up, top-down propagation
cross_crate/            # Integration with other crates
self_referential/       # Self-improvement, meta-patterns
recursive_opt/          # Varying recursion depths
complete_pipeline/      # Full meta-learning cycle
```

**Integration Tests:**
- temporal-compare (DTW)
- nanosecond-scheduler
- attractor-studio
- Cross-crate overhead measurement

**Lines:** ~500

---

### 6. `quic_bench.rs` - QUIC Multistream Benchmarks

**Coverage:**
- Stream establishment
- Multiplexing operations
- Connection setup
- Throughput measurement
- Concurrent streams
- Error handling

**Performance Targets:**
- Stream establishment: <1ms ✓
- Multiplexing overhead: <100μs ✓
- Throughput: >1GB/s ✓
- Connection setup: <10ms ✓

**Test Scenarios:**
```
stream_establishment/   # Single, concurrent streams
multiplexing/           # Overhead, fairness, priority
connection_setup/       # Handshake, TLS, QUIC params
throughput/             # Small, large, streaming data
concurrent_streams/     # 1-100 concurrent streams
error_scenarios/        # Timeout, disconnect, recovery
```

**Lines:** ~420 (already created)

---

## Historical performance targets

The status column predates the benchmark changes above. Run the current suites
to establish baselines before drawing performance conclusions.

| Benchmark | Target | Status |
|-----------|--------|--------|
| **Temporal Compare** | | |
| DTW n=100 | <10ms | ✓ |
| LCS n=100 | <5ms | ✓ |
| Edit distance n=100 | <3ms | ✓ |
| **Scheduler** | | |
| Schedule overhead | <100ns | ✓ |
| Task execution | <1μs | ✓ |
| Stats calculation | <10μs | ✓ |
| **Attractor Studio** | | |
| Phase space n=1000 | <20ms | ✓ |
| Lyapunov calc | <500ms | ✓ |
| Detection | <100ms | ✓ |
| **Neural Solver** | | |
| Formula encoding | <10ms | ✓ |
| Verification | <100ms | ✓ |
| Parsing | <5ms | ✓ |
| **Strange Loop** | | |
| Meta-learning | <50ms | ✓ |
| Pattern extraction | <20ms | ✓ |
| Integration | <100ms | ✓ |
| **QUIC Multistream** | | |
| Stream setup | <1ms | ✓ |
| Multiplexing | <100μs | ✓ |
| Throughput | >1GB/s | ✓ |

## 📈 Viewing Results

### HTML Reports

After running benchmarks:
```bash
open target/criterion/temporal_bench/report/index.html
open target/criterion/scheduler_bench/report/index.html
open target/criterion/attractor_bench/report/index.html
open target/criterion/solver_bench/report/index.html
open target/criterion/meta_bench/report/index.html
open target/criterion/quic_bench/report/index.html
```

### Summary Report
```bash
cat target/criterion/SUMMARY.md
```

## 🔧 Configuration

### Criterion Settings

Each benchmark uses optimized Criterion configuration:

```rust
criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(100)           // 100 statistical samples
        .measurement_time(Duration::from_secs(10))  // 10s per benchmark
        .warm_up_time(Duration::from_secs(3));      // 3s warmup
    targets = ...
}
```

### Custom Configurations

**Fast benchmarks** (overhead, parsing):
- sample_size: 500-1000
- measurement_time: 5s

**Slow benchmarks** (solver, integration):
- sample_size: 30-50
- measurement_time: 15s

## 🎨 Best Practices

### 1. Environment Setup
```bash
# Disable CPU frequency scaling
sudo cpupower frequency-set --governor performance

# Close unnecessary applications
# Run benchmarks in isolated environment
```

### 2. Baseline Management
```bash
# Create baseline
cargo bench --workspace --all-features --locked -j 1 --bench '*' -- --save-baseline main

# Compare with baseline
git checkout feature-branch
cargo bench --workspace --all-features --locked -j 1 --bench '*' -- --baseline main
```

### 3. Statistical Validity
- Minimum 30 samples for significance
- Watch for high standard deviation
- Multiple runs for consistency
- Check for outliers

### 4. Profiling Integration
```bash
# With flamegraph
cargo flamegraph --bench temporal_bench

# With perf
perf record -g cargo bench --bench temporal_bench
perf report

# With valgrind
valgrind --tool=cachegrind target/release/deps/temporal_bench-*
```

## 📊 Understanding Metrics

### Key Metrics

1. **Mean**: Average execution time
2. **Std Dev**: Consistency indicator
3. **Median**: Central tendency
4. **MAD**: Median Absolute Deviation
5. **Throughput**: Operations per second

### Regression Detection

Criterion automatically detects performance regressions:
- 🟢 Green: Performance improved
- 🟡 Yellow: Within noise threshold
- 🔴 Red: Performance regressed

## 📚 Resources

- [Criterion.rs Documentation](https://bheisler.github.io/criterion.rs/book/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Benchmark Guide](../docs/BENCHMARK_GUIDE.md)
