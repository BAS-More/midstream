//! Scheduling and execution through the workspace priority queue.
use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};
use midstreamer_scheduler::{Deadline, Priority, RealtimeScheduler};
use std::thread;
use std::time::Duration;

type Scheduler = RealtimeScheduler<u64>;
const PRIORITIES: [Priority; 4] = [
    Priority::Critical,
    Priority::High,
    Priority::Medium,
    Priority::Low,
];

fn enqueue(queue: &Scheduler, id: u64, priority: Priority) -> u64 {
    queue
        .schedule(black_box(id), Deadline::from_millis(1000), priority)
        .expect("bounded queue")
}

fn execute(queue: &Scheduler, iterations: u64) {
    let task = queue.next_task().expect("scheduled task");
    queue.execute_task(task, |id| {
        let mut sum = id.wrapping_mul(2);
        for i in 0..iterations {
            sum = sum.wrapping_add(black_box(i));
        }
        black_box(sum);
    });
}

fn run_batch(queue: &Scheduler, size: u64, iterations: u64) {
    for id in 0..size {
        enqueue(queue, id, Priority::Medium);
    }
    for _ in 0..size {
        execute(queue, iterations);
    }
}

fn bench_schedule_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("enqueue");
    group.throughput(Throughput::Elements(1));
    group.bench_function("single_task", |b| {
        b.iter_batched_ref(
            Scheduler::default,
            |q| enqueue(q, 1, Priority::Medium),
            BatchSize::SmallInput,
        );
    });
    for size in [10, 50, 100, 500] {
        group.throughput(Throughput::Elements(size));
        group.bench_function(BenchmarkId::new("batch", size), |b| {
            b.iter_batched_ref(
                Scheduler::default,
                |q| {
                    for id in 0..size {
                        black_box(enqueue(q, id, Priority::Medium));
                    }
                },
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

fn bench_schedule_with_priorities(c: &mut Criterion) {
    let mut group = c.benchmark_group("enqueue_priority");
    for (name, priority) in ["critical", "high", "medium", "low"]
        .into_iter()
        .zip(PRIORITIES)
    {
        group.bench_function(name, |b| {
            b.iter_batched_ref(
                Scheduler::default,
                |q| enqueue(q, 1, priority),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn bench_execution_latency(c: &mut Criterion) {
    let mut group = c.benchmark_group("enqueue_and_execute");
    for (name, iterations) in [
        ("minimal_work", 0),
        ("light_compute", 100),
        ("medium_compute", 1000),
        ("heavy_compute", 10000),
    ] {
        group.bench_function(name, |b| {
            let queue = Scheduler::default();
            b.iter(|| {
                enqueue(&queue, 1, Priority::Medium);
                execute(&queue, iterations);
            });
        });
    }
    group.finish();
}

fn bench_execution_throughput(c: &mut Criterion) {
    let mut group = c.benchmark_group("execution_throughput");
    for size in [10, 50, 100, 500, 1000] {
        group.throughput(Throughput::Elements(size));
        group.bench_function(BenchmarkId::new("tasks", size), |b| {
            b.iter(|| run_batch(&Scheduler::default(), size, 0));
        });
    }
    group.finish();
}

fn bench_priority_queue_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("priority_queue");
    let fill = |queue: &Scheduler| {
        for id in 0..100 {
            enqueue(queue, id, PRIORITIES[id as usize % 4]);
        }
    };
    group.bench_function("push_100", |b| {
        b.iter_batched_ref(Scheduler::default, |q| fill(q), BatchSize::LargeInput);
    });
    group.bench_function("pop_operations", |b| {
        b.iter(|| {
            let queue = Scheduler::default();
            fill(&queue);
            for _ in 0..100 {
                execute(&queue, 0);
            }
        });
    });
    group.bench_function("mixed_100", |b| {
        b.iter_batched_ref(
            Scheduler::default,
            |q| {
                for id in 0..100 {
                    if id % 3 == 2 {
                        execute(q, 0);
                    } else {
                        enqueue(q, id, PRIORITIES[id as usize % 4]);
                    }
                }
            },
            BatchSize::LargeInput,
        );
    });
    group.finish();
}

fn bench_statistics_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("statistics");
    let history = |size| {
        let queue = Scheduler::default();
        run_batch(&queue, size, 100);
        assert_eq!(queue.stats().completed_tasks, size);
        queue
    };
    group.bench_function("stats_collection", |b| {
        let queue = history(100);
        b.iter(|| queue.stats());
    });
    for size in [10, 50, 100, 500, 1000] {
        group.bench_function(BenchmarkId::new("history", size), |b| {
            let queue = history(size);
            b.iter(|| queue.stats());
        });
    }
    group.finish();
}

fn produce(queue: &Scheduler, threads: u64, count: u64, yield_each: bool) {
    thread::scope(|scope| {
        for worker in 0..threads {
            scope.spawn(move || {
                for i in 0..count {
                    enqueue(queue, worker * count + i, Priority::Medium);
                    if yield_each {
                        thread::yield_now();
                    }
                }
            });
        }
    });
    assert_eq!(queue.queue_size() as u64, threads * count);
}

fn bench_multithreaded_scheduling(c: &mut Criterion) {
    let mut group = c.benchmark_group("shared_scheduler");
    for threads in [1, 2, 4, 8] {
        group.bench_function(BenchmarkId::new("threads", threads), |b| {
            b.iter(|| {
                let queue = Scheduler::default();
                produce(&queue, threads, 100, false);
                for _ in 0..threads * 100 {
                    execute(&queue, 100);
                }
            });
        });
    }
    group.finish();
}

fn bench_contention_scenarios(c: &mut Criterion) {
    let mut group = c.benchmark_group("shared_contention");
    for (name, threads, count, yield_each) in [
        ("high_contention", 8, 50, true),
        ("low_contention", 2, 200, false),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| produce(&Scheduler::default(), threads, count, yield_each));
        });
    }
    group.finish();
}

criterion_group! {
    name = overhead_benches;
    config = Criterion::default()
        .sample_size(1000)
        .measurement_time(Duration::from_secs(10))
        .warm_up_time(Duration::from_secs(3));
    targets = bench_schedule_overhead, bench_schedule_with_priorities
}

criterion_group! {
    name = latency_benches;
    config = Criterion::default()
        .sample_size(200)
        .measurement_time(Duration::from_secs(10));
    targets = bench_execution_latency, bench_execution_throughput
}

criterion_group! {
    name = queue_benches;
    config = Criterion::default()
        .sample_size(500)
        .measurement_time(Duration::from_secs(8));
    targets = bench_priority_queue_operations
}

criterion_group! {
    name = stats_benches;
    config = Criterion::default()
        .sample_size(500);
    targets = bench_statistics_overhead
}

criterion_group! {
    name = threading_benches;
    config = Criterion::default()
        .sample_size(50)
        .measurement_time(Duration::from_secs(15));
    targets = bench_multithreaded_scheduling, bench_contention_scenarios
}

criterion_main!(
    overhead_benches,
    latency_benches,
    queue_benches,
    stats_benches,
    threading_benches
);
