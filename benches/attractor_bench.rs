//! Phase-space workloads using the published analyzer and trajectory types.
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use midstreamer_attractor::{AttractorAnalyzer, PhasePoint, Trajectory};
use nalgebra::{DMatrix, Vector3};

fn generate_lorenz_attractor(n: usize) -> Vec<(f64, f64, f64)> {
    let dt = 0.01;
    let sigma = 10.0;
    let rho = 28.0;
    let beta = 8.0 / 3.0;

    let mut points = Vec::with_capacity(n);
    let (mut x, mut y, mut z) = (1.0, 1.0, 1.0);

    for _ in 0..n {
        let dx = sigma * (y - x);
        let dy = x * (rho - z) - y;
        let dz = x * y - beta * z;

        x += dx * dt;
        y += dy * dt;
        z += dz * dt;

        points.push((x, y, z));
    }

    points
}

fn generate_rossler_attractor(n: usize) -> Vec<(f64, f64, f64)> {
    let dt = 0.01;
    let a = 0.2;
    let b = 0.2;
    let c = 5.7;

    let mut points = Vec::with_capacity(n);
    let (mut x, mut y, mut z) = (1.0, 1.0, 1.0);

    for _ in 0..n {
        let dx = -y - z;
        let dy = x + a * y;
        let dz = b + z * (x - c);

        x += dx * dt;
        y += dy * dt;
        z += dz * dt;

        points.push((x, y, z));
    }

    points
}

fn generate_henon_map(n: usize) -> Vec<(f64, f64)> {
    let a = 1.4;
    let b = 0.3;

    let mut points = Vec::with_capacity(n);
    let (mut x, mut y) = (0.1, 0.1);

    for _ in 0..n {
        let x_new = 1.0 - a * x * x + y;
        let y_new = b * x;

        points.push((x, y));
        x = x_new;
        y = y_new;
    }

    points
}

fn generate_time_series(n: usize, pattern: &str) -> Vec<f64> {
    match pattern {
        "sine" => (0..n).map(|i| (i as f64 * 0.1).sin()).collect(),
        "chaotic" => {
            let lorenz = generate_lorenz_attractor(n);
            lorenz.iter().map(|(x, _, _)| *x).collect()
        }
        "random" => (0..n)
            .map(|i| ((i as f64 * 7919.0).sin() * 10000.0) % 100.0)
            .collect(),
        "periodic" => (0..n)
            .map(|i| (i as f64 * 0.1).sin() + 0.5 * (i as f64 * 0.3).sin())
            .collect(),
        _ => vec![0.0; n],
    }
}

// Feed complete delay windows to the canonical trajectory, without padding.
fn embed(data: &[f64], dimension: usize, delay: usize) -> Trajectory {
    let width = 1 + (dimension - 1) * delay;
    let mut trajectory = Trajectory::new(data.len());
    for (i, window) in data.windows(width).enumerate() {
        let coordinates = window.iter().step_by(delay).copied().collect();
        trajectory.push(PhasePoint::new(coordinates, i as u64));
    }
    trajectory
}

fn trajectory_3d(points: Vec<(f64, f64, f64)>) -> Trajectory {
    let mut trajectory = Trajectory::new(points.len());
    for (i, (x, y, z)) in points.into_iter().enumerate() {
        trajectory.push(PhasePoint::new(vec![x, y, z], i as u64));
    }
    trajectory
}

fn analyzer(trajectory: Trajectory) -> AttractorAnalyzer {
    let mut analyzer = AttractorAnalyzer::new(trajectory.points[0].dimension(), trajectory.len());
    for point in trajectory.points {
        analyzer.add_point(point).unwrap();
    }
    analyzer
}

fn bench_phase_space_embedding(c: &mut Criterion) {
    let mut group = c.benchmark_group("phase_space_embedding");
    for size in [100, 500, 1000, 5000] {
        group.throughput(Throughput::Elements(size as u64));
        let data = generate_time_series(size, "chaotic");
        for dim in [2, 3, 5] {
            group.bench_function(BenchmarkId::new(format!("dim{dim}"), size), |b| {
                b.iter(|| embed(black_box(&data), dim, 1));
            });
        }
    }
    group.finish();
}

fn bench_embedding_delays(c: &mut Criterion) {
    let mut group = c.benchmark_group("embedding_delays");
    let data = generate_time_series(1000, "chaotic");
    for delay in [1, 5, 10, 20, 50] {
        group.bench_function(BenchmarkId::new("delay", delay), |b| {
            b.iter(|| embed(black_box(&data), 3, delay));
        });
    }
    group.finish();
}

fn bench_lyapunov_calculation(c: &mut Criterion) {
    let mut group = c.benchmark_group("analysis_max_lyapunov");
    let rossler = generate_rossler_attractor(1000)
        .into_iter()
        .map(|p| p.0)
        .collect();
    let mut measure = |id: BenchmarkId, data: Vec<f64>| {
        let model = analyzer(embed(&data, 3, 10));
        group.bench_function(id, |b| {
            b.iter(|| model.analyze().unwrap().max_lyapunov_exponent().unwrap());
        });
    };
    measure(
        BenchmarkId::from_parameter("lorenz"),
        generate_time_series(1000, "chaotic"),
    );
    measure(BenchmarkId::from_parameter("rossler"), rossler);
    measure(
        BenchmarkId::from_parameter("periodic"),
        generate_time_series(1000, "periodic"),
    );
    for n in [500, 1000, 2000, 5000] {
        measure(
            BenchmarkId::new("size", n),
            generate_time_series(n, "chaotic"),
        );
    }
    group.finish();
}

fn bench_attractor_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("attractor_detection");
    let mut measure = |id: BenchmarkId, points| {
        let model = analyzer(trajectory_3d(points));
        group.bench_function(id, |b| b.iter(|| model.analyze().unwrap().attractor_type));
    };
    measure(
        BenchmarkId::from_parameter("lorenz_detection"),
        generate_lorenz_attractor(1000),
    );
    measure(
        BenchmarkId::from_parameter("rossler_detection"),
        generate_rossler_attractor(1000),
    );
    for n in [100, 500, 1000, 2000] {
        measure(BenchmarkId::new("size", n), generate_lorenz_attractor(n));
    }
    group.finish();
}

fn bench_trajectory_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("trajectory_analysis");
    let data = generate_time_series(1000, "chaotic");
    group.bench_function("reconstruction", |b| {
        b.iter(|| embed(black_box(&data), 3, 10))
    });

    group.bench_function("length_velocity_and_analysis", |b| {
        let model = analyzer(trajectory_3d(generate_lorenz_attractor(1000)));
        b.iter(|| model.get_trajectory_stats());
    });
    group.bench_function("last_point_10_neighbors", |b| {
        let mut trajectory = trajectory_3d(generate_lorenz_attractor(1000));
        let (last, earlier) = trajectory.points.make_contiguous().split_last().unwrap();
        let target = Vector3::from_column_slice(&last.coordinates);
        b.iter(|| {
            let mut distances: Vec<_> = earlier
                .iter()
                .map(|point| {
                    let v = Vector3::from_column_slice(&point.coordinates);
                    ((v - target).norm_squared(), point.timestamp)
                })
                .collect();
            distances.select_nth_unstable_by(10, |a, b| a.0.total_cmp(&b.0));
            distances.truncate(10);
            distances
        });
    });
    group.finish();
}

// The analyzer reports configured dimension. Measure numerical rank of the
// centered point cloud separately using nalgebra, never label it correlation dimension.
fn spatial_rank(trajectory: &Trajectory) -> usize {
    let mut points = DMatrix::from_fn(trajectory.len(), 3, |i, j| {
        trajectory.points[i].coordinates[j]
    });
    let center = points.row_mean();
    for mut row in points.row_iter_mut() {
        row -= &center;
    }
    points.rank(1e-8)
}

fn bench_dimension_estimation(c: &mut Criterion) {
    let mut group = c.benchmark_group("trajectory_svd_rank");
    let mut measure = |id: BenchmarkId, points, expected| {
        let trajectory = trajectory_3d(points);
        assert_eq!(spatial_rank(&trajectory), expected);
        group.bench_function(id, |b| b.iter(|| spatial_rank(black_box(&trajectory))));
    };
    measure(
        BenchmarkId::from_parameter("lorenz"),
        generate_lorenz_attractor(1000),
        3,
    );
    let henon = generate_henon_map(1000)
        .into_iter()
        .map(|(x, y)| (x, y, 0.0))
        .collect();
    measure(BenchmarkId::from_parameter("henon"), henon, 2);
    for n in [500, 1000, 2000] {
        measure(BenchmarkId::new("size", n), generate_lorenz_attractor(n), 3);
    }
    group.finish();
}

fn bench_chaos_detection(c: &mut Criterion) {
    let mut group = c.benchmark_group("analyzer_chaos_classification");
    for (name, pattern) in [
        ("chaotic_lorenz", "chaotic"),
        ("periodic", "periodic"),
        ("random", "random"),
    ] {
        let model = analyzer(embed(&generate_time_series(1000, pattern), 3, 10));
        group.bench_function(name, |b| b.iter(|| model.analyze().unwrap().is_chaotic()));
    }
    group.finish();
}

fn bench_complete_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("complete_analysis");
    group.bench_function("embed_rank_analyze", |b| {
        let data = generate_time_series(1000, "chaotic");
        b.iter(|| {
            let trajectory = embed(black_box(&data), 3, 10);
            let rank = spatial_rank(&trajectory);
            let info = analyzer(trajectory).analyze().unwrap();
            (info, rank)
        });
    });
    group.finish();
}

criterion_group! {
    name = embedding_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(10))
        .warm_up_time(std::time::Duration::from_secs(3));
    targets = bench_phase_space_embedding, bench_embedding_delays
}

criterion_group! {
    name = lyapunov_benches;
    config = Criterion::default()
        .sample_size(50)
        .measurement_time(std::time::Duration::from_secs(15));
    targets = bench_lyapunov_calculation
}

criterion_group! {
    name = detection_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(10));
    targets = bench_attractor_detection
}

criterion_group! {
    name = trajectory_benches;
    config = Criterion::default()
        .sample_size(100);
    targets = bench_trajectory_analysis
}

criterion_group! {
    name = dimension_benches;
    config = Criterion::default()
        .sample_size(50)
        .measurement_time(std::time::Duration::from_secs(12));
    targets = bench_dimension_estimation
}

criterion_group! {
    name = chaos_benches;
    config = Criterion::default()
        .sample_size(50);
    targets = bench_chaos_detection
}

criterion_group! {
    name = pipeline_benches;
    config = Criterion::default()
        .sample_size(30)
        .measurement_time(std::time::Duration::from_secs(15));
    targets = bench_complete_analysis
}

criterion_main!(
    embedding_benches,
    lyapunov_benches,
    detection_benches,
    trajectory_benches,
    dimension_benches,
    chaos_benches,
    pipeline_benches
);
