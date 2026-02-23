// src/aggregator.rs
use crate::matcher::Match;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub struct Aggregator {
    total_lines: u64,
    matched_count: u64,
    group_counts: HashMap<String, u64>,
    samples: Vec<Match>,
    sample_limit: usize,
}

impl Aggregator {
    pub fn new(sample_limit: usize) -> Self {
        Self {
            total_lines: 0,
            matched_count: 0,
            group_counts: HashMap::new(),
            samples: Vec::new(),
            sample_limit,
        }
    }

    pub fn add_line(&mut self, _line: &str) {
        self.total_lines += 1;
    }

    pub fn add_match(&mut self, mut m: Match) {
        self.matched_count += 1;

        m.line_number = self.total_lines;

        if let Some(ref group) = m.group_value {
            *self.group_counts.entry(group.clone()).or_insert(0) += 1;
        }

        if self.samples.len() < self.sample_limit {
            self.samples.push(m);
        }
    }

    pub fn total_lines(&self) -> u64 {
        self.total_lines
    }

    pub fn matched_count(&self) -> u64 {
        self.matched_count
    }

    pub fn generate_report(&self) -> Report {
        let match_rate = if self.total_lines > 0 {
            (self.matched_count as f64 / self.total_lines as f64) * 100.0
        } else {
            0.0
        };

        let mut groups: Vec<GroupStat> = self
            .group_counts
            .iter()
            .map(|(value, count)| GroupStat {
                value: value.clone(),
                count: *count,
            })
            .collect();

        groups.sort_by(|a, b| b.count.cmp(&a.count));

        Report {
            total_lines: self.total_lines,
            matched_lines: self.matched_count,
            match_rate,
            groups,
            samples: self.samples.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub total_lines: u64,
    pub matched_lines: u64,
    pub match_rate: f64,
    pub groups: Vec<GroupStat>,
    pub samples: Vec<Match>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStat {
    pub value: String,
    pub count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_aggregation() {
        let mut agg = Aggregator::new(10);
        agg.add_line("line1");
        agg.add_line("line2");

        assert_eq!(agg.total_lines(), 2);
    }

    #[test]
    fn test_match_tracking() {
        let mut agg = Aggregator::new(10);
        agg.add_match(Match {
            line_number: 1,
            line: "500 error".to_string(),
            group_value: Some("500".to_string()),
        });
        agg.add_match(Match {
            line_number: 2,
            line: "200 ok".to_string(),
            group_value: None,
        });

        assert_eq!(agg.matched_count(), 2);
    }

    #[test]
    fn test_group_counts() {
        let mut agg = Aggregator::new(10);
        agg.add_match(Match {
            line_number: 1,
            line: "500 e1".to_string(),
            group_value: Some("500".to_string()),
        });
        agg.add_match(Match {
            line_number: 2,
            line: "500 e2".to_string(),
            group_value: Some("500".to_string()),
        });
        agg.add_match(Match {
            line_number: 3,
            line: "502 e3".to_string(),
            group_value: Some("502".to_string()),
        });

        let report = agg.generate_report();

        assert_eq!(report.groups.len(), 2);
        assert!(report
            .groups
            .iter()
            .any(|g| g.value == "500" && g.count == 2));
        assert!(report
            .groups
            .iter()
            .any(|g| g.value == "502" && g.count == 1));
    }
}
