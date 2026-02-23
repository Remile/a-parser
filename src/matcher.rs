// src/matcher.rs
use regex::Regex;
use serde::{Deserialize, Serialize};

pub struct PatternMatcher {
    regex: Regex,
    group_index: Option<usize>,
}

impl PatternMatcher {
    pub fn new(pattern: &str, group_index: Option<usize>) -> anyhow::Result<Self> {
        let regex = Regex::new(pattern)?;
        Ok(Self { regex, group_index })
    }

    pub fn find_match(&self, line: &str) -> Option<Match> {
        self.regex.captures(line).map(|caps| {
            let group_value = match self.group_index {
                Some(i) => caps.get(i).map(|m| m.as_str().to_string()),
                None => caps.get(1).map(|m| m.as_str().to_string()),
            };

            Match {
                line_number: 0,
                line: line.to_string(),
                group_value,
            }
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Match {
    pub line_number: u64,
    pub line: String,
    pub group_value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_match() {
        let matcher = PatternMatcher::new(r"(\d{3})", None).unwrap();
        let m = matcher.find_match("500 error").unwrap();
        assert_eq!(m.group_value, Some("500".to_string()));
    }

    #[test]
    fn test_no_match() {
        let matcher = PatternMatcher::new(r"(\d{3})", None).unwrap();
        let m = matcher.find_match("success");
        assert!(m.is_none());
    }

    #[test]
    fn test_group_extraction() {
        let matcher = PatternMatcher::new(r"ERROR (\w+): (.+)", Some(1)).unwrap();
        let m = matcher
            .find_match("ERROR Timeout: connection failed")
            .unwrap();
        assert_eq!(m.group_value, Some("Timeout".to_string()));
    }

    #[test]
    fn test_invalid_regex() {
        let result = PatternMatcher::new(r"[invalid", None);
        assert!(result.is_err());
    }
}
