#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level { Trace, Debug, Info, Warn, Error }

impl Level {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "TRACE" => Some(Level::Trace),
            "DEBUG" => Some(Level::Debug),
            "INFO"  => Some(Level::Info),
            "WARN"  => Some(Level::Warn),
            "ERROR" => Some(Level::Error),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct LogRef<'a> {
    pub level: Level,
    pub ts:    &'a str,
    pub msg:   &'a str,
}

/// Format: "LEVEL 2025-08-09T12:34:56Z message..."
/// Returns slices that borrow from `line` (no allocation).
pub fn parse_line(line: &str) -> Option<LogRef<'_>> {
    // Split into at most 3 fields: level, ts, msg (msg may contain spaces)
    let mut it = line.splitn(3, ' ');
    let level = Level::parse(it.next()?)?;
    let ts    = it.next()?;
    let msg   = it.next().unwrap_or("");

    Some(LogRef { level, ts, msg })
}

/// Iterator over parsed lines; invalid lines are skipped (no panics).
pub fn parse_many(input: &str) -> impl Iterator<Item = LogRef<'_>> {
    input.lines().filter_map(parse_line)
}

