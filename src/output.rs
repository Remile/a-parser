// src/output.rs
use crate::aggregator::Report;
use csv::Writer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    Cli,
    Json,
    Csv,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "cli" => Ok(OutputFormat::Cli),
            "json" => Ok(OutputFormat::Json),
            "csv" => Ok(OutputFormat::Csv),
            _ => Err(format!("Unknown format: {}", s)),
        }
    }
}

pub fn to_json(report: &Report) -> anyhow::Result<String> {
    Ok(serde_json::to_string_pretty(report)?)
}

pub fn to_csv(report: &Report) -> anyhow::Result<String> {
    let mut wtr = Writer::from_writer(vec![]);

    wtr.write_record(&["type", "value", "count"])?;
    for group in &report.groups {
        wtr.write_record(&["group", &group.value, &group.count.to_string()])?;
    }

    for sample in &report.samples {
        wtr.write_record(&["sample", &sample.line_number.to_string(), &sample.line])?;
    }

    let data = wtr.into_inner()?;
    Ok(String::from_utf8(data)?)
}

pub fn to_cli(report: &Report) -> String {
    let mut output = String::new();

    output.push_str(&format!("Total Lines: {}\n", report.total_lines));
    output.push_str(&format!("Matched Lines: {}\n", report.matched_lines));
    output.push_str(&format!("Match Rate: {:.2}%\n\n", report.match_rate));

    if !report.groups.is_empty() {
        output.push_str("Group Statistics:\n");
        for group in &report.groups {
            let pct = (group.count as f64 / report.matched_lines as f64) * 100.0;
            output.push_str(&format!(
                "  {}: {} ({:.2}%)\n",
                group.value, group.count, pct
            ));
        }
        output.push('\n');
    }

    if !report.samples.is_empty() {
        output.push_str(&format!("Samples (first {}):\n", report.samples.len()));
        for sample in &report.samples {
            output.push_str(&format!("  [L{}] {}\n", sample.line_number, sample.line));
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aggregator::GroupStat;

    #[test]
    fn test_json_output() {
        let report = Report {
            total_lines: 1000,
            matched_lines: 100,
            match_rate: 10.0,
            groups: vec![GroupStat {
                value: "500".to_string(),
                count: 50,
            }],
            samples: vec![],
        };

        let json = to_json(&report).unwrap();
        assert!(json.contains("total_lines"));
    }
}
