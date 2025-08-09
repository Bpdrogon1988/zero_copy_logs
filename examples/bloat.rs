fn main() {
    let log = "ERROR 2025-08-09T00:00:00Z bad\nINFO 2025-08-09T00:00:01Z ok\n";
    let n = zero_copy_logs::parse_many(log)
        .filter(|r| matches!(r.level, zero_copy_logs::Level::Error))
        .count();
    println!("{n}");
}
