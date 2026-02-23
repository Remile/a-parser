# Log Parser - Rust日志解析器设计

**日期**: 2026-02-22
**状态**: 已批准

## 1. 项目概述

通用日志解析器，根据正则表达式流式提取大日志文件中的数据。

### 核心功能
- 流式处理大文件 (>4GB)
- 用户定义正则匹配规则
- CLI + JSON/CSV 输出

---

## 2. 架构设计

### 模块划分

```
┌─────────────────────────────────────────────┐
│                   CLI层                      │
│  - 参数解析 (clap)                           │
│  - 输出格式化                                │
└─────────────────────────────────────────────┘
                      │
┌─────────────────────────────────────────────┐
│  Core Library (src/lib.rs)                  │
│    ├─ FileLoader: 流式文件加载               │
│    ├─ PatternMatcher: 正则匹配               │
│    └─ Aggregator: 统计汇总                   │
└─────────────────────────────────────────────┘
```

---

## 3. 核心模块设计

### 3.1 FileLoader (流式文件加载)

**职责**: 以64KB块流式读取大文件

```rust
pub struct FileLoader {
    path: PathBuf,
    file: Option<BufReader<File>>,
    chunk_size: usize,
}

impl FileLoader {
    pub fn new(path: PathBuf, chunk_size: usize) -> Self;
    pub fn open(&mut self) -> Result<()>;
    pub fn read_chunk(&mut self) -> Result<Option<String>>;
}
```

**块边界处理**:
- 使用 LineBuffer 暂存不完整的行
- 与下一块合并后再按行解析

```rust
struct LineBuffer {
    buffer: String,
}

impl LineBuffer {
    fn process_chunk(&mut self, chunk: &str) -> Vec<String>;
}
```

---

### 3.2 PatternMatcher (数据读取)

**职责**: 正则匹配，提取捕获组

```rust
pub struct PatternMatcher {
    regex: Regex,
    group_name: Option<String>,  // 按某组聚合
}

impl PatternMatcher {
    pub fn new(pattern: &str, group_index: Option<usize>) -> Result<Self>;
    pub fn find_matches(&self, line: &str) -> Option<Match>;
}

pub struct Match {
    pub line_number: u64,
    pub line: String,
    pub group_value: Option<String>,
}
```

---

### 3.3 Aggregator (分析结果汇总)

**职责**: 统计匹配结果，生成报告

```rust
pub struct Aggregator {
    total_lines: u64,
    matched_count: u64,
    group_counts: HashMap<String, u64>,
    samples: Vec<Match>,
    sample_limit: usize,
}

impl Aggregator {
    pub fn new(sample_limit: usize) -> Self;
    pub fn add_line(&mut self, line: &str);
    pub fn add_match(&mut self, m: Match);
    pub fn generate_report(&self) -> Report;
}

pub struct Report {
    pub total_lines: u64,
    pub matched_lines: u64,
    pub match_rate: f64,
    pub groups: Vec<GroupStat>,
    pub samples: Vec<Match>,
}

pub struct GroupStat {
    pub value: String,
    pub count: u64,
}
```

---

## 4. 输出格式

### 4.1 CLI输出 (默认)

```
Total Lines: 10000
Matched Lines: 250
Match Rate: 2.50%

Group Statistics:
  500: 150 (60.00%)
  502: 80  (32.00%)
  503: 20  (8.00%)

Samples (first 10):
  [L123] 500: Internal Server Error
  [L456] 500: Database connection failed
  ...
```

### 4.2 JSON输出

```json
{
  "total_lines": 10000,
  "matched_lines": 250,
  "match_rate": 2.5,
  "groups": [
    {"value": "500", "count": 150},
    {"value": "502", "count": 80}
  ],
  "samples": [
    {"line_number": 123, "line": "..."}
  ]
}
```

### 4.3 CSV输出

```csv
line_number,matched,group_value,content
123,true,500,2024-01-01 ERROR ...
124,false,,
```

---

## 5. CLI接口

```bash
log-parser [OPTIONS]

必需参数:
  -f, --file <PATH>        日志文件路径
  -r, --regex <PATTERN>    正则表达式

可选参数:
  -g, --group <INDEX>      按捕获组聚合 (1, 2, ...)
  -o, --output <FORMAT>    输出格式: cli|json|csv (默认: cli)
  -c, --chunk-size <KB>    块大小 KB (默认: 64)
      --limit <N>          样本数量限制 (默认: 10)
  -v, --verbose            显示详细日志

示例:
  log-parser -f nginx.log -r '(\d{3})' -g 1 -o json
  log-parser -f app.log -r 'ERROR: (.+)' -o csv
```

---

## 6. 错误处理

| 错误类型 | 退出码 | 处理方式 |
|----------|--------|----------|
| 文件不存在 | 1 | 返回错误信息 |
| 正则编译失败 | 2 | 返回解析错误 |
| 权限不足 | 3 | 返回权限错误 |
| IO错误 | 4 | 重试3次后退出 |
| 行格式异常 | 警告 | 跳过并计数 |

---

## 7. 技术栈

- **语言**: Rust (stable)
- **依赖**:
  - `clap`: CLI参数解析
  - `regex`: 正则引擎
  - `serde` + `serde_json`: JSON序列化
  - `csv`: CSV生成

---

## 8. 目录结构

```
log-parser/
├── Cargo.toml
├── src/
│   ├── lib.rs          # 库入口
│   ├── loader.rs       # FileLoader + LineBuffer
│   ├── matcher.rs      # PatternMatcher
│   ├── aggregator.rs   # Aggregator + Report
│   └── output.rs       # 输出格式化
├── bin/
│   └── main.rs         # CLI入口
└── tests/
    └── integration.rs  # 集成测试
```
