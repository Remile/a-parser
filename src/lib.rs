pub mod loader;
pub mod matcher;
pub mod aggregator;
pub mod output;

pub use loader::{FileLoader, LineBuffer};
pub use matcher::{PatternMatcher, Match};
pub use aggregator::{Aggregator, Report, GroupStat};
pub use output::{OutputFormat, to_json, to_csv, to_cli};
