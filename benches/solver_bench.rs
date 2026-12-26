//! Canonical formula serialization, trace ingestion and symbolic verification.
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use midstreamer_neural_solver::{
    TemporalFormula as Formula, TemporalNeuralSolver as Solver, TemporalOperator,
    TemporalState as State, TemporalTrace as Trace, VerificationStrictness,
};

fn implies(left: Formula, right: Formula) -> Formula {
    Formula::Binary {
        op: TemporalOperator::Implies,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn response(request: &str, grant: &str) -> Formula {
    Formula::globally(implies(
        Formula::atom(request),
        Formula::finally(Formula::atom(grant)),
    ))
}

fn complex() -> Formula {
    Formula::globally(implies(
        Formula::and(Formula::atom("a"), Formula::atom("b")),
        Formula::next(Formula::until(Formula::atom("c"), Formula::atom("d"))),
    ))
}

fn nested(depth: usize) -> Formula {
    (0..depth).fold(Formula::atom("p"), |f, _| {
        Formula::globally(Formula::finally(f))
    })
}

fn formulas() -> [(&'static str, Formula); 4] {
    [
        ("simple", response("a", "b")),
        ("complex", complex()),
        ("safety", response("request", "grant")),
        (
            "liveness",
            Formula::globally(Formula::finally(Formula::atom("ready"))),
        ),
    ]
}

fn bench_formula_encoding(c: &mut Criterion) {
    let mut group = c.benchmark_group("formula_json_encode");
    for (name, formula) in formulas() {
        group.bench_function(name, |b| {
            b.iter(|| serde_json::to_vec(black_box(&formula)).unwrap())
        });
    }
    for depth in [1, 3, 5, 10] {
        let formula = nested(depth);
        group.bench_function(BenchmarkId::new("nested", depth), |b| {
            b.iter(|| serde_json::to_vec(black_box(&formula)).unwrap());
        });
    }
    group.finish();
}

fn bench_formula_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("formula_json_decode");
    let more = [
        ("nested", nested(3)),
        (
            "boolean",
            Formula::or(
                Formula::and(Formula::atom("a"), Formula::atom("b")),
                Formula::and(Formula::atom("c"), Formula::atom("d")),
            ),
        ),
        (
            "temporal",
            (0..4).fold(Formula::atom("p"), |f, _| Formula::next(f)),
        ),
    ];
    for (name, formula) in formulas().into_iter().chain(more) {
        let encoded = serde_json::to_vec(&formula).unwrap();
        group.bench_function(name, |b| {
            b.iter(|| serde_json::from_slice::<Formula>(black_box(&encoded)).unwrap());
        });
    }
    group.finish();
}

fn trace(len: usize, populate: impl Fn(&mut State, usize)) -> Trace {
    let mut trace = Trace::new(len);
    for i in 0..len {
        let mut state = State::new(i as u64, i as u64);
        populate(&mut state, i);
        trace.push(state);
    }
    trace
}

fn simple_trace(len: usize) -> Trace {
    trace(len, |state, i| {
        state.set_proposition("a", i % 3 == 0);
        state.set_proposition("b", i % 5 == 0);
    })
}

fn complex_trace(len: usize) -> Trace {
    trace(len, |state, i| {
        state.set_proposition("a", i % 2 == 0);
        state.set_proposition("b", i % 3 == 0);
        // Keep c true until the next d so G checks the full trace.
        state.set_proposition("c", i % 7 != 0);
        state.set_proposition("d", i % 7 == 0 || i + 1 == len);
    })
}

fn requests(granted: bool) -> Trace {
    trace(100, |state, i| {
        state.set_proposition("request", i % 10 == 0);
        state.set_proposition("grant", granted && matches!(i % 10, 1 | 2));
        state.set_proposition("ready", true);
    })
}

fn solver(trace: Trace) -> Solver {
    let mut solver = Solver::new(trace.len(), 1000, VerificationStrictness::High);
    for state in trace.states {
        solver.add_state(state);
    }
    solver
}

fn bench_trace_verification(c: &mut Criterion) {
    let mut group = c.benchmark_group("trace_verification");
    for len in [10, 50, 100, 500, 1000] {
        group.throughput(Throughput::Elements(len as u64));
        let model = solver(simple_trace(len));
        let formula = response("a", "b");
        group.bench_function(BenchmarkId::new("simple", len), |b| {
            b.iter(|| model.verify(black_box(&formula)).unwrap());
        });
    }
    for len in [10, 50, 100, 500] {
        group.throughput(Throughput::Elements(len as u64));
        let model = solver(complex_trace(len));
        let formula = complex();
        group.bench_function(BenchmarkId::new("complex_late_decision", len), |b| {
            b.iter(|| model.verify(black_box(&formula)).unwrap());
        });
    }
    group.finish();
}

fn bench_verification_outcomes(c: &mut Criterion) {
    let mut group = c.benchmark_group("verification_outcomes");
    let formula = response("request", "grant");
    for (name, granted) in [("satisfying", true), ("violating_early", false)] {
        let model = solver(requests(granted));
        assert_eq!(model.verify(&formula).unwrap().satisfied, granted);
        group.bench_function(name, |b| {
            b.iter(|| model.verify(black_box(&formula)).unwrap())
        });
    }
    group.finish();
}

fn bench_state_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("state_operations");
    let create = || {
        let mut state = State::new(0, 0);
        state.set_proposition("a", true);
        state.set_proposition("b", false);
        state.set_proposition("c", true);
        state
    };
    group.bench_function("creation", |b| b.iter(create));
    let state = create();
    group.bench_function("checking", |b| {
        b.iter(|| {
            state.get_proposition("a") && !state.get_proposition("b") && state.get_proposition("c")
        });
    });
    let other = create();
    group.bench_function("proposition_equality", |b| {
        b.iter(|| black_box(&state.propositions) == black_box(&other.propositions));
    });
    for len in [10, 50, 100, 500] {
        group.bench_function(BenchmarkId::new("trace_ops", len), |b| {
            b.iter(|| trace(len, |state, i| state.set_proposition("var", i % 2 == 0)));
        });
    }
    group.finish();
}

fn bench_solver_workloads(c: &mut Criterion) {
    let mut group = c.benchmark_group("symbolic_solver");
    let formula = response("a", "b");
    let trace = simple_trace(100);
    group.bench_function("encode_inputs_json", |b| {
        b.iter(|| serde_json::to_vec(black_box(&(&formula, &trace))).unwrap());
    });
    let model = solver(trace.clone());
    group.bench_function("verify_loaded", |b| {
        b.iter(|| model.verify(black_box(&formula)).unwrap())
    });
    group.bench_function("load_trace_and_verify", |b| {
        b.iter_batched(
            || trace.clone(),
            |input| solver(input).verify(&formula).unwrap(),
            criterion::BatchSize::LargeInput,
        );
    });
    group.finish();
}

fn bench_temporal_operators(c: &mut Criterion) {
    let mut group = c.benchmark_group("temporal_operators");
    let model = solver(trace(100, |state, i| {
        state.set_proposition("a", true);
        state.set_proposition("d", i == 75);
    }));
    for (name, formula) in [
        ("next", Formula::next(Formula::atom("a"))),
        ("globally_full_trace", Formula::globally(Formula::atom("a"))),
        ("finally_at_75", Formula::finally(Formula::atom("d"))),
        (
            "until_at_75",
            Formula::until(Formula::atom("a"), Formula::atom("d")),
        ),
    ] {
        assert!(model.verify(&formula).unwrap().satisfied);
        group.bench_function(name, |b| {
            b.iter(|| model.verify(black_box(&formula)).unwrap())
        });
    }
    group.finish();
}

fn bench_complete_pipeline(c: &mut Criterion) {
    let mut group = c.benchmark_group("complete_pipeline");
    let input = serde_json::to_vec(&response("request", "grant")).unwrap();
    let model = solver(requests(true));
    group.bench_function("json_decode_encode_verify", |b| {
        b.iter(|| {
            let formula: Formula = serde_json::from_slice(black_box(&input)).unwrap();
            let encoded = serde_json::to_vec(&formula).unwrap();
            (encoded, model.verify(&formula).unwrap())
        });
    });
    group.finish();
}

criterion_group! {
    name = encoding_benches;
    config = Criterion::default()
        .sample_size(200)
        .measurement_time(std::time::Duration::from_secs(8))
        .warm_up_time(std::time::Duration::from_secs(3));
    targets = bench_formula_encoding
}

criterion_group! {
    name = parsing_benches;
    config = Criterion::default()
        .sample_size(500)
        .measurement_time(std::time::Duration::from_secs(5));
    targets = bench_formula_parsing
}

criterion_group! {
    name = verification_benches;
    config = Criterion::default()
        .sample_size(100)
        .measurement_time(std::time::Duration::from_secs(12));
    targets = bench_trace_verification, bench_verification_outcomes
}

criterion_group! {
    name = state_benches;
    config = Criterion::default()
        .sample_size(500);
    targets = bench_state_operations
}

criterion_group! {
    name = solver_benches;
    config = Criterion::default()
        .sample_size(50)
        .measurement_time(std::time::Duration::from_secs(10));
    targets = bench_solver_workloads
}

criterion_group! {
    name = operator_benches;
    config = Criterion::default()
        .sample_size(200);
    targets = bench_temporal_operators
}

criterion_group! {
    name = pipeline_benches;
    config = Criterion::default()
        .sample_size(100);
    targets = bench_complete_pipeline
}

criterion_main!(
    encoding_benches,
    parsing_benches,
    verification_benches,
    state_benches,
    solver_benches,
    operator_benches,
    pipeline_benches
);
