//! Comprehensive benchmarks for Lean Agentic Learning System
//!
//! Run with: cargo bench -p midstream --features lean-agentic --bench lean_agentic_bench -j 1

use criterion::{
    black_box, criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput,
};
use midstream::{
    lean_agentic::{knowledge::EntityType, LeanAgenticError},
    Action, AgentContext, AgenticLoop, Entity, FormalReasoner, KnowledgeGraph, LeanAgenticConfig,
    LeanAgenticSystem, StreamLearner,
};
use midstreamer_attractor::{AttractorAnalyzer, PhasePoint, Trajectory};
use midstreamer_neural_solver::{
    TemporalFormula as Formula, TemporalNeuralSolver, TemporalOperator, TemporalState,
};
use midstreamer_scheduler::{
    Deadline, Priority, RealtimeScheduler, SchedulerConfig, SchedulingPolicy,
};
use midstreamer_strange_loop::{MetaLevel, ModificationRule, StrangeLoop, StrangeLoopConfig};
use midstreamer_temporal_compare::{ComparisonAlgorithm, Sequence, TemporalComparator};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Runtime;

fn benchmark_formal_reasoning(c: &mut Criterion) {
    let mut group = c.benchmark_group("formal_reasoning");

    let rt = Runtime::new().unwrap();

    // Benchmark action verification
    group.bench_function("verify_action", |b| {
        b.iter(|| {
            rt.block_on(async {
                let reasoner = FormalReasoner::new();
                let action = Action {
                    action_type: "test".to_string(),
                    description: "Test action".to_string(),
                    parameters: HashMap::new(),
                    tool_calls: vec![],
                    expected_outcome: Some("success".to_string()),
                    expected_reward: 0.8,
                };
                let context = AgentContext::new("test_session".to_string());

                let proof = reasoner.verify_action(&action, &context).await.unwrap();
                assert!(!proof.is_valid(), "empty history must fail verification");
                black_box(proof)
            })
        });
    });

    // Benchmark theorem proving
    group.bench_function("prove_theorem", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut reasoner = FormalReasoner::new();
                black_box(
                    reasoner
                        .prove_theorem("Q".to_string(), vec!["P".to_string(), "P -> Q".to_string()])
                        .await
                        .unwrap(),
                )
            })
        });
    });

    group.finish();
}

fn benchmark_agentic_loop(c: &mut Criterion) {
    let mut group = c.benchmark_group("agentic_loop");

    let rt = Runtime::new().unwrap();
    let config = LeanAgenticConfig::default();

    // Benchmark planning phase
    group.bench_function("plan", |b| {
        b.iter(|| {
            rt.block_on(async {
                let agent = AgenticLoop::new(config.clone());
                let context = AgentContext::new("test_session".to_string());

                black_box(agent.plan(&context, "What is the weather?").await.unwrap())
            })
        });
    });

    // Benchmark action selection
    group.bench_function("select_and_execute", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut agent = AgenticLoop::new(config.clone());
                let context = AgentContext::new("test_session".to_string());
                let plan = agent.plan(&context, "test input").await.unwrap();
                let action = agent.select_action(&plan).await.unwrap();

                black_box(agent.execute(&action).await.unwrap())
            })
        });
    });

    // Benchmark learning update
    group.bench_function("learn", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut agent = AgenticLoop::new(config.clone());
                let context = AgentContext::new("test_session".to_string());
                let plan = agent.plan(&context, "test").await.unwrap();
                let action = agent.select_action(&plan).await.unwrap();
                let observation = agent.execute(&action).await.unwrap();
                let reward = agent.compute_reward(&observation).await.unwrap();

                let signal = midstream::LearningSignal {
                    action,
                    observation,
                    reward,
                };

                agent.learn(signal).await.unwrap();
                black_box(agent.action_count())
            })
        });
    });

    group.finish();
}

fn benchmark_knowledge_graph(c: &mut Criterion) {
    let mut group = c.benchmark_group("knowledge_graph");

    let rt = Runtime::new().unwrap();

    // Benchmark entity extraction
    group.bench_function("extract_entities", |b| {
        b.iter(|| {
            rt.block_on(async {
                let kg = KnowledgeGraph::new();
                let text = "Alice works at Google in California with Bob and Charlie";

                black_box(kg.extract_entities(text).await.unwrap())
            })
        });
    });

    // Benchmark graph updates
    group.bench_function("update_graph", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut kg = KnowledgeGraph::new();
                let entities = vec![
                    Entity {
                        id: "e1".to_string(),
                        name: "Alice".to_string(),
                        entity_type: EntityType::Person,
                        attributes: HashMap::new(),
                        confidence: 0.9,
                    },
                    Entity {
                        id: "e2".to_string(),
                        name: "Google".to_string(),
                        entity_type: EntityType::Organization,
                        attributes: HashMap::new(),
                        confidence: 0.95,
                    },
                ];

                kg.update(entities).await.unwrap();
                black_box(kg.entity_count())
            })
        });
    });

    // Benchmark relation finding
    group.bench_function("find_related", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut kg = KnowledgeGraph::new();

                // Setup
                kg.add_relation(midstream::Relation {
                    id: "r1".to_string(),
                    subject: "alice".to_string(),
                    predicate: "works_at".to_string(),
                    object: "google".to_string(),
                    confidence: 0.9,
                    source: "text".to_string(),
                });

                black_box(kg.find_related("alice", 2))
            })
        });
    });

    group.finish();
}

fn benchmark_stream_learning(c: &mut Criterion) {
    let mut group = c.benchmark_group("stream_learning");

    let rt = Runtime::new().unwrap();

    // Benchmark online learning update
    group.bench_function("online_update", |b| {
        b.iter(|| {
            rt.block_on(async {
                let mut learner = StreamLearner::new(0.01);
                let action = Action {
                    action_type: "test".to_string(),
                    description: "Test action".to_string(),
                    parameters: HashMap::new(),
                    tool_calls: vec![],
                    expected_outcome: None,
                    expected_reward: 0.5,
                };

                learner.update(&action, 1.0, "test context").await.unwrap();
                black_box(learner.iteration_count())
            })
        });
    });

    // Benchmark reward prediction
    group.bench_function("predict_reward", |b| {
        b.iter(|| {
            rt.block_on(async {
                let learner = StreamLearner::new(0.01);
                let action = Action {
                    action_type: "test".to_string(),
                    description: "Test action".to_string(),
                    parameters: HashMap::new(),
                    tool_calls: vec![],
                    expected_outcome: None,
                    expected_reward: 0.5,
                };

                black_box(learner.predict_reward(&action, "test context").await)
            })
        });
    });

    group.finish();
}

// Empty histories fail the default precondition check. Model an ongoing session.
fn session(id: String) -> AgentContext {
    let mut context = AgentContext::new(id);
    context.add_message("Start the session".into());
    context
}

fn benchmark_end_to_end(c: &mut Criterion) {
    let mut group = c.benchmark_group("verified_stream");
    group.sample_size(50);
    let rt = Runtime::new().unwrap();
    group.bench_function("reject_empty_history", |b| {
        b.iter_batched(
            || LeanAgenticSystem::new(LeanAgenticConfig::default()),
            |system| {
                let result = rt
                    .block_on(system.process_stream_chunk("test message", AgentContext::default()));
                assert!(matches!(
                    result,
                    Err(LeanAgenticError::VerificationFailed(proof)) if !proof.is_valid()
                ));
            },
            BatchSize::PerIteration,
        );
    });
    for size in [10, 50, 100, 500] {
        group.throughput(Throughput::Elements(size));
        let chunks: Vec<_> = (0..size)
            .map(|i| format!("Message {i} with some content"))
            .collect();
        group.bench_function(BenchmarkId::from_parameter(size), |b| {
            b.iter_batched(
                || {
                    (
                        LeanAgenticSystem::new(LeanAgenticConfig::default()),
                        session("bench_session".into()),
                    )
                },
                |(system, mut context)| {
                    rt.block_on(async {
                        for chunk in &chunks {
                            let result = system
                                .process_stream_chunk(chunk, context.clone())
                                .await
                                .unwrap();
                            assert!(result.verified);
                            black_box(result);
                            context.add_message(chunk.clone());
                        }
                    })
                },
                BatchSize::PerIteration,
            );
        });
    }
    group.finish();
}

fn benchmark_concurrent_sessions(c: &mut Criterion) {
    let mut group = c.benchmark_group("verified_concurrent_sessions");
    group.sample_size(20);
    let rt = Runtime::new().unwrap();
    for count in [1, 10, 50, 100] {
        group.bench_function(BenchmarkId::from_parameter(count), |b| {
            b.iter_batched(
                || {
                    let system = Arc::new(LeanAgenticSystem::new(LeanAgenticConfig::default()));
                    let contexts: Vec<_> = (0..count)
                        .map(|i| session(format!("session_{i}")))
                        .collect();
                    (system, contexts)
                },
                |(system, contexts)| {
                    rt.block_on(async {
                        let mut handles = Vec::with_capacity(contexts.len());
                        for context in contexts {
                            let sys = Arc::clone(&system);
                            handles.push(tokio::spawn(async move {
                                sys.process_stream_chunk("test message", context)
                                    .await
                                    .unwrap()
                            }));
                        }
                        for handle in handles {
                            let result = handle.await.unwrap();
                            assert!(result.verified);
                            black_box(result);
                        }
                    })
                },
                BatchSize::PerIteration,
            );
        });
    }
    group.finish();
}

fn sequence<T>(values: impl IntoIterator<Item = T>) -> Sequence<T> {
    let mut seq = Sequence::new();
    for (i, value) in values.into_iter().enumerate() {
        seq.push(value, i as u64);
    }
    seq
}

fn benchmark_temporal_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("temporal_comparison");
    for (name, algorithm, modulus) in [
        ("dtw", ComparisonAlgorithm::DTW, 3),
        ("lcs", ComparisonAlgorithm::LCS, 2),
    ] {
        for size in [10, 50, 100, 200] {
            let left = sequence(0..size);
            let right = sequence((0..size).map(|x| x + x % modulus));
            let comparator = TemporalComparator::new(1, 200);
            group.bench_function(BenchmarkId::new(name, size), |b| {
                b.iter_batched(
                    || comparator.clear_cache(),
                    |()| comparator.compare(&left, &right, algorithm).unwrap(),
                    BatchSize::PerIteration,
                );
            });
        }
    }
    group.bench_function("edit_distance", |b| {
        let comparator = TemporalComparator::new(1, 10);
        let left = sequence("kitten".chars());
        let right = sequence("sitting".chars());
        b.iter_batched(
            || comparator.clear_cache(),
            |()| {
                comparator
                    .compare(&left, &right, ComparisonAlgorithm::EditDistance)
                    .unwrap()
            },
            BatchSize::PerIteration,
        );
    });
    group.bench_function("pattern_detection", |b| {
        let comparator = TemporalComparator::default();
        let series: Vec<_> = (0..1000).map(|x| x % 10).collect();
        b.iter(|| comparator.detect_pattern(black_box(&series), &[1, 2, 3], 0.1));
    });
    let series: Vec<_> = (0..100).flat_map(|i| (0..50).map(move |x| x + i)).collect();
    let query: Vec<_> = (0..50).collect();
    let comparator = TemporalComparator::default();
    group.bench_function("dtw_window_search", |b| {
        b.iter(|| comparator.find_similar(black_box(&series), &query, 0.3));
    });
    group.bench_function("cached_dtw_window_search", |b| {
        let matches = comparator
            .find_similar_generic(&series, &query, 0.3)
            .unwrap();
        assert_eq!(matches[0].distance, 0.0);
        b.iter(|| {
            comparator
                .find_similar_generic(black_box(&series), &query, 0.3)
                .unwrap()
        });
        assert!(comparator.cache_stats().hits > 0);
    });
    group.finish();
}

fn task(i: u64) -> Action {
    Action {
        action_type: format!("task_{i}"),
        description: format!("Task {i}"),
        parameters: HashMap::new(),
        tool_calls: vec![],
        expected_outcome: None,
        expected_reward: 0.8,
    }
}

fn deadline_queue() -> RealtimeScheduler<Action> {
    RealtimeScheduler::new(SchedulerConfig {
        policy: SchedulingPolicy::EarliestDeadlineFirst,
        ..SchedulerConfig::default()
    })
}

fn benchmark_scheduler(c: &mut Criterion) {
    let mut group = c.benchmark_group("action_queue");
    group.bench_function("schedule_task", |b| {
        b.iter_batched(
            || (deadline_queue(), task(1)),
            |(queue, action)| {
                let id = queue
                    .schedule(action, Deadline::from_millis(1000), Priority::Medium)
                    .unwrap();
                (queue, id)
            },
            BatchSize::LargeInput,
        );
    });
    group.bench_function("next_task_edf", |b| {
        b.iter_batched_ref(
            || {
                let queue = deadline_queue();
                for i in (0..10).rev() {
                    queue
                        .schedule(
                            task(i),
                            Deadline::from_millis(100 + i * 10),
                            Priority::Medium,
                        )
                        .unwrap();
                }
                queue
            },
            |queue| queue.next_task().unwrap(),
            BatchSize::LargeInput,
        );
    });
    group.bench_function("next_task_priority", |b| {
        b.iter_batched_ref(
            || {
                let queue = RealtimeScheduler::default();
                for priority in [
                    Priority::Low,
                    Priority::Medium,
                    Priority::High,
                    Priority::Critical,
                ] {
                    queue
                        .schedule(task(priority as u64), Deadline::from_millis(1000), priority)
                        .unwrap();
                }
                queue
            },
            |queue| queue.next_task().unwrap(),
            BatchSize::LargeInput,
        );
    });
    for count in [10, 50, 100, 500] {
        group.bench_function(BenchmarkId::new("high_load", count), |b| {
            b.iter_batched(
                || (deadline_queue(), (0..count).map(task).collect::<Vec<_>>()),
                |(queue, tasks)| {
                    for action in tasks {
                        queue
                            .schedule(action, Deadline::from_millis(100), Priority::Medium)
                            .unwrap();
                    }
                    for _ in 0..count {
                        black_box(queue.next_task().unwrap());
                    }
                },
                BatchSize::LargeInput,
            );
        });
    }
    group.finish();
}

fn benchmark_attractor_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("attractor_analysis");
    for size in [100, 500, 1000] {
        let mut analyzer = AttractorAnalyzer::new(3, size);
        let mut x = 0.1;
        // Two extra samples yield exactly size complete three-point windows.
        let data: Vec<_> = (0..size + 2)
            .map(|_| {
                x = 3.7 * x * (1.0 - x);
                x
            })
            .collect();
        for (i, window) in data.windows(3).enumerate() {
            analyzer
                .add_point(PhasePoint::new(window.to_vec(), i as u64))
                .unwrap();
        }
        group.bench_function(BenchmarkId::new("analyze_embedded", size), |b| {
            b.iter(|| analyzer.analyze().unwrap())
        });
    }
    group.bench_function("behavior_analysis", |b| {
        let mut analyzer = AttractorAnalyzer::new(2, 200);
        for i in 0..200 {
            analyzer
                .add_point(PhasePoint::new(
                    vec![
                        0.5 + 0.3 * (i as f64 / 50.0).sin(),
                        0.7 + 0.2 * (i as f64 / 30.0).cos(),
                    ],
                    i,
                ))
                .unwrap();
        }
        b.iter(|| analyzer.get_trajectory_stats());
    });
    group.bench_function("dtw_historical_successor", |b| {
        let mut trajectory = Trajectory::new(100);
        for i in 0..100 {
            trajectory.push(PhasePoint::new(vec![(i as f64 * 0.1).sin()], i));
        }
        let samples: Vec<_> = trajectory
            .points
            .iter()
            .map(|p| (p.coordinates[0] * 5.0).round() as i32)
            .collect();
        let (history, query) = samples.split_at(97);
        let comparator = TemporalComparator::default();
        b.iter(|| {
            let matches = comparator.find_similar(&history[..history.len() - 1], query, 0.7);
            let (start, _) = matches.first().expect("historical match");
            &trajectory.points[start + query.len()]
        });
    });
    group.finish();
}

fn benchmark_temporal_neural(c: &mut Criterion) {
    let mut group = c.benchmark_group("temporal_neural");
    for (name, len, formula) in [
        ("verify_atom", 50, Formula::atom("safe")),
        (
            "verify_eventually",
            100,
            Formula::finally(Formula::atom("goal")),
        ),
        (
            "verify_globally",
            100,
            Formula::globally(Formula::atom("invariant")),
        ),
        (
            "verify_complex",
            50,
            Formula::globally(Formula::Binary {
                op: TemporalOperator::Implies,
                left: Box::new(Formula::atom("request")),
                right: Box::new(Formula::finally(Formula::atom("response"))),
            }),
        ),
        // The solver has no bounded operator. Encode the time window as a proposition.
        (
            "verify_windowed_event",
            100,
            Formula::finally(Formula::and(
                Formula::atom("in_window"),
                Formula::atom("event"),
            )),
        ),
    ] {
        let mut solver = TemporalNeuralSolver::default();
        for i in 0..len {
            let mut state = TemporalState::new(i, i * 10);
            state.set_proposition("safe", true);
            state.set_proposition("goal", i == 75);
            state.set_proposition("invariant", true);
            state.set_proposition("request", i % 10 == 0);
            state.set_proposition("response", i % 10 == 5);
            state.set_proposition("event", i == 50);
            state.set_proposition("in_window", (400..=600).contains(&state.timestamp));
            solver.add_state(state);
        }
        assert!(solver.verify(&formula).unwrap().satisfied);
        group.bench_function(name, |b| {
            b.iter(|| solver.verify(black_box(&formula)).unwrap())
        });
    }
    group.finish();
}

fn benchmark_meta_learning(c: &mut Criterion) {
    let mut group = c.benchmark_group("meta_learning");
    for level in [MetaLevel(0), MetaLevel(1), MetaLevel(2)] {
        let data = ["Test learning content".to_owned()];
        group.bench_function(BenchmarkId::new("learn_at_level", level.level()), |b| {
            b.iter_batched_ref(
                StrangeLoop::default,
                |learner| learner.learn_at_level(level, &data).unwrap(),
                BatchSize::PerIteration,
            );
        });
    }
    group.bench_function("extract_repeated_patterns", |b| {
        let data: Vec<_> = (0..20).map(|i| format!("Learning {}", i % 3)).collect();
        b.iter_batched_ref(
            StrangeLoop::default,
            |learner| {
                black_box(learner.learn_at_level(MetaLevel::base(), &data).unwrap());
                learner.get_summary()
            },
            BatchSize::PerIteration,
        );
    });
    group.bench_function("recurring_level_patterns", |b| {
        let comparator = TemporalComparator::new(1, 10);
        b.iter_batched(
            || {
                comparator.clear_cache();
                StrangeLoop::default()
            },
            |mut learner| {
                let mut levels = Vec::with_capacity(10);
                for i in 0..10 {
                    let knowledge = learner
                        .learn_at_level(MetaLevel(i % 2), &[format!("Item {i}")])
                        .unwrap();
                    levels.push(knowledge[0].level.level());
                }
                comparator.detect_recurring_patterns(&levels, 2, 4).unwrap()
            },
            BatchSize::PerIteration,
        );
    });
    group.bench_function("apply_checked_rule", |b| {
        b.iter_batched(
            || {
                let learner = StrangeLoop::new(StrangeLoopConfig {
                    enable_self_modification: true,
                    ..Default::default()
                });
                (
                    learner,
                    ModificationRule::new("adapt", "repeated_pattern", "update"),
                )
            },
            |(mut learner, rule)| {
                learner.apply_modification(rule).unwrap();
                learner
            },
            BatchSize::PerIteration,
        );
    });
    group.bench_function("learn_ascending_descending", |b| {
        let data = ["level transition".to_owned()];
        b.iter_batched_ref(
            || {
                StrangeLoop::new(StrangeLoopConfig {
                    max_meta_depth: 5,
                    ..Default::default()
                })
            },
            |learner| {
                for i in (1..=5).chain((0..5).rev()) {
                    black_box(learner.learn_at_level(MetaLevel(i), &data).unwrap());
                }
                learner.get_summary()
            },
            BatchSize::PerIteration,
        );
    });
    group.finish();
}

criterion_group!(
    benches,
    benchmark_formal_reasoning,
    benchmark_agentic_loop,
    benchmark_knowledge_graph,
    benchmark_stream_learning,
    benchmark_end_to_end,
    benchmark_concurrent_sessions,
    benchmark_temporal_comparison,
    benchmark_scheduler,
    benchmark_attractor_analysis,
    benchmark_temporal_neural,
    benchmark_meta_learning,
);

criterion_main!(benches);
