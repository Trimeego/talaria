//! Branch lanes: a git worktree for a branch, beside its repo, so several branches are worked on at
//! once without sharing a checkout. Hermes lists each worktree as a lane of its repo, labelled with the
//! worktree's folder name, once a session there has a message (an empty one is not listed).
//!
//! Git runs here with no terminal prompt, no stdin and a fixed PATH. Nothing is forced: a branch
//! checked out elsewhere is refused, and removing a worktree with changes is refused by git itself.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where git is looked for: the system's, then Homebrew's.
const PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin";

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("PATH", PATH)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Could not run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err
            .lines()
            .map(|l| {
                l.trim_start_matches("fatal: ")
                    .trim_start_matches("error: ")
            })
            .find(|l| !l.trim().is_empty())
            .unwrap_or("git failed");
        Err(line.to_owned())
    }
}

/// A branch name as a folder name part: `feature/retry` → `feature-retry`.
pub fn slug(branch: &str) -> String {
    let s: String = branch
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    s.trim_matches(|c| c == '-' || c == '.').to_owned()
}

/// The new worktree's folder: beside the repo, `<repo>-<branch>`, with `-2`, `-3`… when taken.
pub fn folder_for(repo: &Path, branch: &str, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let parent = repo.parent()?;
    let name = repo.file_name()?.to_string_lossy();
    let base = format!("{name}-{}", slug(branch));
    (1..100)
        .map(|n| {
            if n == 1 {
                parent.join(&base)
            } else {
                parent.join(format!("{base}-{n}"))
            }
        })
        .find(|p| !exists(p))
}

/// The folder a branch is checked out in, from `git worktree list --porcelain`.
pub fn checked_out_in(porcelain: &str, branch: &str) -> Option<String> {
    let want = format!("branch refs/heads/{branch}");
    let mut path = None;
    for line in porcelain.lines() {
        if let Some(p) = line.strip_prefix("worktree ") {
            path = Some(p.to_owned());
        } else if line == want {
            return path;
        }
    }
    None
}

/// Makes a worktree for `branch` beside `repo` and returns its folder. An existing local branch is
/// checked out there; one only on `origin` is tracked; a new name branches from the repo's HEAD.
pub fn add(repo: &Path, branch: &str) -> Result<PathBuf, String> {
    let branch = branch.trim();
    if branch.is_empty() {
        return Err("Name the branch.".into());
    }
    git(repo, &["check-ref-format", "--branch", branch])
        .map_err(|_| format!("“{branch}” is not a valid branch name."))?;
    let list = git(repo, &["worktree", "list", "--porcelain"])?;
    if let Some(at) = checked_out_in(&list, branch) {
        let name = Path::new(&at)
            .file_name()
            .map_or(at.clone(), |n| n.to_string_lossy().into_owned());
        return Err(format!("{branch} is already checked out in {name}."));
    }
    let folder = folder_for(repo, branch, |p| p.exists())
        .ok_or("Could not find a free folder name beside the repo.")?;
    let path = folder.to_string_lossy().into_owned();
    let local = git(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ],
    )
    .is_ok();
    let remote = format!("origin/{branch}");
    let on_origin = !local
        && git(
            repo,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("refs/remotes/{remote}"),
            ],
        )
        .is_ok();
    if local {
        git(repo, &["worktree", "add", "--quiet", &path, branch])?;
    } else if on_origin {
        git(
            repo,
            &[
                "worktree", "add", "--quiet", "--track", "-b", branch, &path, &remote,
            ],
        )?;
    } else {
        git(repo, &["worktree", "add", "--quiet", "-b", branch, &path])?;
    }
    Ok(folder)
}

/// Removes a worktree's folder (its branch stays). Refused when it has changes not committed.
pub fn remove(worktree: &Path) -> Result<(), String> {
    let status = git(worktree, &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        return Err("This worktree has changes that are not committed; it was kept.".into());
    }
    // Run from the main checkout: the repo holding the shared git folder.
    let common = git(
        worktree,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let main = Path::new(common.trim())
        .parent()
        .ok_or("Could not find the repo this worktree belongs to.")?
        .to_path_buf();
    // Git answers with the real path (/private/var for /var); compare like with like.
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if real(&main) == real(worktree) {
        return Err("This is the repo's main checkout, not a worktree.".into());
    }
    git(&main, &["worktree", "remove", &worktree.to_string_lossy()])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_come_from_the_repo_and_branch() {
        assert_eq!(slug("feature/retry jitter"), "feature-retry-jitter");
        assert_eq!(slug("-x-"), "x");
        let repo = Path::new("/code/kraft");
        assert_eq!(
            folder_for(repo, "feature/retry", |_| false).unwrap(),
            Path::new("/code/kraft-feature-retry")
        );
        let taken = |p: &Path| p == Path::new("/code/kraft-fix");
        assert_eq!(
            folder_for(repo, "fix", taken).unwrap(),
            Path::new("/code/kraft-fix-2")
        );
    }

    #[test]
    fn a_branch_checked_out_elsewhere_is_found() {
        let list = "worktree /code/kraft\nHEAD abc\nbranch refs/heads/main\n\nworktree /code/kraft-fix\nHEAD def\nbranch refs/heads/fix\n\nworktree /code/kraft-x\nHEAD 123\ndetached\n";
        assert_eq!(
            checked_out_in(list, "fix").as_deref(),
            Some("/code/kraft-fix")
        );
        assert_eq!(checked_out_in(list, "main").as_deref(), Some("/code/kraft"));
        assert_eq!(checked_out_in(list, "fi"), None);
    }

    /// A throwaway repo in the temp folder (made-up names), removed when dropped.
    struct Sandbox(PathBuf);
    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sandbox(name: &str) -> (Sandbox, PathBuf) {
        let base = std::env::temp_dir().join(format!("talaria-wt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let repo = base.join("kraft");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]).unwrap();
        git(
            &repo,
            &[
                "-c",
                "user.name=demo",
                "-c",
                "user.email=demo@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "init",
            ],
        )
        .unwrap();
        (Sandbox(base), repo)
    }

    #[test]
    fn a_lane_is_added_beside_the_repo_and_removed_only_when_clean() {
        let (_s, repo) = sandbox("add");
        let wt = add(&repo, "feature/retry").unwrap();
        assert_eq!(wt.file_name().unwrap(), "kraft-feature-retry");
        assert!(wt.join(".git").exists());
        // The same branch again is refused, naming where it is.
        let again = add(&repo, "feature/retry").unwrap_err();
        assert!(again.contains("kraft-feature-retry"), "{again}");
        assert!(add(&repo, "main")
            .unwrap_err()
            .contains("already checked out"));
        assert!(add(&repo, "bad..name").unwrap_err().contains("not a valid"));
        // An existing branch not checked out anywhere gets a worktree.
        git(&repo, &["branch", "old"]).unwrap();
        assert!(add(&repo, "old").unwrap().ends_with("kraft-old"));
        // Changes keep a worktree; clean, it goes, and its branch stays.
        std::fs::write(wt.join("notes.txt"), "draft").unwrap();
        assert!(remove(&wt).unwrap_err().contains("not committed"));
        assert!(wt.exists());
        std::fs::remove_file(wt.join("notes.txt")).unwrap();
        remove(&wt).unwrap();
        assert!(!wt.exists());
        assert!(git(
            &repo,
            &["rev-parse", "--verify", "refs/heads/feature/retry"]
        )
        .is_ok());
        assert!(remove(&repo).unwrap_err().contains("main checkout"));
    }
}
