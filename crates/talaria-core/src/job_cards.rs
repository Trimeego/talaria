//! Scheduled-job results in a project's sidebar area: lightweight dashboards. A job belongs to a
//! project when its working folder is inside one of the project's folders; Hermes writes a job's
//! working folder on each run's session row as its `cwd`. The latest finished run of each job shows,
//! marked for attention, until dismissed. A newer run of the same job replaces it; a dismissed run
//! never shows again (only a later one does).

use std::collections::BTreeMap;

use crate::app::SessionRow;

/// The job a run belongs to. Hermes names a run's session `cron_<job id>_<YYYYmmdd>_<HHMMSS>`;
/// a run whose session was renamed (compression) falls back to its title.
pub fn job_key(row: &SessionRow) -> String {
    let parsed = row.session_id.strip_prefix("cron_").and_then(|rest| {
        let (head, time) = rest.rsplit_once('_')?;
        let (job, date) = head.rsplit_once('_')?;
        let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
        (digits(date, 8) && digits(time, 6) && !job.is_empty()).then(|| job.to_owned())
    });
    parsed.unwrap_or_else(|| format!("title:{}", row.title))
}

/// A run's title until Hermes gives it one, in the words Hermes uses: the task's name and when it
/// started (`local`: month 1–12, day, hour, minute).
pub fn run_title(task: &str, local: (u32, u32, u32, u32)) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (month, day, hour, minute) = local;
    let name: Vec<&str> = task.split_whitespace().collect();
    let name: String = name.join(" ").chars().take(60).collect();
    let name = match name.trim() {
        "" => "Scheduled task",
        n => n,
    };
    let month = MONTHS[(month.clamp(1, 12) - 1) as usize];
    format!("{name} · {month} {day:02} {hour:02}:{minute:02}")
}

/// The cards to show for a project with these folders: one per job, its newest finished run, newest
/// first, leaving out a run the user dismissed. `dismissed` maps a job to the run dismissed last.
pub fn cards<'a>(
    scheduled: &'a [SessionRow],
    folders: &[String],
    dismissed: &BTreeMap<String, String>,
) -> Vec<&'a SessionRow> {
    let mut newest: BTreeMap<String, &SessionRow> = BTreeMap::new();
    for r in scheduled {
        let inside = r
            .cwd
            .as_deref()
            .is_some_and(|c| folders.iter().any(|f| talaria_rex::is_under(c, f)));
        if !r.is_scheduled() || r.running || !inside {
            continue;
        }
        let at = |r: &SessionRow| r.last_active_at.unwrap_or(0.0);
        let key = job_key(r);
        match newest.get(&key) {
            Some(old) if at(old) >= at(r) => {}
            _ => {
                newest.insert(key, r);
            }
        }
    }
    let mut out: Vec<&SessionRow> = newest
        .into_iter()
        .filter(|(job, r)| dismissed.get(job) != Some(&r.session_id))
        .map(|(_, r)| r)
        .collect();
    out.sort_by(|a, b| {
        b.last_active_at
            .unwrap_or(0.0)
            .total_cmp(&a.last_active_at.unwrap_or(0.0))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, title: &str, cwd: &str, at: f64) -> SessionRow {
        SessionRow {
            session_id: id.into(),
            title: title.into(),
            preview: None,
            last_reply: None,
            model: None,
            cwd: Some(cwd.into()),
            running: false,
            pinned: false,
            last_active_at: Some(at),
            message_count: 2,
            source: Some("cron".into()),
        }
    }

    #[test]
    fn a_running_run_is_titled_as_hermes_will() {
        assert_eq!(
            run_title("Morning  Report", (12, 4, 9, 5)),
            "Morning Report · Dec 04 09:05"
        );
        assert_eq!(
            run_title(" ", (1, 1, 0, 0)),
            "Scheduled task · Jan 01 00:00"
        );
    }

    #[test]
    fn a_run_names_its_job() {
        let r = run("cron_a1b2c3_20261202_070000", "Health check", "/w", 1.0);
        assert_eq!(job_key(&r), "a1b2c3");
        let renamed = run("20261202_070512_9f3e", "Health check", "/w", 1.0);
        assert_eq!(job_key(&renamed), "title:Health check");
    }

    #[test]
    fn the_newest_run_per_job_shows_until_dismissed_and_a_newer_run_comes_back() {
        let rows = vec![
            run("cron_hc_20261201_070000", "Health check", "/w/kraft", 10.0),
            run(
                "cron_hc_20261202_070000",
                "Health check",
                "/w/kraft/api",
                20.0,
            ),
            run("cron_bk_20261202_060000", "Backups", "/w/kraft", 15.0),
            run("cron_xx_20261202_060000", "Elsewhere", "/w/atlas", 30.0),
        ];
        let folders = vec!["/w/kraft".to_owned()];
        let mut dismissed = BTreeMap::new();
        let ids = |d: &BTreeMap<String, String>| {
            cards(&rows, &folders, d)
                .iter()
                .map(|r| r.session_id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ids(&dismissed),
            ["cron_hc_20261202_070000", "cron_bk_20261202_060000"]
        );
        dismissed.insert("hc".to_owned(), "cron_hc_20261202_070000".to_owned());
        assert_eq!(ids(&dismissed), ["cron_bk_20261202_060000"]);
        // The next morning's run replaces the dismissed one.
        let mut rows = rows;
        rows.push(run(
            "cron_hc_20261203_070000",
            "Health check",
            "/w/kraft",
            40.0,
        ));
        let shown: Vec<_> = cards(&rows, &folders, &dismissed)
            .iter()
            .map(|r| r.session_id.clone())
            .collect();
        assert_eq!(
            shown,
            ["cron_hc_20261203_070000", "cron_bk_20261202_060000"]
        );
        // A run still going does not show; the last finished one does.
        rows.push(SessionRow {
            running: true,
            ..run("cron_bk_20261203_060000", "Backups", "/w/kraft", 50.0)
        });
        assert_eq!(cards(&rows, &folders, &dismissed).len(), 2);
    }
}
