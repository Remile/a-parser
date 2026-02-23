# Rust日志解析器实现计划

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 创建通用日志解析器，通过正则表达式流式提取大日志文件中的数据

**Architecture:** 模块化架构，分为FileLoader(流式加载)、PatternMatcher(正则匹配)、Aggregator(统计汇总)、CLI(参数解析+输出)

**Tech Stack:** Rust, clap, regex, serde, serde_json, csv

---

## 准备工作

### Task 0: 初始化Rust项目

**Step 1: 创建项目**

```bash
cargo new --lib log-parser
cd log-parser
```

**Step 2: 添加依赖到 Cargo.toml**

```toml
[package]
name = "log-parser"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4.4", features = ["derive"] }
regex = "1.10"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
csv = "1.3"
anyhow = "1.0"

[dev-dependencies]
tempfile = "3.8"

[[bin]]
name = "log-parser"
path = "bin/main.rs"
```

**Step 3: 创建目录结构**

```bash
mkdir -p bin src tests
touch src/lib.rs bin/main.rs
```

---

## 核心模块实现

### Task 1: FileLoader 模块

**Files:**
- Create: `src/loader.rs`

**Step 1: 编写测试**

```rust
// tests/loader_test.rs
use log_parser::loader::{FileLoader, LineBuffer};
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_line_buffer_complete_lines() {
    let mut buffer = LineBuffer::new();
    let lines = buffer.process_chunk("line1\nline2\nline3\n");
    assert_eq!(lines, vec!["line1", "line2", "line3"]);
    assert!(buffer.is_empty());
}

#[test]
fn test_line_buffer_incomplete_line() {
    let mut buffer = LineBuffer::new();
    let lines = buffer.process_chunk("line1\nline2");
    assert_eq!(lines, vec!["line1"]);
    assert_eq!(buffer.as_str(), "line2");
}

#[test]
fn test_line_buffer_continuation() {
    let mut buffer = LineBuffer::new();
    buffer.process_chunk("line1");
    let lines = buffer.process_chunk("line2\nline3\n");
    assert_eq!(lines, vec!["line1line2", "line3"]);
}

#[test]
fn test_file_loader_basic() {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "line1").unwrap();
    writeln!(file, "line2").unwrap();
    
    let mut loader = FileLoader::new(file.path().to_path_buf(), 64).unwrap();
    let chunk = loader.read_chunk().unwrap().unwrap();
    assert!(chunk.contains("line1"));
}
```

**Step 2: 运行测试确认失败**

```bash
cargo test loader_test -- --nocapture
# Expected: compile error (module not found)
```

**Step 3: 实现 LineBuffer**

```rust
// src/loader.rs
use std::path::PathBuf;

/// 处理块边界的行缓冲区
pub struct LineBuffer {
    buffer: String,
}

impl LineBuffer {
    pub fn new() -> Self {
        Self { buffer: String::new() }
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.buffer
    }

    /// 处理新块，返回完整的行
    pub fn process_chunk(&mut self, chunk: &str) -> Vec<String> {
        // 合并上次的残留
        if !self.buffer.is_empty() {
            let mut combined = String::new();
            std::mem::swap(&mut combined, &mut self.buffer);
            combined.push_str(chunk);
            self.split_lines(&combined)
        } else {
            self.split_lines(chunk)
        }
    }

    fn split_lines(&mut self, data: &str) -> Vec<String> {
        let mut lines: Vec<&str> = data.lines().collect();
        
        // 如果原数据末尾没有\n，最后一行是不完整的
        if !data.ends_with('\n') {
            if let Some(incomplete) = lines.pop() {
                self.buffer.push_str(incomplete);
            }
        }
        
        lines.into_iter().map(String::from).collect()
    }
}

impl Default for LineBuffer {
    fn default() -> Self {
        Self::new()
    }
}
```

**Step 4: 实现 FileLoader**

```rust
/// 流式文件加载器
pub struct FileLoader {
    path: PathBuf,
    file: Option<std::io::BufReader<std::fs::File>>,
    chunk_size: usize,
    position: u64,
}

impl FileLoader {
    pub fn new(path: PathBuf, chunk_size: usize) -> anyhow::Result<Self> {
        Ok(Self {
            path,
            file: None,
            chunk_size,
            position: 0,
        })
    }

    pub fn open(&mut self) -> anyhow::Result<()> {
        let file = std::fs::File::open(&self.path)?;
        self.file = Some(std::io::BufReader::with_capacity(
            self.chunk_size * 1024,
            file,
        ));
        Ok(())
    }

    pub fn read_chunk(&mut self) -> anyhow::Result<Option<String>> {
        let file = self.file.as_mut().ok_or_else(|| {
            anyhow::anyhow!("File not opened")
        })?;

        let mut buffer = vec![0u8; self.chunk_size * 1024];
        let bytes_read = match file.read(&mut buffer) {
            Ok(0) => return Ok(None),
            Ok(n) => n,
            Err(e) => return Err(anyhow::anyhow!("Read error: {}", e)),
        };

        buffer.truncate(bytes_read);
        self.position += bytes_read as u64;
        
        Ok(Some(String::from_utf8_lossy(&buffer).to_string()))
    }

    pub fn position(&self) -> u64 {
        self.position
    }
}
```

**Step 5: 运行测试**

```bash
cargo test loader -- --nocapture
# Expected: PASS
```

**Step 6: 提交**

```bash
git add src/loader.rs tests/loader_test.rs
git commit -m "feat: add FileLoader and LineBuffer for streaming"
```

---

### Task 2: PatternMatcher 模块

**Files:**
- Create: `src/matcher.rs`

**Step 1: 编写测试**

```rust
// tests/matcher_test.rs
use log_parser::matcher::{PatternMatcher, Match};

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
    let m = matcher.find_match("ERROR Timeout: connection failed").unwrap();
    assert_eq!(m.group_value, Some("Timeout".to_string()));
}

#[test]
fn test_invalid_regex() {
    let result = PatternMatcher::new(r"[invalid", None);
    assert!(result.is_err());
}
```

**Step 2: 运行测试确认失败**

```bash
cargo test matcher_test
# Expected: compile error
```

**Step 3: 实现 PatternMatcher**

```rust
// src/matcher.rs
use regex::Regex;
use serde::{Serialize, Deserialize};

/// 正则匹配器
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
            let group_value = self.group_index.and_then(|i| {
                caps.get(i).map(|m| m.as_str().to_string())
            });
            
            Match {
                line_number: 0,  // 由调用方设置
                line: line.to_string(),
                group_value,
            }
        })
    }
}

/// 单次匹配结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Match {
    pub line_number: u64,
    pub line: String,
    pub group_value: Option<String>,
}
```

**Step 4: 运行测试**

```bash
cargo test matcher -- --nocapture
# Expected: PASS
```

**Step 5: 提交**

```bash
git add src/matcher.rs tests/matcher_test.rs
git commit -m "feat: add PatternMatcher for regex extraction"
```

---

### Task 3: Aggregator 模块

**Files:**
- Create: `src/aggregator.rs`

**Step 1: 编写测试**

```rust
// tests/aggregator_test.rs
use log_parser::aggregator::{Aggregator, Report, GroupStat};
use log_parser::matcher::Match;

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
    agg.add_match(Match { line_number: 1, line: "500 error".to_string(), group_value: Some("500".to_string()) });
    agg.add_match(Match { line_number: 2, line: "200 ok".to_string(), group_value: None });
    
    assert_eq!(agg.matched_count(), 2);
}

#[test]
fn test_group_counts() {
    let mut agg = Aggregator::new(10);
    agg.add_match(Match { line_number: 1, line: "500 e1".to_string(), group_value: Some("500".to_string()) });
    agg.add_match(Match { line_number: 2, line: "500 e2".to_string(), group_value: Some("500".to_string()) });
    agg.add_match(Match { line_number: 3, line: "502 e3".to_string(), group_value: Some("502".to_string()) });
    
    let report = agg.generate_report();
    let groups: Vec<GroupStat> = report.groups;
    
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().any(|g| g.value == "500" && g.count == 2));
    assert!(groups.iter().any(|g| g.value == "502" && g.count == 1));
}
```

**Step 2: 运行测试**

```bash
cargo test aggregator_test
# Expected: compile error
```

**Step 3: 实现 Aggregator**

```rust
// src/aggregator.rs
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use crate::matcher::Match;

/// 统计聚合器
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
        
        // 设置行号
        m.line_number = self.total_lines;
        
        // 更新分组统计
        if let Some(ref group) = m.group_value {
            *self.group_counts.entry(group.clone()).or_insert(0) += 1;
        }
        
        // 保存样本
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

        let mut groups: Vec<GroupStat> = self.group_counts
            .iter()
            .map(|(value, count)| GroupStat {
                value: value.clone(),
                count: *count,
            })
            .collect();
        
        // 按数量降序排序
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

/// 分析报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub total_lines: u64,
    pub matched_lines: u64,
    pub match_rate: f64,
    pub groups: Vec<GroupStat>,
    pub samples: Vec<Match>,
}

/// 分组统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupStat {
    pub value: String,
    pub count: u64,
}
```

**Step 4: 运行测试**

```bash
cargo test aggregator -- --nocapture
# Expected: PASS
```

**Step 5: 提交**

```bash
git add src/aggregator.rs tests/aggregator_test.rs
git commit -m "feat: add Aggregator for statistics"
```

---

### Task 4: 输出格式化模块

**Files:**
- Create: `src/output.rs`

**Step 1: 编写测试**

```rust
// tests/output_test.rs
use log_parser::aggregator::{Report, GroupStat, GroupStat};
use log_parser::matcher::Match;

#[test]
fn test_json_output() {
    let report = Report {
        total_lines: 1000,
        matched_lines: 100,
        match_rate: 10.0,
        groups: vec![GroupStat { value: "500".to_string(), count: 50 }],
        samples: vec![],
    };
    
    let json = log_parser::output::to_json(&report).unwrap();
    assert!(json.contains("total_lines"));
}
```

**Step 2: 实现输出格式化**

```rust
// src/output.rs
use crate::aggregator::Report;
use serde_json;
use csv::Writer;

/// 输出格式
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

/// 转换为JSON
pub fn to_json(report: &Report) -> anyhow::Result<String> {
    Ok(serde_json::to_string_pretty(report)?)
}

/// 转换为CSV
pub fn to_csv(report: &Report) -> anyhow::Result<String> {
    let mut wtr = Writer::from_writer(vec![]);
    
    // 写入分组统计
    wtr.write_record(&["type", "value", "count"])?;
    for group in &report.groups {
        wtr.write_record(&["group", &group.value, &group.count.to_string()])?;
    }
    
    // 写入样本
    for sample in &report.samples {
        wtr.write_record(&[
            "sample",
            &sample.line_number.to_string(),
            &sample.line,
        ])?;
    }
    
    let data = wtr.into_inner()?;
    Ok(String::from_utf8(data)?)
}

/// CLI格式化输出
pub fn to_cli(report: &Report) -> String {
    let mut output = String::new();
    
    output.push_str(&format!("Total Lines: {}\n", report.total_lines));
    output.push_str(&format!("Matched Lines: {}\n", report.matched_lines));
    output.push_str(&format!("Match Rate: {:.2}%\n\n", report.match_rate));
    
    if !report.groups.is_empty() {
        output.push_str("Group Statistics:\n");
        for group in &report.groups {
            let pct = (group.count as f64 / report.matched_lines as f64) * 100.0;
            output.push_str(&format!("  {}: {} ({:.2}%)\n", group.value, group.count, pct));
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
```

**Step 3: 运行测试**

```bash
cargo test output -- --nocapture
# Expected: PASS
```

**Step 4: 提交**

```bash
git add src/output.rs
git commit -m "feat: add output formatting (CLI/JSON/CSV)"
```

---

### Task 5: 库入口整合

**Files:**
- Modify: `src/lib.rs`

**Step 1: 实现 lib.rs**

```rust
// src/lib.rs
pub mod loader;
pub mod matcher;
pub mod aggregator;
pub mod output;

pub use loader::{FileLoader, LineBuffer};
pub use matcher::{PatternMatcher, Match};
pub use aggregator::{Aggregator, Report, GroupStat};
pub use output::{OutputFormat, to_json, to_csv, to_cli};
```

**Step 2: 运行完整测试**

```bash
cargo test
# Expected: All tests pass
```

**Step 3: 提交**

```bash
git add src/lib.rs
git commit -m "feat: integrate all modules into library"
```

---

### Task 6: CLI入口

**Files:**
- Create: `bin/main.rs`

**Step 1: 实现 CLI**

```rust
// bin/main.rs
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use log_parser::{
    FileLoader, LineBuffer, PatternMatcher, Aggregator,
    OutputFormat, to_json, to_csv, to_cli,
};

#[derive(Parser, Debug)]
#[command(name = "log-parser")]
#[command(about = "Stream log parser with regex extraction", long_about = None)]
struct Args {
    /// Log file path (required)
    #[arg(short, long)]
    file: PathBuf,
    
    /// Regex pattern (required)
    #[arg(short, long)]
    regex: String,
    
    /// Group index to aggregate by (optional)
    #[arg(short, long)]
    group: Option<usize>,
    
    /// Output format
    #[arg(short, long, default_value = "cli")]
    output: OutputFormat,
    
    /// Chunk size in KB
    #[arg(short, long, default_value = "64")]
    chunk_size: usize,
    
    /// Sample limit
    #[arg(long, default_value = "10")]
    limit: usize,
    
    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    
    // 编译正则
    let matcher = PatternMatcher::new(&args.regex, args.group)?;
    
    // 初始化组件
    let mut loader = FileLoader::new(args.file.clone(), args.chunk_size)?;
    let mut line_buffer = LineBuffer::new();
    let mut aggregator = Aggregator::new(args.limit);
    
    // 打开文件
    loader.open()?;
    
    if args.verbose {
        eprintln!("Processing file: {:?}", args.file);
    }
    
    // 流式处理
    while let Some(chunk) = loader.read_chunk()? {
        let lines = line_buffer.process_chunk(&chunk);
        
        for line in lines {
            aggregator.add_line(&line);
            
            if let Some(m) = matcher.find_match(&line) {
                aggregator.add_match(m);
            }
        }
    }
    
    // 生成报告
    let report = aggregator.generate_report();
    
    // 输出
    let output = match args.output {
        OutputFormat::Cli => to_cli(&report),
        OutputFormat::Json => to_json(&report)?,
        OutputFormat::Csv => to_csv(&report)?,
    };
    
    println!("{}", output);
    
    Ok(())
}
```

**Step 2: 测试编译**

```bash
cargo build --release
# Expected: Success
```

**Step 3: 测试运行**

```bash
# 创建测试日志
echo -e "200 OK\n500 Error\n500 Database error\n404 Not found\n500 Timeout" > /tmp/test.log

# 运行解析
./target/release/log-parser -f /tmp/test.log -r "(\d{3})" -g 1 -o cli

# 预期输出:
# Total Lines: 5
# Matched Lines: 4
# Match Rate: 80.00%
# 
# Group Statistics:
#   500: 3 (75.00%)
#   200: 1 (25.00%)
```

**Step 4: 提交**

```bash
git add bin/main.rs
git commit -m "feat: add CLI entry point"
```

---

### Task 7: 集成测试

**Files:**
- Create: `tests/integration_test.rs`

**Step 1: 编写集成测试**

```rust
// tests/integration_test.rs
use std::io::Write;
use tempfile::NamedTempFile;

#[test]
fn test_full_pipeline() {
    // 创建测试日志
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "200 OK request1").unwrap();
    writeln!(file, "500 Error: db failed").unwrap();
    writeln!(file, "200 OK request2").unwrap();
    writeln!(file, "502 Bad Gateway").unwrap();
    writeln!(file, "500 Timeout").unwrap();
    
    // 运行命令
    let output = std::process::Command::new("cargo")
        .args(&["run", "--", "-f", file.path().to_str().unwrap(), "-r", "(\\d{3})", "-g", "1"])
        .output()
        .unwrap();
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    
    assert!(stdout.contains("Total Lines: 5"));
    assert!(stdout.contains("500"));
    assert!(stdout.contains("200"));
}
```

**Step 2: 运行集成测试**

```bash
cargo test integration
# Expected: PASS
```

**Step 3: 提交**

```bash
git add tests/integration_test.rs
git commit -m "test: add integration tests"
```

---

## 最终交付

### 验证清单

- [ ] 所有单元测试通过
- [ ] 集成测试通过
- [ ] CLI帮助信息正确
- [ ] 三种输出格式都能正常工作
- [ ] 块边界处理正确
- [ ] 大文件流式处理正常

### 使用示例

```bash
# 基本用法
log-parser -f nginx.log -r '(\d{3})' -g 1

# JSON输出
log-parser -f app.log -r 'ERROR: (.+)' -o json

# CSV输出
log-parser -f access.log -r '(\d+\.\d+\.\d+\.\d+)' -o csv
```
