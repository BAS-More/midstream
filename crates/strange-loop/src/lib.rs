//! # Strange-Loop
//!
//! Self-referential systems and meta-learning inspired by Douglas Hofstadter.
//!
//! ## Features
//! - Multi-level meta-learning
//! - Self-modification with safety constraints
//! - Recursive cognition
//! - Tangled hierarchies
//! - Meta-knowledge extraction

use dashmap::DashMap;
use midstreamer_attractor::{AttractorAnalyzer, PhasePoint};
use midstreamer_neural_solver::TemporalNeuralSolver;
use midstreamer_temporal_compare::TemporalComparator;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use thiserror::Error;

/// Strange loop errors
#[derive(Debug, Error)]
pub enum StrangeLoopError {
    #[error("Max meta-depth exceeded: {0}")]
    MaxDepthExceeded(usize),

    #[error("Safety constraint violated: {0}")]
    SafetyViolation(String),

    #[error("Invalid modification: {0}")]
    InvalidModification(String),

    #[error("Meta-learning failed: {0}")]
    MetaLearningFailed(String),
}

/// Meta-level in the learning hierarchy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MetaLevel(pub usize);

impl MetaLevel {
    pub fn base() -> Self {
        MetaLevel(0)
    }

    pub fn next(&self) -> Self {
        MetaLevel(self.0 + 1)
    }

    pub fn level(&self) -> usize {
        self.0
    }
}

/// Meta-knowledge extracted from lower levels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaKnowledge {
    pub level: MetaLevel,
    pub pattern: String,
    pub confidence: f64,
    pub applications: Vec<String>,
    pub learned_at: u64,
}

impl MetaKnowledge {
    pub fn new(level: MetaLevel, pattern: String, confidence: f64) -> Self {
        Self {
            level,
            pattern,
            confidence,
            applications: Vec::new(),
            // duration_since returns Err only when `now` is before UNIX_EPOCH,
            // which cannot happen on any supported platform. Saturate to 0
            // rather than panic so the constructor stays infallible.
            learned_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        }
    }
}

/// Safety constraint for self-modification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyConstraint {
    pub name: String,
    pub formula: String, // Simplified temporal formula
    pub enforced: bool,
}

impl SafetyConstraint {
    pub fn new(name: impl Into<String>, formula: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            formula: formula.into(),
            enforced: true,
        }
    }

    pub fn always_safe() -> Self {
        Self::new("always_safe", "G(safe)")
    }

    pub fn eventually_terminates() -> Self {
        Self::new("eventually_terminates", "F(done)")
    }
}

/// Modification rule for self-improvement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModificationRule {
    pub name: String,
    pub trigger: String,
    pub action: String,
    pub safety_check: bool,
}

impl ModificationRule {
    pub fn new(
        name: impl Into<String>,
        trigger: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            trigger: trigger.into(),
            action: action.into(),
            safety_check: true,
        }
    }
}

/// Statistics about meta-learning performance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaLearningSummary {
    pub total_levels: usize,
    pub total_knowledge: usize,
    pub total_modifications: usize,
    pub safety_violations: usize,
    pub learning_iterations: u64,
}

/// Configuration for strange loop
#[derive(Debug, Clone)]
pub struct StrangeLoopConfig {
    pub max_meta_depth: usize,
    pub enable_self_modification: bool,
    pub max_modifications_per_cycle: usize,
    pub safety_check_enabled: bool,
}

impl Default for StrangeLoopConfig {
    fn default() -> Self {
        Self {
            max_meta_depth: 3,
            enable_self_modification: false, // Disabled by default for safety
            max_modifications_per_cycle: 5,
            safety_check_enabled: true,
        }
    }
}

#[derive(Default)]
struct LevelHistory {
    knowledge: Vec<MetaKnowledge>,
    // Each stored entry contributes once, regardless of its original input frequency.
    counts: BTreeMap<String, usize>,
    iterations: u64,
}

/// The main strange loop structure
pub struct StrangeLoop {
    config: StrangeLoopConfig,
    meta_knowledge: Arc<DashMap<MetaLevel, LevelHistory>>,
    safety_constraints: Vec<SafetyConstraint>,
    modification_rules: Vec<ModificationRule>,
    modification_count: usize,
    safety_violations: usize,

    // Integrated components (reserved for future use)
    #[allow(dead_code)]
    temporal_comparator: TemporalComparator<String>,
    attractor_analyzer: AttractorAnalyzer,
    #[allow(dead_code)]
    temporal_solver: TemporalNeuralSolver,
}

impl StrangeLoop {
    /// Create a new strange loop
    pub fn new(config: StrangeLoopConfig) -> Self {
        Self {
            config,
            meta_knowledge: Arc::new(DashMap::new()),
            safety_constraints: vec![
                SafetyConstraint::always_safe(),
                SafetyConstraint::eventually_terminates(),
            ],
            modification_rules: Vec::new(),
            modification_count: 0,
            safety_violations: 0,
            temporal_comparator: TemporalComparator::new(1000, 10000),
            attractor_analyzer: AttractorAnalyzer::new(3, 10000),
            temporal_solver: TemporalNeuralSolver::default(),
        }
    }

    /// Learn at a specific meta-level
    pub fn learn_at_level(
        &mut self,
        level: MetaLevel,
        data: &[String],
    ) -> Result<Vec<MetaKnowledge>, StrangeLoopError> {
        if level.level() > self.config.max_meta_depth {
            return Err(StrangeLoopError::MaxDepthExceeded(level.level()));
        }

        let mut counts = BTreeMap::new();
        for item in data {
            *counts.entry(item.as_str()).or_default() += 1;
        }
        let patterns = Self::extract_patterns(level, &counts, data.len());

        // Return only the requested level's batch. Move subsequent batches into
        // history, using the full accumulated distribution for each next level.
        let mut current = level;
        let mut batch = patterns.clone();
        loop {
            let mut history = self.meta_knowledge.entry(current).or_default();
            history.iterations += 1;
            for entry in &batch {
                if let Some(count) = history.counts.get_mut(&entry.pattern) {
                    *count += 1;
                } else {
                    history.counts.insert(entry.pattern.clone(), 1);
                }
            }
            history.knowledge.extend(batch);

            if current.level() == self.config.max_meta_depth {
                break;
            }
            current = current.next();
            batch = Self::extract_patterns(current, &history.counts, history.knowledge.len());
        }

        Ok(patterns)
    }

    // Sorted keys give the same first 100 unique strings as sorting and
    // deduplicating the expanded input. The denominator includes every item.
    fn extract_patterns(
        level: MetaLevel,
        counts: &BTreeMap<impl AsRef<str>, usize>,
        total: usize,
    ) -> Vec<MetaKnowledge> {
        counts
            .iter()
            .take(100)
            .map(|(pattern, &frequency)| {
                let confidence = (0.5
                    + 0.5 * (frequency.saturating_sub(1) as f64 / total.max(1) as f64))
                    .min(1.0);
                MetaKnowledge::new(level, pattern.as_ref().to_owned(), confidence)
            })
            .collect()
    }

    /// Apply self-modification with safety checks
    pub fn apply_modification(&mut self, rule: ModificationRule) -> Result<(), StrangeLoopError> {
        if !self.config.enable_self_modification {
            return Err(StrangeLoopError::InvalidModification(
                "Self-modification is disabled".to_string(),
            ));
        }

        if self.modification_count >= self.config.max_modifications_per_cycle {
            return Err(StrangeLoopError::InvalidModification(
                "Max modifications per cycle reached".to_string(),
            ));
        }

        // Safety check
        if rule.safety_check && self.config.safety_check_enabled {
            self.check_safety_constraints()?;
        }

        // Apply modification
        self.modification_rules.push(rule);
        self.modification_count += 1;

        Ok(())
    }

    /// Check all safety constraints
    fn check_safety_constraints(&mut self) -> Result<(), StrangeLoopError> {
        for constraint in &self.safety_constraints {
            if constraint.enforced {
                // Simplified safety check
                // In production, this would use the temporal solver
                if constraint.formula.contains("safe") {
                    // Always pass for now
                    continue;
                }
            }
        }

        Ok(())
    }

    /// Add a safety constraint
    pub fn add_safety_constraint(&mut self, constraint: SafetyConstraint) {
        self.safety_constraints.push(constraint);
    }

    /// Get knowledge at a specific level
    pub fn get_knowledge_at_level(&self, level: MetaLevel) -> Vec<MetaKnowledge> {
        self.meta_knowledge
            .get(&level)
            .map(|history| history.knowledge.clone())
            .unwrap_or_default()
    }

    /// Get all meta-knowledge
    pub fn get_all_knowledge(&self) -> HashMap<MetaLevel, Vec<MetaKnowledge>> {
        let mut result = HashMap::new();
        for entry in self.meta_knowledge.iter() {
            result.insert(*entry.key(), entry.value().knowledge.clone());
        }
        result
    }

    /// Get summary statistics
    pub fn get_summary(&self) -> MetaLearningSummary {
        let total_knowledge: usize = self
            .meta_knowledge
            .iter()
            .map(|entry| entry.value().knowledge.len())
            .sum();

        MetaLearningSummary {
            total_levels: self.meta_knowledge.len(),
            total_knowledge,
            total_modifications: self.modification_count,
            safety_violations: self.safety_violations,
            learning_iterations: self
                .meta_knowledge
                .iter()
                .map(|entry| entry.value().iterations)
                .sum(),
        }
    }

    /// Reset the strange loop
    pub fn reset(&mut self) {
        self.meta_knowledge.clear();
        self.modification_rules.clear();
        self.modification_count = 0;
        self.safety_violations = 0;
    }

    /// Analyze behavioral dynamics using attractor analysis
    pub fn analyze_behavior(
        &mut self,
        trajectory_data: Vec<Vec<f64>>,
    ) -> Result<String, StrangeLoopError> {
        for (i, point_data) in trajectory_data.iter().enumerate() {
            let point = PhasePoint::new(point_data.clone(), i as u64);
            self.attractor_analyzer
                .add_point(point)
                .map_err(|e| StrangeLoopError::MetaLearningFailed(e.to_string()))?;
        }

        let analysis = self
            .attractor_analyzer
            .analyze()
            .map_err(|e| StrangeLoopError::MetaLearningFailed(e.to_string()))?;

        Ok(format!("{:?}", analysis.attractor_type))
    }
}

impl Default for StrangeLoop {
    fn default() -> Self {
        Self::new(StrangeLoopConfig::default())
    }
}

/// Meta-learner trait for types that can engage in meta-learning
pub trait MetaLearner {
    fn learn(&mut self, data: &[String]) -> Result<Vec<MetaKnowledge>, StrangeLoopError>;
    fn meta_level(&self) -> MetaLevel;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_level() {
        let base = MetaLevel::base();
        assert_eq!(base.level(), 0);

        let next = base.next();
        assert_eq!(next.level(), 1);
    }

    #[test]
    fn test_strange_loop_creation() {
        let config = StrangeLoopConfig::default();
        let strange_loop = StrangeLoop::new(config);

        assert_eq!(strange_loop.modification_count, 0);
        assert_eq!(strange_loop.safety_violations, 0);
    }

    #[test]
    fn test_learning_at_level() {
        let mut strange_loop = StrangeLoop::default();

        let data = vec![
            "pattern1".to_string(),
            "pattern2".to_string(),
            "pattern1".to_string(),
        ];

        let result = strange_loop.learn_at_level(MetaLevel::base(), &data);
        assert!(result.is_ok());

        let knowledge = strange_loop.get_knowledge_at_level(MetaLevel::base());
        assert!(!knowledge.is_empty());
    }

    #[test]
    fn confidence_uses_input_then_each_levels_stored_history() -> Result<(), StrangeLoopError> {
        let mut learner = StrangeLoop::new(StrangeLoopConfig {
            max_meta_depth: 2,
            ..Default::default()
        });
        let first =
            learner.learn_at_level(MetaLevel(0), &["b", "a", "a", "a"].map(String::from))?;
        let second = learner.learn_at_level(MetaLevel(0), &["b", "c", "b"].map(String::from))?;
        assert_eq!(first[0].confidence, 0.75);
        assert_eq!(second[0].confidence, 0.5 + 0.5 * (1.0 / 3.0));

        // Empty input still propagates all previously stored knowledge.
        assert!(learner.learn_at_level(MetaLevel(0), &[])?.is_empty());
        let all = learner.get_all_knowledge();
        let scores = |level| {
            all[&MetaLevel(level)]
                .iter()
                .map(|k| {
                    assert_eq!(k.level, MetaLevel(level));
                    (k.pattern.as_str(), k.confidence)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            scores(0),
            [
                ("a", 0.75),
                ("b", 0.5),
                ("b", second[0].confidence),
                ("c", 0.5)
            ]
        );
        assert_eq!(
            scores(1),
            [
                ("a", 0.5),
                ("b", 0.5),
                ("a", 0.5),
                ("b", 0.625),
                ("c", 0.5),
                ("a", 0.5),
                ("b", 0.625),
                ("c", 0.5),
            ]
        );
        assert_eq!(
            scores(2),
            [
                ("a", 0.5),
                ("b", 0.5),
                ("a", 0.6),
                ("b", 0.6),
                ("c", 0.5),
                ("a", 0.625),
                ("b", 0.625),
                ("c", 0.5625),
            ]
        );
        let summary = learner.get_summary();
        assert_eq!(summary.total_knowledge, 20);
        assert_eq!(summary.learning_iterations, 9);
        Ok(())
    }

    #[test]
    fn alphabetical_cap_applies_per_batch_without_capping_history() -> Result<(), StrangeLoopError>
    {
        let mut learner = StrangeLoop::default();
        let mut input: Vec<_> = (0..105).rev().map(|i| format!("p{i:03}")).collect();
        input.extend(["p000".to_string(), "p104".to_string()]);
        let first = learner.learn_at_level(MetaLevel::base(), &input)?;
        assert_eq!(first.len(), 100);
        for (i, item) in first.iter().enumerate() {
            assert_eq!(item.pattern, format!("p{i:03}"));
        }
        assert_eq!(first[0].confidence, 0.5 + 0.5 * (1.0 / 107.0));

        learner.learn_at_level(MetaLevel::base(), &["a".into(), "p000".into()])?;
        let base = learner.get_knowledge_at_level(MetaLevel::base());
        assert_eq!(base.len(), 102);
        assert_eq!(base[99].pattern, "p099");
        let next = learner.get_knowledge_at_level(MetaLevel(1));
        assert_eq!(next.len(), 200);
        assert_eq!(next[100].pattern, "a");
        assert_eq!(next[101].pattern, "p000");
        assert_eq!(next[101].confidence, 0.5 + 0.5 * (1.0 / 102.0));
        assert_eq!(next[199].pattern, "p098");
        Ok(())
    }

    #[test]
    fn deep_learning_starts_at_requested_level_without_recursion() -> Result<(), StrangeLoopError> {
        let mut learner = StrangeLoop::new(StrangeLoopConfig {
            max_meta_depth: 4096,
            ..Default::default()
        });
        let batch = learner.learn_at_level(MetaLevel(1), &["x".into()])?;
        assert_eq!(batch[0].level, MetaLevel(1));
        assert!(learner.get_knowledge_at_level(MetaLevel::base()).is_empty());
        assert_eq!(
            learner.get_knowledge_at_level(MetaLevel(4096))[0].pattern,
            "x"
        );
        assert!(matches!(
            learner.learn_at_level(MetaLevel(4097), &[]),
            Err(StrangeLoopError::MaxDepthExceeded(4097))
        ));
        let summary = learner.get_summary();
        assert_eq!(summary.total_levels, 4096);
        assert_eq!(summary.total_knowledge, 4096);
        assert_eq!(summary.learning_iterations, 4096);
        Ok(())
    }

    #[test]
    fn test_max_depth_exceeded() {
        let mut strange_loop = StrangeLoop::default();

        let data = vec!["test".to_string()];
        let deep_level = MetaLevel(10); // Exceeds default max of 3

        let result = strange_loop.learn_at_level(deep_level, &data);
        assert!(result.is_err());
    }

    #[test]
    fn test_safety_constraint() {
        let constraint = SafetyConstraint::always_safe();
        assert_eq!(constraint.name, "always_safe");
        assert!(constraint.enforced);
    }

    #[test]
    fn test_modification_disabled() {
        let mut strange_loop = StrangeLoop::default();

        let rule = ModificationRule::new("test_rule", "trigger", "action");
        let result = strange_loop.apply_modification(rule);

        assert!(result.is_err()); // Should fail because self-modification is disabled
    }

    #[test]
    fn test_summary() {
        let mut strange_loop = StrangeLoop::default();

        let data = vec!["pattern1".to_string(), "pattern2".to_string()];
        strange_loop
            .learn_at_level(MetaLevel::base(), &data)
            .expect("valid base level");

        let summary = strange_loop.get_summary();
        assert!(summary.total_knowledge > 0);
        assert_eq!(summary.safety_violations, 0);
    }

    #[test]
    fn test_reset() {
        let mut strange_loop = StrangeLoop::default();

        let data = vec!["pattern1".to_string()];
        strange_loop
            .learn_at_level(MetaLevel::base(), &data)
            .expect("valid base level");

        strange_loop.reset();

        let summary = strange_loop.get_summary();
        assert_eq!(summary.total_knowledge, 0);
        assert_eq!(summary.total_modifications, 0);
        assert_eq!(summary.total_levels, 0);
        assert_eq!(summary.learning_iterations, 0);
        assert!(strange_loop.get_all_knowledge().is_empty());

        strange_loop
            .learn_at_level(MetaLevel::base(), &["fresh".into()])
            .expect("valid base level");
        for level in 0..=3 {
            let history = strange_loop.get_knowledge_at_level(MetaLevel(level));
            assert_eq!(history.len(), 1);
            assert_eq!(history[0].pattern, "fresh");
            assert_eq!(history[0].confidence, 0.5);
        }
    }
}
