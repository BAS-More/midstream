window.BENCHMARK_DATA = {
  "lastUpdate": 1798318458731,
  "repoUrl": "https://github.com/BAS-More/midstream",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "146357256+Avi-Bendetsky@users.noreply.github.com",
            "name": "Avi-Bendetsky",
            "username": "Avi-Bendetsky"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d26bc536a3f0dbe041b594b37f48e96278f44aae",
          "message": "Merge pull request #37 from BAS-More/dot/fix-all-feature-bench-20261227\n\nfix(ci): restore all-feature benchmarks and bound meta-learning",
          "timestamp": "2026-12-27T06:20:52+11:00",
          "tree_id": "48a22e59cd8e65e913360e54f595998a1012eb4e",
          "url": "https://github.com/BAS-More/midstream/commit/d26bc536a3f0dbe041b594b37f48e96278f44aae"
        },
        "date": 1798318457512,
        "tool": "cargo",
        "benches": [
          {
            "name": "phase_space_embedding/dim2/100",
            "value": 4208,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim3/100",
            "value": 4448,
            "range": "± 92",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim5/100",
            "value": 4491,
            "range": "± 116",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim2/500",
            "value": 22729,
            "range": "± 375",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim3/500",
            "value": 23395,
            "range": "± 430",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim5/500",
            "value": 22691,
            "range": "± 381",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim2/1000",
            "value": 44890,
            "range": "± 524",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim3/1000",
            "value": 44883,
            "range": "± 389",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim5/1000",
            "value": 44953,
            "range": "± 375",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim2/5000",
            "value": 227239,
            "range": "± 2889",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim3/5000",
            "value": 225799,
            "range": "± 3488",
            "unit": "ns/iter"
          },
          {
            "name": "phase_space_embedding/dim5/5000",
            "value": 229776,
            "range": "± 2067",
            "unit": "ns/iter"
          },
          {
            "name": "embedding_delays/delay/1",
            "value": 45334,
            "range": "± 504",
            "unit": "ns/iter"
          },
          {
            "name": "embedding_delays/delay/5",
            "value": 44951,
            "range": "± 860",
            "unit": "ns/iter"
          },
          {
            "name": "embedding_delays/delay/10",
            "value": 44255,
            "range": "± 531",
            "unit": "ns/iter"
          },
          {
            "name": "embedding_delays/delay/20",
            "value": 43849,
            "range": "± 662",
            "unit": "ns/iter"
          },
          {
            "name": "embedding_delays/delay/50",
            "value": 40405,
            "range": "± 594",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/lorenz",
            "value": 18221,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/rossler",
            "value": 18071,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/periodic",
            "value": 18146,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/size/500",
            "value": 8988,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/size/1000",
            "value": 18394,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/size/2000",
            "value": 36810,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "analysis_max_lyapunov/size/5000",
            "value": 94612,
            "range": "± 628",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/lorenz_detection",
            "value": 18849,
            "range": "± 92",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/rossler_detection",
            "value": 18356,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/size/100",
            "value": 1870,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/size/500",
            "value": 9466,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/size/1000",
            "value": 18958,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_detection/size/2000",
            "value": 37590,
            "range": "± 211",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_analysis/reconstruction",
            "value": 44853,
            "range": "± 550",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_analysis/length_velocity_and_analysis",
            "value": 24554,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_analysis/last_point_10_neighbors",
            "value": 5720,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_svd_rank/lorenz",
            "value": 21181,
            "range": "± 117",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_svd_rank/henon",
            "value": 18863,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_svd_rank/size/500",
            "value": 11056,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_svd_rank/size/1000",
            "value": 21270,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "trajectory_svd_rank/size/2000",
            "value": 42512,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "analyzer_chaos_classification/chaotic_lorenz",
            "value": 18185,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "analyzer_chaos_classification/periodic",
            "value": 18049,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "analyzer_chaos_classification/random",
            "value": 18240,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "complete_analysis/embed_rank_analyze",
            "value": 93732,
            "range": "± 464",
            "unit": "ns/iter"
          },
          {
            "name": "formal_reasoning/verify_action",
            "value": 1970,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "formal_reasoning/prove_theorem",
            "value": 845,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "agentic_loop/plan",
            "value": 1314,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "agentic_loop/select_and_execute",
            "value": 1299,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "agentic_loop/learn",
            "value": 1332,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_graph/extract_entities",
            "value": 786,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_graph/update_graph",
            "value": 270,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_graph/find_related",
            "value": 281,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "stream_learning/online_update",
            "value": 1737,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "stream_learning/predict_reward",
            "value": 436,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "verified_stream/reject_empty_history",
            "value": 3312,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "verified_stream/10",
            "value": 70432,
            "range": "± 623",
            "unit": "ns/iter"
          },
          {
            "name": "verified_stream/50",
            "value": 444337,
            "range": "± 1854",
            "unit": "ns/iter"
          },
          {
            "name": "verified_stream/100",
            "value": 1068630,
            "range": "± 4074",
            "unit": "ns/iter"
          },
          {
            "name": "verified_stream/500",
            "value": 12502047,
            "range": "± 114898",
            "unit": "ns/iter"
          },
          {
            "name": "verified_concurrent_sessions/1",
            "value": 38516,
            "range": "± 914",
            "unit": "ns/iter"
          },
          {
            "name": "verified_concurrent_sessions/10",
            "value": 149309,
            "range": "± 979",
            "unit": "ns/iter"
          },
          {
            "name": "verified_concurrent_sessions/50",
            "value": 534703,
            "range": "± 7325",
            "unit": "ns/iter"
          },
          {
            "name": "verified_concurrent_sessions/100",
            "value": 1017201,
            "range": "± 18536",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/dtw/10",
            "value": 855,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/dtw/50",
            "value": 14194,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/dtw/100",
            "value": 53794,
            "range": "± 209",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/dtw/200",
            "value": 207991,
            "range": "± 1441",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/lcs/10",
            "value": 563,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/lcs/50",
            "value": 6751,
            "range": "± 141",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/lcs/100",
            "value": 21180,
            "range": "± 173",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/lcs/200",
            "value": 80141,
            "range": "± 897",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/edit_distance",
            "value": 458,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/pattern_detection",
            "value": 153321,
            "range": "± 1812",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/dtw_window_search",
            "value": 70753679,
            "range": "± 430121",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_comparison/cached_dtw_window_search",
            "value": 343,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/schedule_task",
            "value": 156,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/next_task_edf",
            "value": 90,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/next_task_priority",
            "value": 79,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/high_load/10",
            "value": 2532,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/high_load/50",
            "value": 12560,
            "range": "± 319",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/high_load/100",
            "value": 25603,
            "range": "± 763",
            "unit": "ns/iter"
          },
          {
            "name": "action_queue/high_load/500",
            "value": 129999,
            "range": "± 482",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/analyze_embedded/100",
            "value": 1807,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/analyze_embedded/500",
            "value": 9346,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/analyze_embedded/1000",
            "value": 18409,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/behavior_analysis",
            "value": 3726,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/dtw_historical_successor",
            "value": 15969,
            "range": "± 309",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_neural/verify_atom",
            "value": 110,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_neural/verify_eventually",
            "value": 2420,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_neural/verify_globally",
            "value": 3760,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_neural/verify_complex",
            "value": 3284,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_neural/verify_windowed_event",
            "value": 2615,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/learn_at_level/0",
            "value": 748,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/learn_at_level/1",
            "value": 576,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/learn_at_level/2",
            "value": 419,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/extract_repeated_patterns",
            "value": 3073,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/recurring_level_patterns",
            "value": 26937,
            "range": "± 1164",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/apply_checked_rule",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning/learn_ascending_descending",
            "value": 6483,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_simple/simple_patterns/100",
            "value": 9080,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_simple/simple_patterns/500",
            "value": 19320,
            "range": "± 260",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_simple/simple_patterns/1000",
            "value": 31621,
            "range": "± 670",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_simple/simple_patterns/2000",
            "value": 56767,
            "range": "± 1456",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_simple/simple_patterns/5000",
            "value": 131625,
            "range": "± 2938",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_complexity/complexity/simple",
            "value": 31721,
            "range": "± 745",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_complexity/complexity/medium",
            "value": 165806,
            "range": "± 2984",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_complexity/complexity/complex",
            "value": 178406,
            "range": "± 2849",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_complexity/complexity/random",
            "value": 229408,
            "range": "± 2991",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_edge_cases/all_identical",
            "value": 7290,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_edge_cases/all_unique",
            "value": 229334,
            "range": "± 3230",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction_edge_cases/large_strings",
            "value": 216462,
            "range": "± 1843",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth/depth/1",
            "value": 6171,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth/depth/3",
            "value": 9451,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth/depth/5",
            "value": 12527,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth/depth/10",
            "value": 19943,
            "range": "± 225",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth/depth/15",
            "value": 28516,
            "range": "± 190",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth_stress/deep_simple",
            "value": 19459,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth_stress/deep_complex",
            "value": 127559,
            "range": "± 752",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_depth_stress/max_safe_depth",
            "value": 35985,
            "range": "± 234",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_iterations/single_iteration",
            "value": 114582,
            "range": "± 886",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_iterations/iterations/10",
            "value": 761552,
            "range": "± 6833",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_iterations/iterations/100",
            "value": 8558006,
            "range": "± 77735",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_iterations/iterations/1000",
            "value": 84908483,
            "range": "± 895874",
            "unit": "ns/iter"
          },
          {
            "name": "iteration_throughput/iterations_per_second",
            "value": 9084,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "iteration_throughput/parallel_simulation",
            "value": 236903,
            "range": "± 8378",
            "unit": "ns/iter"
          },
          {
            "name": "rule_registration_check_flag/off_default_plus_ten",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "rule_registration_check_flag/on_default_plus_ten",
            "value": 79,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "rule_registration_check_flag/on_default_constraints",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "checked_rule_registration/default_plus_one",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "checked_rule_registration/default_plus_twenty",
            "value": 83,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "rollback_mechanism/reset_empty",
            "value": 79,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "rollback_mechanism/reset_after_learning",
            "value": 134732,
            "range": "± 1362",
            "unit": "ns/iter"
          },
          {
            "name": "rollback_mechanism/reset_deep_recursion",
            "value": 25361,
            "range": "± 235",
            "unit": "ns/iter"
          },
          {
            "name": "state_recovery/save_restore_cycle",
            "value": 137000,
            "range": "± 1447",
            "unit": "ns/iter"
          },
          {
            "name": "validation_overhead/get_knowledge_at_level",
            "value": 3918,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "validation_overhead/get_all_knowledge",
            "value": 37084,
            "range": "± 772",
            "unit": "ns/iter"
          },
          {
            "name": "validation_overhead/get_summary",
            "value": 590,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "complete_pipeline/full_meta_learning",
            "value": 162657,
            "range": "± 1801",
            "unit": "ns/iter"
          },
          {
            "name": "complete_pipeline/multi_level_learning",
            "value": 241079,
            "range": "± 2831",
            "unit": "ns/iter"
          },
          {
            "name": "memory_efficiency/large_pattern_set",
            "value": 869471,
            "range": "± 10638",
            "unit": "ns/iter"
          },
          {
            "name": "memory_efficiency/repeated_cycles",
            "value": 761452,
            "range": "± 5352",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/1024",
            "value": 1114750,
            "range": "± 41285",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/10240",
            "value": 1119307,
            "range": "± 34803",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/102400",
            "value": 1118855,
            "range": "± 24683",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/1048576",
            "value": 1149079,
            "range": "± 27657",
            "unit": "ns/iter"
          },
          {
            "name": "connection_latency/establish/100us",
            "value": 1365504,
            "range": "± 74957",
            "unit": "ns/iter"
          },
          {
            "name": "connection_latency/establish/500us",
            "value": 2550096,
            "range": "± 51744",
            "unit": "ns/iter"
          },
          {
            "name": "connection_latency/establish/1000us",
            "value": 4094555,
            "range": "± 29742",
            "unit": "ns/iter"
          },
          {
            "name": "connection_latency/establish/5000us",
            "value": 16167732,
            "range": "± 77673",
            "unit": "ns/iter"
          },
          {
            "name": "multiplexing/10",
            "value": 1158193,
            "range": "± 48325",
            "unit": "ns/iter"
          },
          {
            "name": "multiplexing/100",
            "value": 1185770,
            "range": "± 19941",
            "unit": "ns/iter"
          },
          {
            "name": "multiplexing/500",
            "value": 1445215,
            "range": "± 35362",
            "unit": "ns/iter"
          },
          {
            "name": "multiplexing/1000",
            "value": 1653800,
            "range": "± 40620",
            "unit": "ns/iter"
          },
          {
            "name": "zero_rtt/0rtt_connection",
            "value": 82,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "zero_rtt/1rtt_connection",
            "value": 1171786,
            "range": "± 86477",
            "unit": "ns/iter"
          },
          {
            "name": "backpressure/buffer_kb/16",
            "value": 10918122,
            "range": "± 284775",
            "unit": "ns/iter"
          },
          {
            "name": "backpressure/buffer_kb/64",
            "value": 11244596,
            "range": "± 251187",
            "unit": "ns/iter"
          },
          {
            "name": "backpressure/buffer_kb/256",
            "value": 11361037,
            "range": "± 223699",
            "unit": "ns/iter"
          },
          {
            "name": "backpressure/buffer_kb/1024",
            "value": 11457189,
            "range": "± 228267",
            "unit": "ns/iter"
          },
          {
            "name": "error_recovery/stream_reset",
            "value": 2250098,
            "range": "± 62197",
            "unit": "ns/iter"
          },
          {
            "name": "error_recovery/connection_migration",
            "value": 2255157,
            "range": "± 57266",
            "unit": "ns/iter"
          },
          {
            "name": "stream_types/bidirectional",
            "value": 2292990,
            "range": "± 61901",
            "unit": "ns/iter"
          },
          {
            "name": "stream_types/unidirectional",
            "value": 1138813,
            "range": "± 32031",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priority/mixed_priority",
            "value": 2218676,
            "range": "± 33066",
            "unit": "ns/iter"
          },
          {
            "name": "stats_collection/get_stats",
            "value": 1129030,
            "range": "± 47644",
            "unit": "ns/iter"
          },
          {
            "name": "stats_collection/high_frequency_stats",
            "value": 114,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_connections/1",
            "value": 1146025,
            "range": "± 30111",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_connections/10",
            "value": 1147803,
            "range": "± 33342",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_connections/50",
            "value": 1159003,
            "range": "± 23126",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_connections/100",
            "value": 1199542,
            "range": "± 37336",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue/single_task",
            "value": 91,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue/batch/10",
            "value": 824,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue/batch/50",
            "value": 3807,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue/batch/100",
            "value": 7384,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue/batch/500",
            "value": 36535,
            "range": "± 1228",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_priority/critical",
            "value": 94,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_priority/high",
            "value": 95,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_priority/medium",
            "value": 95,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_priority/low",
            "value": 95,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_and_execute/minimal_work",
            "value": 191,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_and_execute/light_compute",
            "value": 219,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_and_execute/medium_compute",
            "value": 499,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "enqueue_and_execute/heavy_compute",
            "value": 3301,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "execution_throughput/tasks/10",
            "value": 2210,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "execution_throughput/tasks/50",
            "value": 10800,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "execution_throughput/tasks/100",
            "value": 21950,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "execution_throughput/tasks/500",
            "value": 114957,
            "range": "± 652",
            "unit": "ns/iter"
          },
          {
            "name": "execution_throughput/tasks/1000",
            "value": 236311,
            "range": "± 1838",
            "unit": "ns/iter"
          },
          {
            "name": "priority_queue/push_100",
            "value": 7690,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "priority_queue/pop_operations",
            "value": 21832,
            "range": "± 185",
            "unit": "ns/iter"
          },
          {
            "name": "priority_queue/mixed_100",
            "value": 9969,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/stats_collection",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/history/10",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/history/50",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/history/100",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/history/500",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "statistics/history/1000",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "shared_scheduler/threads/1",
            "value": 67051,
            "range": "± 543",
            "unit": "ns/iter"
          },
          {
            "name": "shared_scheduler/threads/2",
            "value": 126701,
            "range": "± 2848",
            "unit": "ns/iter"
          },
          {
            "name": "shared_scheduler/threads/4",
            "value": 214119,
            "range": "± 2740",
            "unit": "ns/iter"
          },
          {
            "name": "shared_scheduler/threads/8",
            "value": 416647,
            "range": "± 3696",
            "unit": "ns/iter"
          },
          {
            "name": "shared_contention/high_contention",
            "value": 459774,
            "range": "± 37521",
            "unit": "ns/iter"
          },
          {
            "name": "shared_contention/low_contention",
            "value": 98119,
            "range": "± 1269",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/simple",
            "value": 291,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/complex",
            "value": 470,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/safety",
            "value": 280,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/liveness",
            "value": 151,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/nested/1",
            "value": 152,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/nested/3",
            "value": 411,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/nested/5",
            "value": 665,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_encode/nested/10",
            "value": 1221,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/simple",
            "value": 590,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/complex",
            "value": 1022,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/safety",
            "value": 568,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/liveness",
            "value": 336,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/nested",
            "value": 867,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/boolean",
            "value": 749,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "formula_json_decode/temporal",
            "value": 604,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/simple/10",
            "value": 923,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/simple/50",
            "value": 3160,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/simple/100",
            "value": 5910,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/simple/500",
            "value": 27705,
            "range": "± 382",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/simple/1000",
            "value": 54722,
            "range": "± 470",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/complex_late_decision/10",
            "value": 1617,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/complex_late_decision/50",
            "value": 4659,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/complex_late_decision/100",
            "value": 8294,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "trace_verification/complex_late_decision/500",
            "value": 38038,
            "range": "± 146",
            "unit": "ns/iter"
          },
          {
            "name": "verification_outcomes/satisfying",
            "value": 4712,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "verification_outcomes/violating_early",
            "value": 3072,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/creation",
            "value": 122,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/checking",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/proposition_equality",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/trace_ops/10",
            "value": 742,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/trace_ops/50",
            "value": 4767,
            "range": "± 210",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/trace_ops/100",
            "value": 10250,
            "range": "± 242",
            "unit": "ns/iter"
          },
          {
            "name": "state_operations/trace_ops/500",
            "value": 49908,
            "range": "± 1773",
            "unit": "ns/iter"
          },
          {
            "name": "symbolic_solver/encode_inputs_json",
            "value": 8808,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "symbolic_solver/verify_loaded",
            "value": 5773,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "symbolic_solver/load_trace_and_verify",
            "value": 12317,
            "range": "± 170",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_operators/next",
            "value": 275,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_operators/globally_full_trace",
            "value": 2624,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_operators/finally_at_75",
            "value": 2019,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "temporal_operators/until_at_75",
            "value": 3806,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "complete_pipeline/json_decode_encode_verify",
            "value": 5700,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/linear/10",
            "value": 950,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/sine/10",
            "value": 986,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/reversed_random/10",
            "value": 905,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/linear/50",
            "value": 13977,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/sine/50",
            "value": 14155,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/reversed_random/50",
            "value": 14015,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/linear/100",
            "value": 53673,
            "range": "± 311",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/sine/100",
            "value": 53488,
            "range": "± 261",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/reversed_random/100",
            "value": 53577,
            "range": "± 199",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/linear/500",
            "value": 1301298,
            "range": "± 3656",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/sine/500",
            "value": 1303305,
            "range": "± 4167",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/reversed_random/500",
            "value": 1302735,
            "range": "± 3526",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/linear/1000",
            "value": 7882437,
            "range": "± 61772",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/sine/1000",
            "value": 8000974,
            "range": "± 80538",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_performance/reversed_random/1000",
            "value": 7872263,
            "range": "± 73192",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_equal_fraction/similarity/50",
            "value": 54496,
            "range": "± 230",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_equal_fraction/similarity/70",
            "value": 54371,
            "range": "± 206",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_equal_fraction/similarity/90",
            "value": 54112,
            "range": "± 239",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_equal_fraction/similarity/95",
            "value": 54111,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "dtw_equal_fraction/similarity/99",
            "value": 54068,
            "range": "± 200",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/identical/10",
            "value": 589,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/similar/10",
            "value": 856,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/disjoint/10",
            "value": 607,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/identical/50",
            "value": 7211,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/similar/50",
            "value": 7943,
            "range": "± 102",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/disjoint/50",
            "value": 6538,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/identical/100",
            "value": 23330,
            "range": "± 335",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/similar/100",
            "value": 25393,
            "range": "± 633",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/disjoint/100",
            "value": 20695,
            "range": "± 704",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/identical/500",
            "value": 522251,
            "range": "± 9453",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/similar/500",
            "value": 528672,
            "range": "± 2545",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/disjoint/500",
            "value": 456180,
            "range": "± 2744",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/identical/1000",
            "value": 5302569,
            "range": "± 131081",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/similar/1000",
            "value": 5386521,
            "range": "± 148264",
            "unit": "ns/iter"
          },
          {
            "name": "lcs_performance/disjoint/1000",
            "value": 5225697,
            "range": "± 152488",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/small_alphabet/10",
            "value": 907,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/large_alphabet/10",
            "value": 917,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/small_alphabet/50",
            "value": 7138,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/large_alphabet/50",
            "value": 7199,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/small_alphabet/100",
            "value": 22969,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/large_alphabet/100",
            "value": 23011,
            "range": "± 634",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/small_alphabet/500",
            "value": 495228,
            "range": "± 3134",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_performance/large_alphabet/500",
            "value": 495588,
            "range": "± 2712",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_operations/insertions",
            "value": 25750,
            "range": "± 149",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_operations/deletions",
            "value": 18575,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "edit_distance_operations/substitutions",
            "value": 22313,
            "range": "± 445",
            "unit": "ns/iter"
          },
          {
            "name": "cache_performance/cache_hit",
            "value": 243,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "cache_performance/cold_miss",
            "value": 54082,
            "range": "± 273",
            "unit": "ns/iter"
          },
          {
            "name": "cache_performance/length_key_eviction",
            "value": 55805,
            "range": "± 1991",
            "unit": "ns/iter"
          },
          {
            "name": "sequence_allocation_and_dtw/small_sequences",
            "value": 1411,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "sequence_allocation_and_dtw/large_sequences",
            "value": 8584000,
            "range": "± 75769",
            "unit": "ns/iter"
          },
          {
            "name": "sequence_allocation_and_dtw/repeated_allocations",
            "value": 569047,
            "range": "± 3147",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/single_stream/1024",
            "value": 1314267,
            "range": "± 17157",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/single_stream/65536",
            "value": 1551320,
            "range": "± 66322",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/single_stream/1048576",
            "value": 1899558,
            "range": "± 291448",
            "unit": "ns/iter"
          },
          {
            "name": "stream_throughput/single_stream/10485760",
            "value": 31049831,
            "range": "± 1334266",
            "unit": "ns/iter"
          },
          {
            "name": "sustained_throughput/100_iterations_64kb",
            "value": 26690792,
            "range": "± 598070",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_streams/parallel_streams/1",
            "value": 1417777,
            "range": "± 31109",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_streams/parallel_streams/10",
            "value": 1864063,
            "range": "± 71712",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_streams/parallel_streams/50",
            "value": 3185531,
            "range": "± 190253",
            "unit": "ns/iter"
          },
          {
            "name": "concurrent_streams/parallel_streams/100",
            "value": 4755138,
            "range": "± 342029",
            "unit": "ns/iter"
          },
          {
            "name": "sequential_vs_parallel/sequential_10_streams",
            "value": 3237566,
            "range": "± 25349",
            "unit": "ns/iter"
          },
          {
            "name": "sequential_vs_parallel/parallel_10_streams",
            "value": 1917665,
            "range": "± 158117",
            "unit": "ns/iter"
          },
          {
            "name": "connection_establishment/full_handshake",
            "value": 1074167,
            "range": "± 22060",
            "unit": "ns/iter"
          },
          {
            "name": "connection_establishment/connect_and_stream",
            "value": 1072403,
            "range": "± 24741",
            "unit": "ns/iter"
          },
          {
            "name": "connection_establishment/connect_send_receive",
            "value": 1316917,
            "range": "± 57019",
            "unit": "ns/iter"
          },
          {
            "name": "connection_reuse/new_connection_per_request",
            "value": 1349842,
            "range": "± 23637",
            "unit": "ns/iter"
          },
          {
            "name": "connection_reuse/reuse_connection_10_requests",
            "value": 3049142,
            "range": "± 49303",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priorities/priority/Critical",
            "value": 1372053,
            "range": "± 21125",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priorities/priority/High",
            "value": 1374368,
            "range": "± 19470",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priorities/priority/Normal",
            "value": 1394853,
            "range": "± 50322",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priorities/priority/Low",
            "value": 1384378,
            "range": "± 22040",
            "unit": "ns/iter"
          },
          {
            "name": "stream_priorities/mixed_priorities",
            "value": 2161713,
            "range": "± 177420",
            "unit": "ns/iter"
          },
          {
            "name": "error_recovery/stream_recreation_after_finish",
            "value": 1078362,
            "range": "± 24051",
            "unit": "ns/iter"
          },
          {
            "name": "error_recovery/rapid_stream_cycling",
            "value": 1140229,
            "range": "± 32495",
            "unit": "ns/iter"
          },
          {
            "name": "stats_collection/connection_stats",
            "value": 1066900,
            "range": "± 31298",
            "unit": "ns/iter"
          },
          {
            "name": "stats_collection/stats_during_transfer",
            "value": 1494196,
            "range": "± 30899",
            "unit": "ns/iter"
          },
          {
            "name": "unidirectional_streams/uni_stream/1024",
            "value": 1077476,
            "range": "± 26487",
            "unit": "ns/iter"
          },
          {
            "name": "unidirectional_streams/uni_stream/65536",
            "value": 1082684,
            "range": "± 21573",
            "unit": "ns/iter"
          },
          {
            "name": "unidirectional_streams/uni_stream/1048576",
            "value": 1218429,
            "range": "± 51490",
            "unit": "ns/iter"
          },
          {
            "name": "realistic_workloads/http3_like_requests",
            "value": 1677340,
            "range": "± 56671",
            "unit": "ns/iter"
          },
          {
            "name": "realistic_workloads/large_file_transfer_1mb",
            "value": 5624362,
            "range": "± 145169",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction/10",
            "value": 9638,
            "range": "± 276",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction/50",
            "value": 22047,
            "range": "± 522",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction/100",
            "value": 22484,
            "range": "± 251",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction/500",
            "value": 31603,
            "range": "± 421",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_extraction/1000",
            "value": 43476,
            "range": "± 631",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_optimization/1",
            "value": 7877,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_optimization/2",
            "value": 9776,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "recursive_optimization/3",
            "value": 11817,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "self_modification_overhead/1",
            "value": 1878,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "self_modification_overhead/5",
            "value": 2523,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "self_modification_overhead/10",
            "value": 3372,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "self_modification_overhead/20",
            "value": 5512,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_convergence/1",
            "value": 13201,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_convergence/5",
            "value": 98081,
            "range": "± 991",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_convergence/10",
            "value": 284132,
            "range": "± 3984",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_convergence/20",
            "value": 713064,
            "range": "± 5847",
            "unit": "ns/iter"
          },
          {
            "name": "meta_learning_convergence/50",
            "value": 1882774,
            "range": "± 20876",
            "unit": "ns/iter"
          },
          {
            "name": "memory_usage_recursion/recursive_learning/depth_1_size_100",
            "value": 16426,
            "range": "± 259",
            "unit": "ns/iter"
          },
          {
            "name": "memory_usage_recursion/recursive_learning/depth_2_size_100",
            "value": 22678,
            "range": "± 362",
            "unit": "ns/iter"
          },
          {
            "name": "memory_usage_recursion/recursive_learning/depth_3_size_100",
            "value": 28946,
            "range": "± 595",
            "unit": "ns/iter"
          },
          {
            "name": "memory_usage_recursion/recursive_learning/depth_2_size_500",
            "value": 31758,
            "range": "± 705",
            "unit": "ns/iter"
          },
          {
            "name": "memory_usage_recursion/recursive_learning/depth_2_size_1000",
            "value": 44092,
            "range": "± 662",
            "unit": "ns/iter"
          },
          {
            "name": "strategy_adaptation_speed/5",
            "value": 173648,
            "range": "± 2612",
            "unit": "ns/iter"
          },
          {
            "name": "strategy_adaptation_speed/10",
            "value": 154310,
            "range": "± 1454",
            "unit": "ns/iter"
          },
          {
            "name": "strategy_adaptation_speed/20",
            "value": 151637,
            "range": "± 1368",
            "unit": "ns/iter"
          },
          {
            "name": "strategy_adaptation_speed/50",
            "value": 155436,
            "range": "± 1891",
            "unit": "ns/iter"
          },
          {
            "name": "safety_constraint_checking/1",
            "value": 1909,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "safety_constraint_checking/5",
            "value": 2523,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "safety_constraint_checking/10",
            "value": 3048,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "safety_constraint_checking/20",
            "value": 4408,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_retrieval/10",
            "value": 314,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_retrieval/50",
            "value": 582,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_retrieval/100",
            "value": 589,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_retrieval/500",
            "value": 586,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "knowledge_retrieval/1000",
            "value": 592,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/10",
            "value": 1907,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/50",
            "value": 5651,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/100",
            "value": 11816,
            "range": "± 235",
            "unit": "ns/iter"
          },
          {
            "name": "attractor_analysis/200",
            "value": 21110,
            "range": "± 259",
            "unit": "ns/iter"
          },
          {
            "name": "reset_performance/100",
            "value": 4123,
            "range": "± 243",
            "unit": "ns/iter"
          },
          {
            "name": "reset_performance/500",
            "value": 3774,
            "range": "± 196",
            "unit": "ns/iter"
          },
          {
            "name": "reset_performance/1000",
            "value": 3805,
            "range": "± 317",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}