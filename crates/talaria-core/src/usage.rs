//! Usage and cost. A profile's over a period comes from Hermes's dashboard API
//! (`/api/analytics/usage` for totals, days, background tasks and tools; `/api/analytics/models`
//! for each model with its provider). A session's comes from two places: its stored record
//! (`GET /api/sessions/{id}`: tokens, model calls, cost) and the gateway's live `usage` object on
//! `session.usage` and `message.complete` events (context, cache, compressions). The shared
//! gateway does not answer the `session.usage` method.
//! Costs are Hermes's estimates unless a provider reported an actual figure.

use serde_json::Value;

fn n(v: &Value, k: &str) -> u64 {
    v.get(k)
        .and_then(|x| x.as_u64().or_else(|| x.as_f64().map(|f| f.max(0.) as u64)))
        .unwrap_or(0)
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.)
}

fn s(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Totals {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub reasoning: u64,
    pub estimated_cost: f64,
    pub actual_cost: f64,
    pub sessions: u64,
    pub api_calls: u64,
}

impl Totals {
    /// The actual cost when a provider reported one, else the estimate.
    pub fn cost(&self) -> f64 {
        if self.actual_cost > 0. {
            self.actual_cost
        } else {
            self.estimated_cost
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Day {
    /// `YYYY-MM-DD`.
    pub day: String,
    pub tokens: u64,
    pub cost: f64,
    pub sessions: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelRow {
    pub model: String,
    pub provider: String,
    pub tokens: u64,
    pub cost: f64,
    pub sessions: u64,
    pub api_calls: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TaskRow {
    pub task: String,
    pub tokens: u64,
    pub cost: f64,
    pub api_calls: u64,
}

/// A profile's usage over `days`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Usage {
    pub days: u32,
    pub totals: Totals,
    pub daily: Vec<Day>,
    pub models: Vec<ModelRow>,
    pub tasks: Vec<TaskRow>,
    /// Tool name and how often it was called, most used first.
    pub tools: Vec<(String, u64)>,
    /// The day the period ends (`YYYY-MM-DD`, local), set when it was loaded.
    pub today: String,
}

/// The periods offered, in days.
pub const PERIODS: [u32; 3] = [7, 30, 90];

/// The two analytics answers as one `Usage`. Model rows Hermes splits by provider with no usage
/// on one side are kept as they come; rows with nothing at all are dropped.
pub fn usage_from(usage: &Value, models: &Value, days: u32) -> Usage {
    let t = usage.get("totals").cloned().unwrap_or(Value::Null);
    let totals = Totals {
        input: n(&t, "total_input"),
        output: n(&t, "total_output"),
        cache_read: n(&t, "total_cache_read"),
        reasoning: n(&t, "total_reasoning"),
        estimated_cost: f(&t, "total_estimated_cost"),
        actual_cost: f(&t, "total_actual_cost"),
        sessions: n(&t, "total_sessions"),
        api_calls: n(&t, "total_api_calls"),
    };
    let arr = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let cost_of = |r: &Value| {
        let a = f(r, "actual_cost");
        if a > 0. {
            a
        } else {
            f(r, "estimated_cost")
        }
    };
    let mut daily: Vec<Day> = arr(usage, "daily")
        .iter()
        .map(|d| Day {
            day: s(d, "day"),
            tokens: n(d, "input_tokens") + n(d, "output_tokens"),
            cost: cost_of(d),
            sessions: n(d, "sessions"),
        })
        .filter(|d| !d.day.is_empty())
        .collect();
    daily.sort_by(|a, b| a.day.cmp(&b.day));
    let mut models: Vec<ModelRow> = arr(models, "models")
        .iter()
        .map(|m| ModelRow {
            model: s(m, "model"),
            provider: s(m, "provider"),
            tokens: n(m, "input_tokens") + n(m, "output_tokens"),
            cost: cost_of(m),
            sessions: n(m, "sessions"),
            api_calls: n(m, "api_calls"),
        })
        .filter(|m| !m.model.is_empty() && (m.tokens > 0 || m.cost > 0. || m.api_calls > 0))
        .collect();
    models.sort_by_key(|m| std::cmp::Reverse(m.tokens));
    let mut tasks: Vec<TaskRow> = arr(usage, "by_task")
        .iter()
        .map(|t| TaskRow {
            task: s(t, "task"),
            tokens: n(t, "input_tokens") + n(t, "output_tokens"),
            cost: cost_of(t),
            api_calls: n(t, "api_calls"),
        })
        .filter(|t| !t.task.is_empty())
        .collect();
    tasks.sort_by_key(|t| std::cmp::Reverse(t.tokens));
    let mut tools: Vec<(String, u64)> = arr(usage, "tools")
        .iter()
        .filter_map(|t| Some((t.get("tool")?.as_str()?.to_owned(), n(t, "count"))))
        .collect();
    tools.sort_by_key(|t| std::cmp::Reverse(t.1));
    Usage {
        days,
        totals,
        daily,
        models,
        tasks,
        tools,
        today: today_local(),
    }
}

/// Every day of the period, oldest first, with the days Hermes did not list as empty. `today` is
/// `YYYY-MM-DD`; the period ends with it.
pub fn filled_days(u: &Usage, today: &str) -> Vec<Day> {
    let Some(end) = parse_day(today) else {
        return u.daily.clone();
    };
    (0..u.days as i64)
        .rev()
        .map(|back| {
            let day = format_day(end - back);
            u.daily
                .iter()
                .find(|d| d.day == day)
                .cloned()
                .unwrap_or(Day {
                    day,
                    ..Day::default()
                })
        })
        .collect()
}

/// Days since 1970-01-01 for a `YYYY-MM-DD` date (proleptic Gregorian).
fn parse_day(d: &str) -> Option<i64> {
    let mut it = d.split('-');
    let (y, m, dd): (i64, i64, i64) = (
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&dd) {
        return None;
    }
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

fn format_day(z: i64) -> String {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Today's date (local time) as `YYYY-MM-DD`.
pub fn today_local() -> String {
    // Local time comes from `date`, avoiding a time-zone dependency.
    let out = std::process::Command::new("/bin/date")
        .arg("+%Y-%m-%d")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_owned())
        .filter(|s| parse_day(s).is_some());
    out.unwrap_or_else(|| {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        format_day(secs.div_euclid(86_400))
    })
}

/// "1.2M", "12.3k", "950".
pub fn tokens(n: u64) -> String {
    match n {
        0..=999 => n.to_string(),
        1_000..=999_999 => trim(format!("{:.1}k", n as f64 / 1e3)),
        _ => trim(format!("{:.1}M", n as f64 / 1e6)),
    }
}

fn trim(s: String) -> String {
    s.replace(".0k", "k").replace(".0M", "M")
}

/// "$12.34", "$0.04", "under $0.01", "$0".
pub fn money(c: f64) -> String {
    if c <= 0. {
        "$0".into()
    } else if c < 0.01 {
        "under $0.01".into()
    } else if c < 100. {
        format!("${c:.2}")
    } else {
        format!("${c:.0}")
    }
}

/// Plain words for Hermes's background tasks.
pub fn task_label(task: &str) -> String {
    match task {
        "title_generation" => "Naming sessions".into(),
        "compression" | "context_compression" => "Compressing long conversations".into(),
        "vision" => "Reading images".into(),
        "web_extract" => "Reading web pages".into(),
        "session_search" => "Searching past sessions".into(),
        "skills_hub" => "Skills".into(),
        "approval" => "Checking commands for approval".into(),
        other => other.replace('_', " "),
    }
}

/// The open session's counters, from `session.usage`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionUsage {
    pub model: String,
    pub input: u64,
    pub output: u64,
    pub total: u64,
    pub calls: u64,
    pub cost: Option<f64>,
    /// Hermes's word on the cost: "estimated", "actual", "unknown", …
    pub cost_status: String,
    pub context_used: Option<u64>,
    pub context_max: Option<u64>,
    pub context_percent: Option<u64>,
    pub cache_hit_pct: Option<u64>,
    pub compressions: Option<u64>,
}

/// The gateway's `usage` object (as `session.usage` would answer, and as events carry it).
pub fn session_usage_from(v: &Value) -> SessionUsage {
    let mut u = SessionUsage::default();
    u.apply_live(v);
    u
}

impl SessionUsage {
    /// Takes the stored record's counters and cost (`GET /api/sessions/{id}`).
    pub fn apply_stored(&mut self, v: &Value) {
        self.input = n(v, "input_tokens");
        self.output = n(v, "output_tokens");
        self.total = self.input + self.output;
        self.calls = n(v, "api_call_count");
        let actual = v
            .get("actual_cost_usd")
            .and_then(Value::as_f64)
            .filter(|c| *c > 0.);
        let estimated = v.get("estimated_cost_usd").and_then(Value::as_f64);
        self.cost = actual.or(estimated);
        self.cost_status = if actual.is_some() {
            "actual".into()
        } else {
            s(v, "cost_status")
        };
        if self.model.is_empty() {
            self.model = s(v, "model");
        }
    }

    /// Takes a live `usage` object: context, cache and compressions always; counters only when
    /// they run ahead of the stored ones (mid-turn).
    pub fn apply_live(&mut self, v: &Value) {
        let opt = |k: &str| v.get(k).and_then(Value::as_u64);
        let (input, output, total) = (n(v, "input"), n(v, "output"), n(v, "total"));
        if total.max(input + output) > self.total {
            self.input = input;
            self.output = output;
            self.total = total.max(input + output);
        }
        self.calls = self.calls.max(n(v, "calls"));
        if let Some(c) = v.get("cost_usd").and_then(Value::as_f64) {
            self.cost = Some(c);
            self.cost_status = s(v, "cost_status");
        }
        let model = s(v, "model");
        if !model.is_empty() {
            self.model = model;
        }
        if let Some(p) = opt("context_percent") {
            self.context_percent = Some(p);
            self.context_used = opt("context_used");
            self.context_max = opt("context_max");
        }
        if let Some(h) = opt("cache_hit_pct") {
            self.cache_hit_pct = Some(h);
        }
        if let Some(c) = opt("compressions") {
            self.compressions = Some(c);
        }
    }
}

impl SessionUsage {
    /// One short line for the session header: "12.3k tokens · $0.04 · context 34%". None before
    /// the first call.
    pub fn line(&self) -> Option<String> {
        if self.total == 0 && self.calls == 0 {
            return None;
        }
        let mut parts = vec![format!(
            "{} tokens",
            tokens(self.total.max(self.input + self.output))
        )];
        if let Some(c) = self.cost.filter(|c| *c > 0.) {
            parts.push(money(c));
        }
        if let Some(p) = self.context_percent {
            parts.push(format!("context {p}%"));
        }
        Some(parts.join(" · "))
    }

    /// The detail behind the line, one fact per line, for its tooltip.
    pub fn detail(&self) -> String {
        let mut lines = vec![
            format!("{} in, {} out", tokens(self.input), tokens(self.output)),
            format!("{} model calls", self.calls),
        ];
        if let Some(c) = self.cost {
            let how = match self.cost_status.as_str() {
                "" | "estimated" => "estimated",
                other => other,
            };
            lines.push(format!("{} ({how})", money(c)));
        }
        if let (Some(u), Some(m)) = (self.context_used, self.context_max) {
            lines.push(format!("Context: {} of {}", tokens(u), tokens(m)));
        }
        if let Some(h) = self.cache_hit_pct {
            lines.push(format!("Cache hits: {h}%"));
        }
        if let Some(c) = self.compressions.filter(|c| *c > 0) {
            lines.push(format!("Compressed {c} times"));
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn analytics_become_one_usage() {
        let usage = json!({
            "daily": [{ "day": "2026-12-03", "input_tokens": 1000, "output_tokens": 500, "estimated_cost": 0.02, "sessions": 3 }],
            "by_task": [{ "task": "title_generation", "input_tokens": 60, "output_tokens": 60, "estimated_cost": 0, "api_calls": 6 }],
            "totals": { "total_input": 1000, "total_output": 500, "total_estimated_cost": 0.02, "total_actual_cost": 0, "total_sessions": 3, "total_api_calls": 9 },
            "tools": [{ "tool": "terminal", "count": 5 }, { "tool": "clarify", "count": 10 }]
        });
        let models = json!({ "models": [
            { "model": "a", "provider": "custom", "input_tokens": 60, "output_tokens": 60, "estimated_cost": 0, "sessions": 6, "api_calls": 6 },
            { "model": "a", "provider": "", "input_tokens": 0, "output_tokens": 0, "estimated_cost": 0, "sessions": 10, "api_calls": 0 }
        ]});
        let u = usage_from(&usage, &models, 7);
        assert_eq!(u.totals.cost(), 0.02);
        assert_eq!(u.models.len(), 1, "the empty row is dropped");
        assert_eq!(u.tools[0].0, "clarify");
        let days = filled_days(&u, "2026-12-04");
        assert_eq!(days.len(), 7);
        assert_eq!(days[0].day, "2026-11-28");
        assert_eq!(days[5].tokens, 1500);
        assert_eq!(days[6].tokens, 0);
    }

    #[test]
    fn days_round_trip_across_months_and_leap_years() {
        for d in ["1970-01-01", "2024-02-29", "2026-12-31", "2027-01-01"] {
            assert_eq!(format_day(parse_day(d).unwrap()), d);
        }
        assert_eq!(
            format_day(parse_day("2027-03-01").unwrap() - 1),
            "2027-02-28"
        );
    }

    #[test]
    fn numbers_read_plainly() {
        assert_eq!(tokens(950), "950");
        assert_eq!(tokens(12_340), "12.3k");
        assert_eq!(tokens(2_000_000), "2M");
        assert_eq!(money(0.004), "under $0.01");
        assert_eq!(money(1.5), "$1.50");
        assert_eq!(task_label("title_generation"), "Naming sessions");
    }

    #[test]
    fn a_session_line_shows_tokens_cost_and_context() {
        let s = session_usage_from(
            &json!({ "input": 10000, "output": 2345, "total": 12345, "calls": 3,
            "cost_usd": 0.04, "cost_status": "estimated", "context_percent": 34, "context_used": 68000, "context_max": 200000 }),
        );
        assert_eq!(s.line().unwrap(), "12.3k tokens · $0.04 · context 34%");
        assert!(s.detail().contains("Context: 68k of 200k"));
        assert_eq!(session_usage_from(&json!({})).line(), None);
    }

    #[test]
    fn the_stored_record_gives_cost_and_live_events_give_context() {
        let mut u = SessionUsage::default();
        u.apply_stored(
            &json!({ "input_tokens": 9000, "output_tokens": 1000, "api_call_count": 4,
            "estimated_cost_usd": 0.12, "actual_cost_usd": null, "cost_status": "estimated" }),
        );
        u.apply_live(
            &json!({ "input": 100, "output": 50, "total": 150, "context_percent": 12,
            "context_used": 24000, "context_max": 200000 }),
        );
        assert_eq!(u.line().unwrap(), "10k tokens · $0.12 · context 12%");
        // Mid-turn the live counters run ahead.
        u.apply_live(&json!({ "input": 12000, "output": 1500, "total": 13500 }));
        assert_eq!(u.total, 13500);
        u.apply_stored(&json!({ "input_tokens": 1, "output_tokens": 1, "actual_cost_usd": 0.5 }));
        assert_eq!((u.cost, u.cost_status.as_str()), (Some(0.5), "actual"));
    }
}
