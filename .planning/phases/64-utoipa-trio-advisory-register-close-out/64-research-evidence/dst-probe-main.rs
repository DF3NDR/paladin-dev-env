use chrono::{DateTime, TimeZone, Utc};
use std::str::FromStr;

fn old_next(expr: &str, tz: &str, after: &str) -> String {
    let tz = match chrono_tz::Tz::from_str(tz) { Ok(t) => t, Err(_) => return "UNKNOWN_TZ".into() };
    let cron = match croner_old::Cron::new(expr).with_seconds_optional().parse() { Ok(c) => c, Err(e) => return format!("INVALID({e})") };
    let after: DateTime<Utc> = DateTime::parse_from_rfc3339(after).unwrap().with_timezone(&Utc);
    match cron.find_next_occurrence(&after.with_timezone(&tz), false) {
        Ok(n) => n.with_timezone(&Utc).to_rfc3339(),
        Err(croner_old::errors::CronError::TimeSearchLimitExceeded) => "NO_NEXT".into(),
        Err(e) => format!("INVALID({e})"),
    }
}
fn new_next_v(expr: &str, tz: &str, after: &str, sloppy: bool, nowild: bool) -> String {
    let tzv = match jiff::tz::TimeZone::get(tz) { Ok(t) => t, Err(_) => return "UNKNOWN_TZ".into() };
    let mut b = croner_new::parser::CronParser::builder().seconds(croner_new::parser::Seconds::Optional).sloppy_ranges(sloppy); if nowild { b = b.fixed_time_rule(croner_new::parser::FixedTimeRule::NoWildcard); } let parser = b.build();
    let cron = match parser.parse(expr) { Ok(c) => c, Err(e) => return format!("INVALID({e})") };
    let after: DateTime<Utc> = DateTime::parse_from_rfc3339(after).unwrap().with_timezone(&Utc);
    let ts = jiff::Timestamp::new(after.timestamp(), after.timestamp_subsec_nanos() as i32).unwrap();
    let z = ts.to_zoned_datetime(tzv);
    match cron.find_next_occurrence(&z, false) {
        Ok(n) => { let t = n.timestamp(); Utc.timestamp_opt(t.as_second(), t.subsec_nanosecond() as u32).unwrap().to_rfc3339() }
        Err(croner_new::errors::CronError::TimeSearchLimitExceeded) => "NO_NEXT".into(),
        Err(e) => format!("INVALID({e})"),
    }
}
fn new_next(e:&str,t:&str,a:&str)->String{ new_next_v(e,t,a,false,false) }
fn new_sloppy(e:&str,t:&str,a:&str)->String{ new_next_v(e,t,a,true,false) }
fn new_sloppy_nw(e:&str,t:&str,a:&str)->String{ new_next_v(e,t,a,true,true) }
fn head_all(expr: &str, tz: &str, after: &str) -> String {
    let tzv = match jiff::tz::TimeZone::get(tz) { Ok(t) => t, Err(_) => return "UNKNOWN_TZ".into() };
    let parser = croner_head::parser::CronParser::builder().seconds(croner_head::parser::Seconds::Optional).sloppy_ranges(true).fixed_time_rule(croner_head::parser::FixedTimeRule::All).build();
    let cron = match parser.parse(expr) { Ok(c) => c, Err(e) => return format!("INVALID({e})") };
    let after: DateTime<Utc> = DateTime::parse_from_rfc3339(after).unwrap().with_timezone(&Utc);
    let ts = jiff::Timestamp::new(after.timestamp(), after.timestamp_subsec_nanos() as i32).unwrap();
    let z = ts.to_zoned_datetime(tzv);
    match cron.find_next_occurrence(&z, false) {
        Ok(n) => { let t = n.timestamp(); Utc.timestamp_opt(t.as_second(), t.subsec_nanosecond() as u32).unwrap().to_rfc3339() }
        Err(croner_head::errors::CronError::TimeSearchLimitExceeded) => "NO_NEXT".into(),
        Err(e) => format!("INVALID({e})"),
    }
}
fn chain(f: fn(&str,&str,&str)->String, expr:&str, tz:&str, start:&str, n:usize)->Vec<String>{
    let mut out=vec![]; let mut cur=start.to_string();
    for _ in 0..n { let r=f(expr,tz,&cur); if r.starts_with("NO_")||r.starts_with("INV")||r.starts_with("UNK"){out.push(r);break;} out.push(r.clone()); cur=r; }
    out
}
fn main() {
    // (label, expr, tz, start, count)
    let cases = [
        ("Berlin gap 02:30 daily", "30 2 * * *", "Europe/Berlin", "2026-03-27T12:00:00Z", 4),
        ("Berlin overlap 02:30 daily", "30 2 * * *", "Europe/Berlin", "2026-10-23T12:00:00Z", 4),
        ("Berlin overlap hourly :00", "0 * * * *", "Europe/Berlin", "2026-10-24T23:30:00Z", 6),
        ("Berlin gap hourly :00", "0 * * * *", "Europe/Berlin", "2026-03-29T00:30:00Z", 4),
        ("Berlin overlap */15", "*/15 * * * *", "Europe/Berlin", "2026-10-25T00:10:00Z", 8),
        ("Berlin overlap list 1,13", "0 1,2 * * *", "Europe/Berlin", "2026-10-24T12:00:00Z", 5),
        ("NY gap 02:30 daily", "30 2 * * *", "America/New_York", "2026-03-06T12:00:00Z", 4),
        ("NY overlap 01:30 daily", "30 1 * * *", "America/New_York", "2026-10-30T12:00:00Z", 4),
        ("NY gap 6-field sec", "0 30 2 * * *", "America/New_York", "2026-03-07T12:00:00Z", 3),
        ("LordHowe gap 02:15 (30m shift)", "15 2 * * *", "Australia/Lord_Howe", "2026-10-02T12:00:00Z", 4),
        ("LordHowe overlap 01:45", "45 1 * * *", "Australia/Lord_Howe", "2027-04-02T12:00:00Z", 4),
        ("Apia skipped day noon", "0 12 * * *", "Pacific/Apia", "2011-12-28T12:00:00Z", 4),
        ("Apia day 30 noon monthly", "0 12 30 * *", "Pacific/Apia", "2011-11-01T00:00:00Z", 3),
        ("Berlin gap midnight-ish Nuuk", "30 23 30 * *", "America/Nuuk", "2024-01-01T00:00:00Z", 4),
        ("UTC every 5", "*/5 * * * *", "UTC", "2026-01-01T12:00:00Z", 3),
        ("Feb 31 unsatisfiable", "0 0 31 2 *", "UTC", "2026-01-01T00:00:00Z", 1),
        ("Feb 30 unsat tz", "0 0 30 2 *", "Europe/Berlin", "2026-01-01T00:00:00Z", 1),
        ("Feb 29 leap", "0 0 29 2 *", "UTC", "2026-01-01T00:00:00Z", 2),
        ("dom31 + dow", "0 0 31 * 1", "UTC", "2026-01-01T00:00:00Z", 3),
        ("name in wrong field jan", "0 0 * * jan", "UTC", "2026-01-01T00:00:00Z", 1),
        ("name in wrong field mon", "0 0 * mon *", "UTC", "2026-01-01T00:00:00Z", 1),
        ("dow L bare", "0 0 * * L", "UTC", "2026-01-01T00:00:00Z", 1),
        ("dow MON-FRI", "0 9 * * MON-FRI", "UTC", "2026-01-01T00:00:00Z", 3),
        ("dow SUN-SUN", "0 0 * * SUN-SUN", "UTC", "2026-01-01T00:00:00Z", 3),
        ("dow 7 = sun", "0 0 * * 7", "UTC", "2026-01-01T00:00:00Z", 2),
        ("nth weekday 5#2", "0 0 * * 5#2", "UTC", "2026-01-01T00:00:00Z", 3),
        ("L dom", "0 0 L * *", "UTC", "2026-01-01T00:00:00Z", 3),
        ("@daily nickname", "@daily", "UTC", "2026-01-01T00:00:00Z", 2),
        ("out of range 61", "61 * * * *", "UTC", "2026-01-01T00:00:00Z", 1),
        ("sloppy step 5/10", "5/10 * * * *", "UTC", "2026-01-01T00:00:00Z", 1),
        ("far future year", "0 0 1 1 * 2099", "UTC", "2026-01-01T00:00:00Z", 1),
        ("dom+dow OR", "0 0 1 * 1", "UTC", "2026-01-01T00:00:00Z", 4),
        ("question mark", "0 0 ? * 1", "UTC", "2026-01-01T00:00:00Z", 1),
        ("subsecond after", "*/5 * * * *", "UTC", "2026-01-01T12:00:00.5Z", 2),
    ];
    let mut diffs = 0;
    for (label, e, tz, start, n) in cases {
        let o = chain(old_next, e, tz, start, n); let nw = chain(new_next, e, tz, start, n);
        let same = o == nw;
        let hd = chain(head_all, e, tz, start, n); println!("   HEAD(FixedTimeRule::All+sloppy) {} old: {}", if hd==o {"MATCHES"} else {"differs from"}, label); let v2 = chain(new_sloppy, e, tz, start, n); let v3 = chain(new_sloppy_nw, e, tz, start, n);
        if !same { println!("   variant sloppy_ranges(true): {}  | sloppy+NoWildcard: {}", if v2==o {"MATCHES old"} else {"differs"}, if v3==o {"MATCHES old"} else {"differs"}); }
        if !same { diffs += 1; }
        println!("{} {label} [{e} | {tz}]", if same { "SAME" } else { "DIFF" });
        if !same { println!("   old: {o:?}\n   new: {nw:?}"); } else { println!("   {o:?}"); }
    }
    println!("diff cases: {diffs}");
    // timezone name acceptance
    let names = ["UTC","utc","Utc","GMT","Zulu","EST","EST5EDT","US/Eastern","Etc/GMT+5","Etc/UTC","europe/berlin","EUROPE/BERLIN","Europe/Kiev","Europe/Kyiv","Asia/Calcutta","Asia/Kolkata","America/Argentina/Buenos_Aires","","  UTC","UTC ","Mars/Olympus","localtime","posixrules","Factory","right/UTC","posix/UTC","Asia/Kathmandu","MST","HST","CET","WET","Local","+01:00","UTC+1","Etc/GMT-14"];
    println!("--- tz name acceptance (chrono-tz 0.10.4 vs jiff-tzdb)");
    for nm in names {
        let a = chrono_tz::Tz::from_str(nm).is_ok(); let b = jiff::tz::TimeZone::get(nm).is_ok();
        if a != b { println!("MISMATCH {nm:?}: chrono-tz={a} jiff={b}"); }
    }
    let all_chrono: Vec<&str> = chrono_tz::TZ_VARIANTS.iter().map(|t| t.name()).collect();
    let miss_in_jiff: Vec<&&str> = all_chrono.iter().filter(|n| jiff::tz::TimeZone::get(n).is_err()).collect();
    println!("chrono-tz names: {}; rejected by jiff: {} {:?}", all_chrono.len(), miss_in_jiff.len(), miss_in_jiff);
    let jf: Vec<String> = jiff::tz::db().available().map(|n| n.as_str().to_string()).collect();
    let miss_in_chrono: Vec<&String> = jf.iter().filter(|n| chrono_tz::Tz::from_str(n).is_err()).collect();
    println!("jiff names: {}; rejected by chrono-tz: {} {:?}", jf.len(), miss_in_chrono.len(), miss_in_chrono);
}
