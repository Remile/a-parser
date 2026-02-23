// bin/main.rs
use clap::Parser;
use log_parser::{
    to_cli, to_csv, to_json, Aggregator, FileLoader, LineBuffer, OutputFormat, PatternMatcher,
};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "log-parser")]
#[command(about = "Stream log parser with regex extraction", long_about = None)]
struct Args {
    #[arg(short, long)]
    file: PathBuf,

    #[arg(short, long)]
    regex: String,

    #[arg(short, long)]
    group: Option<usize>,

    #[arg(short, long, default_value = "cli")]
    output: OutputFormat,

    #[arg(short, long, default_value = "64")]
    chunk_size: usize,

    #[arg(long, default_value = "10")]
    limit: usize,

    #[arg(short, long)]
    verbose: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let matcher = PatternMatcher::new(&args.regex, args.group)?;

    let mut loader = FileLoader::new(args.file.clone(), args.chunk_size)?;
    let mut line_buffer = LineBuffer::new();
    let mut aggregator = Aggregator::new(args.limit);

    loader.open()?;

    if args.verbose {
        eprintln!("Processing file: {:?}", args.file);
    }

    while let Some(chunk) = loader.read_chunk()? {
        let lines = line_buffer.process_chunk(&chunk);

        for line in lines {
            aggregator.add_line(&line);

            if let Some(m) = matcher.find_match(&line) {
                aggregator.add_match(m);
            }
        }
    }

    let report = aggregator.generate_report();

    let output = match args.output {
        OutputFormat::Cli => to_cli(&report),
        OutputFormat::Json => to_json(&report)?,
        OutputFormat::Csv => to_csv(&report)?,
    };

    println!("{}", output);

    Ok(())
}
