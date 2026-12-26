//! Comprehensive benchmarks for temporal-compare crate
//!
//! Benchmarks cover:
//! - DTW (Dynamic Time Warping) performance across various sequence lengths
//! - LCS (Longest Common Subsequence) performance
//! - Edit distance calculations
//! - Cache hit/miss scenarios
//! - Memory allocation patterns
//!
//! Performance targets:
//! - DTW n=100: <10ms
//! - LCS n=100: <5ms
//! - Edit distance n=100: <3ms

use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, Bencher, BenchmarkId, Criterion,
    Throughput,
};
use midstreamer_temporal_compare::{ComparisonAlgorithm, Sequence, TemporalComparator};

fn sequence<T>(values: impl IntoIterator<Item = T>) -> Sequence<T> {
    let mut seq = Sequence::new();
    for (i, value) in values.into_iter().enumerate() {
        seq.push(value, i as u64);
    }
    seq
}

fn compare<T: Clone + PartialEq + std::fmt::Debug + serde::Serialize>(
    b: &mut Bencher,
    left: &[T],
    right: &[T],
    algorithm: ComparisonAlgorithm,
) {
    let left = sequence(left.iter().cloned());
    let right = sequence(right.iter().cloned());
    let comparator = TemporalComparator::new(1, left.len().max(right.len()));
    // PerIteration keeps every reset outside the timer and before its own comparison.
    b.iter_batched(
        || comparator.clear_cache(),
        |()| {
            comparator
                .compare(black_box(&left), black_box(&right), algorithm)
                .unwrap()
        },
        BatchSize::PerIteration,
    );
}

fn generate_sequence(len: usize, pattern: &str) -> Vec<f64> {
    match pattern {
        "linear" => (0..len).map(|i| i as f64).collect(),
        "sine" => (0..len).map(|i| (i as f64 * 0.1).sin()).collect(),
        "random" => (0..len).map(|i| (i as f64 * 7919.0) % 100.0).collect(),
        "stepped" => (0..len).map(|i| (i / 10) as f64).collect(),
        _ => vec![0.0; len],
    }
}

fn generate_similar_sequence(base: &[f64], similarity: f64) -> Vec<f64> {
    // DTW charges for unequal elements, regardless of the size of the difference.
    let matches = (base.len() as f64 * similarity).round() as usize;
    base.iter()
        .enumerate()
        .map(|(i, &x)| {
            if i * 31 % base.len() < matches {
                x
            } else {
                x + 0.25
            }
        })
        .collect()
}

fn generate_string_sequence(len: usize, alphabet_size: usize) -> Vec<char> {
    (0..len)
        .map(|i| {
            let idx = (i * 7919) % alphabet_size;
            (b'a' + idx as u8) as char
        })
        .collect()
}

// ============================================================================
// DTW Benchmarks
// ============================================================================

fn bench_dtw_various_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("dtw_performance");

    for size in [10, 50, 100, 500, 1000].iter() {
        group.throughput(Throughput::Elements(*size as u64));

        // Linear sequences
        group.bench_with_input(BenchmarkId::new("linear", size), size, |b, &size| {
            let seq1 = generate_sequence(size, "linear");
            let seq2 = generate_similar_sequence(&seq1, 0.9);
            compare(b, &seq1, &seq2, ComparisonAlgorithm::DTW);
        });

        // Sine wave sequences
        group.bench_with_input(BenchmarkId::new("sine", size), size, |b, &size| {
            let seq1 = generate_sequence(size, "sine");
            let seq2 = generate_similar_sequence(&seq1, 0.9);
            compare(b, &seq1, &seq2, ComparisonAlgorithm::DTW);
        });

        // Reversed pseudo-random sequence
        group.bench_with_input(
            BenchmarkId::new("reversed_random", size),
            size,
            |b, &size| {
                let seq1 = generate_sequence(size, "random");
                let mut seq2 = seq1.clone();
                seq2.reverse();
                compare(b, &seq1, &seq2, ComparisonAlgorithm::DTW);
            },
        );
    }

    group.finish();
}

fn bench_dtw_similarity_variations(c: &mut Criterion) {
    let mut group = c.benchmark_group("dtw_equal_fraction");

    let base_seq = generate_sequence(100, "sine");

    for similarity in [0.5, 0.7, 0.9, 0.95, 0.99].iter() {
        group.bench_with_input(
            BenchmarkId::new("similarity", (similarity * 100.0) as u32),
            similarity,
            |b, &sim| {
                let seq2 = generate_similar_sequence(&base_seq, sim);
                compare(b, &base_seq, &seq2, ComparisonAlgorithm::DTW);
            },
        );
    }

    group.finish();
}

// ============================================================================
// LCS Benchmarks
// ============================================================================

fn bench_lcs_various_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("lcs_performance");

    for size in [10, 50, 100, 500, 1000].iter() {
        group.throughput(Throughput::Elements(*size as u64));

        group.bench_with_input(BenchmarkId::new("identical", size), size, |b, &size| {
            let seq = generate_string_sequence(size, 26);
            compare(b, &seq, &seq, ComparisonAlgorithm::LCS);
        });

        group.bench_with_input(BenchmarkId::new("similar", size), size, |b, &size| {
            let seq1 = generate_string_sequence(size, 26);
            let seq2 = generate_string_sequence(size + 10, 26);
            compare(b, &seq1, &seq2, ComparisonAlgorithm::LCS);
        });

        group.bench_with_input(BenchmarkId::new("disjoint", size), size, |b, &size| {
            let seq1 = generate_string_sequence(size, 4);
            let seq2: Vec<_> = seq1.iter().map(char::to_ascii_uppercase).collect();
            compare(b, &seq1, &seq2, ComparisonAlgorithm::LCS);
        });
    }

    group.finish();
}

// ============================================================================
// Edit Distance Benchmarks
// ============================================================================

fn bench_edit_distance_various_sizes(c: &mut Criterion) {
    let mut group = c.benchmark_group("edit_distance_performance");

    for size in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*size as u64));

        group.bench_with_input(
            BenchmarkId::new("small_alphabet", size),
            size,
            |b, &size| {
                let seq1 = generate_string_sequence(size, 4);
                let seq2 = generate_string_sequence(size + 5, 4);
                compare(b, &seq1, &seq2, ComparisonAlgorithm::EditDistance);
            },
        );

        group.bench_with_input(
            BenchmarkId::new("large_alphabet", size),
            size,
            |b, &size| {
                let seq1 = generate_string_sequence(size, 26);
                let seq2 = generate_string_sequence(size + 5, 26);
                compare(b, &seq1, &seq2, ComparisonAlgorithm::EditDistance);
            },
        );
    }

    group.finish();
}

fn bench_edit_distance_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("edit_distance_operations");

    let base = generate_string_sequence(100, 26);

    // Insertion heavy
    group.bench_function("insertions", |b| {
        let mut modified = base.clone();
        for i in (0..20).rev() {
            modified.insert(i * 5, 'X');
        }
        compare(b, &base, &modified, ComparisonAlgorithm::EditDistance);
    });

    // Deletion heavy
    group.bench_function("deletions", |b| {
        let mut modified = base.clone();
        for _ in 0..20 {
            if !modified.is_empty() {
                modified.remove(modified.len() / 2);
            }
        }
        compare(b, &base, &modified, ComparisonAlgorithm::EditDistance);
    });

    // Substitution heavy
    group.bench_function("substitutions", |b| {
        let mut modified = base.clone();
        for i in (0..20).map(|x| x * 5) {
            if i < modified.len() {
                modified[i] = 'Z';
            }
        }
        compare(b, &base, &modified, ComparisonAlgorithm::EditDistance);
    });

    group.finish();
}

// ============================================================================
// Cache Benchmarks
// ============================================================================

fn bench_cache_scenarios(c: &mut Criterion) {
    let mut group = c.benchmark_group("cache_performance");

    let base = generate_sequence(100, "sine");
    let left = sequence(base.clone());
    let right = sequence(generate_similar_sequence(&base, 0.9));
    group.bench_function("cache_hit", |b| {
        let cache = TemporalComparator::new(1000, 100);
        cache
            .compare(&left, &right, ComparisonAlgorithm::DTW)
            .unwrap();
        b.iter(|| {
            cache
                .compare(
                    black_box(&left),
                    black_box(&right),
                    ComparisonAlgorithm::DTW,
                )
                .unwrap()
        });
        let stats = cache.cache_stats();
        assert!(stats.hits > 0 && stats.misses == 1);
    });
    group.bench_function("cold_miss", |b| {
        let cache = TemporalComparator::new(10, 100);
        b.iter_batched(
            || cache.clear_cache(),
            |()| {
                cache
                    .compare(&left, &right, ComparisonAlgorithm::DTW)
                    .unwrap()
            },
            BatchSize::PerIteration,
        );
        let stats = cache.cache_stats();
        assert_eq!((stats.hits, stats.misses), (0, 1));
    });
    group.bench_function("length_key_eviction", |b| {
        // Keys depend on lengths and algorithm only. Prime a full 50-entry LRU.
        let cache = TemporalComparator::new(50, 150);
        let inputs: Vec<_> = (51..=150)
            .map(|n| sequence(generate_sequence(n, "sine")))
            .collect();
        for input in &inputs[..50] {
            cache
                .compare(&left, input, ComparisonAlgorithm::DTW)
                .unwrap();
        }
        let mut i = 50;
        b.iter(|| {
            let result = cache
                .compare(&left, &inputs[i], ComparisonAlgorithm::DTW)
                .unwrap();
            i = (i + 1) % inputs.len();
            result
        });
        let stats = cache.cache_stats();
        assert_eq!((stats.hits, stats.size), (0, 50));
        assert!(stats.misses > 50);
    });
    group.finish();
}

fn bench_memory_patterns(c: &mut Criterion) {
    let mut group = c.benchmark_group("sequence_allocation_and_dtw");
    for (name, n, repeats) in [
        ("small_sequences", 10, 1),
        ("large_sequences", 1000, 1),
        ("repeated_allocations", 100, 10),
    ] {
        group.bench_function(name, |b| {
            let comparator = TemporalComparator::new(1, n);
            b.iter(|| {
                for _ in 0..repeats {
                    comparator.clear_cache();
                    let left = sequence(generate_sequence(n, "sine"));
                    let right = sequence(generate_sequence(n, "linear"));
                    black_box(
                        comparator
                            .compare(&left, &right, ComparisonAlgorithm::DTW)
                            .unwrap(),
                    );
                }
            });
        });
    }
    group.finish();
}

criterion_group! {
    name = dtw_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(10))
        .warm_up_time(std::time::Duration::from_secs(3));
    targets = bench_dtw_various_sizes, bench_dtw_similarity_variations
}

criterion_group! {
    name = lcs_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(10));
    targets = bench_lcs_various_sizes
}

criterion_group! {
    name = edit_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(10));
    targets = bench_edit_distance_various_sizes, bench_edit_distance_operations
}

criterion_group! {
    name = cache_benches;
    config = Criterion::default()
        .sample_size(200)
        .measurement_time(std::time::Duration::from_secs(5));
    targets = bench_cache_scenarios
}

criterion_group! {
    name = memory_benches;
    config = Criterion::default()
        .sample_size(100);
    targets = bench_memory_patterns
}

criterion_main!(
    dtw_benches,
    lcs_benches,
    edit_benches,
    cache_benches,
    memory_benches
);
