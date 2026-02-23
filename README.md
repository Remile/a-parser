# Log Parser

A streaming log parser that extracts data from large log files using regular expressions.

## Features

- Stream process large files (>4GB)
- User-defined regex matching rules
- Three output formats: CLI / JSON / CSV

## Installation

```bash
# Clone project
git clone <repository>
cd a-parser

# Build
cargo build --release

# Run
./target/release/log-parser
```

## Usage

```bash
log-parser [OPTIONS]

Options:
  -f, --file <FILE>              Log file path (required)
  -r, --regex <REGEX>            Regex pattern (required)
  -g, --group <GROUP>            Group by capture (optional)
  -o, --output <OUTPUT>          Output format: cli|json|csv (default: cli)
  -c, --chunk-size <SIZE>        Chunk size KB (default: 64)
      --limit <N>                Sample limit (default: 10)
  -v, --verbose                  Verbose output
  -h, --help                     Help information
```

## Examples

### Extract Nginx 500 errors

```bash
./log-parser -f nginx.log -r '(\d{3})' -g 1
```

### Extract error messages

```bash
./log-parser -f app.log -r 'ERROR: (.+)' -o json
```

### Extract IP addresses to CSV

```bash
./log-parser -f access.log -r '(\d+\.\d+\.\d+\.\d+)' -o csv
```

### Large file processing

```bash
./log-parser -f large.log -r 'ERROR' -c 128 -v
```

## Output Examples

### CLI Output

```
Total Lines: 10000
Matched Lines: 250
Match Rate: 2.50%

Group Statistics:
  500: 150 (60.00%)
  502: 80 (32.00%)
  503: 20 (8.00%)

Samples (first 10):
  [L123] 500 Internal Server Error
  [L456] 500 Database connection failed
```

### JSON Output

```json
{
  "total_lines": 10000,
  "matched_lines": 250,
  "match_rate": 2.5,
  "groups": [
    {"value": "500", "count": 150},
    {"value": "502", "count": 80}
  ]
}
```

## Module Design

```
src/
├── loader.rs       # Streaming file loader + line buffer
├── matcher.rs      # Regex matching
├── aggregator.rs   # Statistics aggregation
└── output.rs      # Output formatting
```

## License

MIT
