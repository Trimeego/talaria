//! Schedules people type for scheduled tasks, made into a form Hermes accepts.
//!
//! Hermes (`cron/jobs.py`, `parse_schedule`) takes intervals (`30m`, `every 2h`), one-shot delays
//! (`in 30m`), `every monday 9am` / `weekdays at 9am`, five-field cron and ISO timestamps. It misses
//! common ways of saying the same thing ("Thursdays at 10:00am", "mondays and fridays at 5:30pm"),
//! and a capital T sends a phrase to its timestamp parser ("Invalid timestamp 'Thursdays at
//! 10:00am'"). [`normalize`] rewrites the day-and-time phrases it recognises into cron before
//! anything is sent; when Hermes still refuses a schedule ([`rejected`]), the default model is
//! asked to rewrite it ([`INSTRUCTIONS`], [`llm_input`]) and only an answer in one of Hermes's
//! forms is used ([`from_llm`]).

/// Day words and their cron numbers (0 = Sunday).
const DAYS: &[(&str, u8)] = &[
    ("sunday", 0),
    ("sun", 0),
    ("monday", 1),
    ("mon", 1),
    ("tuesday", 2),
    ("tue", 2),
    ("tues", 2),
    ("wednesday", 3),
    ("wed", 3),
    ("thursday", 4),
    ("thu", 4),
    ("thur", 4),
    ("thurs", 4),
    ("friday", 5),
    ("fri", 5),
    ("saturday", 6),
    ("sat", 6),
];

/// The schedule to send: a recognised day-and-time phrase as cron, anything else as typed.
pub fn normalize(text: &str) -> String {
    let t = text.trim();
    phrase_to_cron(t).unwrap_or_else(|| t.to_string())
}

/// `"Thursdays at 10:00am"` → `"0 10 * * 4"`; `None` for anything that is not a day (or days, or
/// daily) with one time of day.
pub fn phrase_to_cron(text: &str) -> Option<String> {
    let lower = text.trim().to_lowercase();
    let lower = lower.strip_prefix("every ").unwrap_or(&lower);
    let words: Vec<&str> = lower
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .collect();
    // Split into the day part and the time part at "at" (or at the first word that is a time).
    let at = words
        .iter()
        .position(|w| *w == "at" || *w == "@")
        .or_else(|| words.iter().position(|w| time_of(w, None).is_some()))?;
    let (day_words, rest) = words.split_at(at);
    let rest: Vec<&str> = rest
        .iter()
        .copied()
        .filter(|w| *w != "at" && *w != "@")
        .collect();
    let (h, m) = match rest.as_slice() {
        [t] => time_of(t, None)?,
        [t, ampm] => time_of(t, Some(ampm))?,
        _ => return None,
    };
    let days = days_of(day_words)?;
    Some(format!("{m} {h} * * {days}"))
}

/// The cron day field for words such as `thursdays`, `mon and fri`, `weekdays`, `daily`.
fn days_of(words: &[&str]) -> Option<String> {
    let words: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| !matches!(*w, "and" | "&" | "on" | "each" | "every"))
        .collect();
    match words.as_slice() {
        [] | ["day"] | ["days"] | ["daily"] | ["everyday"] => return Some("*".into()),
        ["weekday"] | ["weekdays"] => return Some("1-5".into()),
        ["weekend"] | ["weekends"] => return Some("0,6".into()),
        _ => {}
    }
    let mut nums = Vec::new();
    for w in words {
        let w = w.trim_end_matches('.');
        let one = w
            .strip_suffix('s')
            .filter(|s| day_num(s).is_some())
            .unwrap_or(w);
        let n = day_num(one)?;
        if !nums.contains(&n) {
            nums.push(n);
        }
    }
    nums.sort_unstable();
    Some(nums.iter().map(u8::to_string).collect::<Vec<_>>().join(","))
}

fn day_num(w: &str) -> Option<u8> {
    DAYS.iter().find(|(name, _)| *name == w).map(|(_, n)| *n)
}

/// `10am`, `10:00am`, `10:30 pm` (with `ampm` the next word), `14:00`, `noon`, `midnight`.
fn time_of(word: &str, ampm: Option<&str>) -> Option<(u8, u8)> {
    match word {
        "noon" | "midday" => return Some((12, 0)),
        "midnight" => return Some((0, 0)),
        _ => {}
    }
    let w = word.replace('.', "");
    let (clock, suffix) = match (w.strip_suffix("am"), w.strip_suffix("pm")) {
        (Some(c), _) => (c.to_string(), Some("am")),
        (_, Some(c)) => (c.to_string(), Some("pm")),
        _ => (
            w.clone(),
            ampm.map(|a| a.trim_matches('.'))
                .map(|a| a.replace('.', ""))
                .as_deref()
                .and_then(|a| match a {
                    "am" | "a" => Some("am"),
                    "pm" | "p" => Some("pm"),
                    _ => None,
                }),
        ),
    };
    if ampm.is_some() && suffix.is_none() {
        return None; // a second word that is not am/pm
    }
    let (h, m) = match clock.split_once(':') {
        Some((h, m)) => (h.parse::<u8>().ok()?, m.parse::<u8>().ok()?),
        None => (clock.parse::<u8>().ok()?, 0),
    };
    if m > 59 {
        return None;
    }
    let h = match suffix {
        Some("am") if (1..=12).contains(&h) => h % 12,
        Some("pm") if (1..=12).contains(&h) => h % 12 + 12,
        Some(_) => return None,
        // A bare number is a time only with minutes ("14:00"), not "every 3".
        None if clock.contains(':') && h < 24 => h,
        None => return None,
    };
    Some((h, m))
}

/// Whether Hermes's answer refuses the schedule itself (rather than, say, the connection).
pub fn rejected(error: &str) -> bool {
    [
        "Invalid schedule",
        "Invalid timestamp",
        "Invalid duration",
        "Invalid cron",
        "invalid schedule",
    ]
    .iter()
    .any(|s| error.contains(s))
}

/// What the model is told when Hermes refuses a schedule.
pub const INSTRUCTIONS: &str = "Rewrite the schedule the user typed for a scheduled task into exactly one of these forms, and answer with that one line only, no quotes or explanation:
- a five-field cron expression in the user's local time, such as 0 10 * * 4 (minute hour day-of-month month day-of-week, 0 = Sunday) for anything that repeats on days or at times of day
- every <n>m, every <n>h or every <n>d for a fixed interval
- in <n>m or in <n>h for once after a delay
- an ISO 8601 local timestamp such as 2026-02-03T14:00:00 for once at a date and time
If the text is not a schedule, answer NONE.";

/// The model's input: the typed text, with today's date so "next Tuesday" can be resolved.
pub fn llm_input(text: &str, now: &str) -> String {
    format!("Now: {now}\nSchedule: {}", text.trim())
}

/// The model's answer, if it is one of Hermes's forms.
pub fn from_llm(answer: &str) -> Option<String> {
    let line = answer
        .lines()
        .map(|l| l.trim().trim_matches(['`', '"', '\'']).trim())
        .find(|l| !l.is_empty())?;
    let lower = line.to_lowercase();
    if lower == "none" {
        return None;
    }
    let ok = cron_shape(line)
        || interval_shape(lower.strip_prefix("every ").unwrap_or(""))
        || interval_shape(lower.strip_prefix("in ").unwrap_or(""))
        || iso_shape(line);
    ok.then(|| line.to_string())
}

fn cron_shape(s: &str) -> bool {
    let f: Vec<&str> = s.split_whitespace().collect();
    f.len() == 5
        && f.iter()
            .all(|p| p.chars().all(|c| c.is_ascii_digit() || "*-,/".contains(c)))
}

fn interval_shape(s: &str) -> bool {
    let s = s.trim();
    let digits = s.chars().take_while(char::is_ascii_digit).count();
    digits > 0
        && matches!(
            s[digits..].trim(),
            "m" | "h" | "d" | "min" | "mins" | "minutes" | "hour" | "hours" | "day" | "days"
        )
}

fn iso_shape(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 16
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[13] == b':'
        && !s.contains(' ')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_and_time_phrases_become_cron() {
        let cases = [
            ("Thursdays at 10:00am", "0 10 * * 4"),
            ("every thursday 10am", "0 10 * * 4"),
            ("Mondays and Fridays at 5:30 pm", "30 17 * * 1,5"),
            ("mon, wed, fri at 9", ""),
            ("mon, wed, fri at 9am", "0 9 * * 1,3,5"),
            ("weekdays at 8:15am", "15 8 * * 1-5"),
            ("weekends at noon", "0 12 * * 0,6"),
            ("daily at 14:00", "0 14 * * *"),
            ("every day at 7 a.m.", "0 7 * * *"),
            ("Sundays at midnight", "0 0 * * 0"),
            ("tuesday 12am", "0 0 * * 2"),
            ("tuesday 12pm", "0 12 * * 2"),
        ];
        for (text, want) in cases {
            let got = phrase_to_cron(text).unwrap_or_default();
            assert_eq!(got, want, "{text}");
        }
    }

    #[test]
    fn other_schedules_pass_through() {
        for s in [
            "30m",
            "every 2h",
            "in 30m",
            "0 9 * * *",
            "2026-02-03T14:00:00",
            "every 3",
            "thursdays",
            "at 25:00 on monday",
        ] {
            assert_eq!(normalize(s), s, "{s}");
        }
        assert_eq!(normalize("  Thursdays at 10:00am "), "0 10 * * 4");
    }

    #[test]
    fn rejections_are_recognised() {
        assert!(rejected(
            "Invalid timestamp 'Thursdays at 10:00am': Invalid isoformat string"
        ));
        assert!(rejected("422: Invalid schedule 'x'. Use:"));
        assert!(!rejected("connection refused"));
    }

    #[test]
    fn only_hermes_forms_are_taken_from_the_model() {
        assert_eq!(from_llm("0 10 * * 4").as_deref(), Some("0 10 * * 4"));
        assert_eq!(from_llm("`0 10 * * 4`\n").as_deref(), Some("0 10 * * 4"));
        assert_eq!(from_llm("every 2h").as_deref(), Some("every 2h"));
        assert_eq!(from_llm("in 30m").as_deref(), Some("in 30m"));
        assert_eq!(
            from_llm("2026-12-10T15:00:00").as_deref(),
            Some("2026-12-10T15:00:00")
        );
        for bad in [
            "NONE",
            "Sure! Here it is: 0 10 * * 4",
            "rm -rf /",
            "0 10 * *",
            "",
        ] {
            assert_eq!(from_llm(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_model_gets_the_date() {
        assert_eq!(
            llm_input(" next tuesday 3pm ", "2026-12-07T18:11"),
            "Now: 2026-12-07T18:11\nSchedule: next tuesday 3pm"
        );
    }
}
