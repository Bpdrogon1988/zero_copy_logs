use zero_copy_logs::*;

#[test]
fn parses_one_line_zero_alloc() {
    let s = "INFO 2025-08-09T01:02:03Z server started";
    let p = parse_line(s).expect("parse");
    assert_eq!(p.level, Level::Info);
    assert_eq!(p.ts, "2025-08-09T01:02:03Z");
    assert_eq!(p.msg, "server started");

    // Lifetimes: p.msg is a &str slice of `s` — no allocation occurred.
}

#[test]
fn iter_skips_bad_lines() {
    let s = "NOPE junk\nWARN 2025-08-09T00:00:00Z disk low";
    let v: Vec<_> = parse_many(s).collect();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].level, Level::Warn);
}
