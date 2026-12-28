//! GitHub URL construction from a repository remote, branch and path.

use std::path::{Path, PathBuf};

/// A folder on this machine or on an SSH host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub path: String,
    pub host: Option<String>,
}

impl Place {
    pub fn local(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            host: None,
        }
    }

    pub fn cwd_json(&self) -> serde_json::Value {
        match &self.host {
            Some(host) => serde_json::json!({
                "remote": { "host": host, "path": self.path }
            }),
            None => serde_json::json!({ "path": self.path }),
        }
    }
}

/// Runs `git` in a folder. The plugin uses Winc for this; tests and `--print` use the local `git`.
pub trait Git {
    fn run(&self, cwd: &Place, args: &[&str]) -> Result<String, String>;
}

/// The selected file or folder, when the action is not the repository home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    pub path: String,
    pub folder: Option<bool>,
}

/// Builds the GitHub URL for the repository, or for `selected` when it is given.
pub fn github_url(
    git: &impl Git,
    workspace: &Place,
    selected: Option<&Selected>,
) -> Result<String, String> {
    require_work_tree(git, workspace)?;
    let repo = require_github_repo(git, workspace)?;

    let Some(selected) = selected else {
        return Ok(repo_home(&repo));
    };

    let (kind, dir, name) = locate(git, workspace, selected)?;
    require_work_tree(git, &dir)
        .map_err(|_| "This path is outside the Git repository.".to_owned())?;

    let root = git_text(git, workspace, &["rev-parse", "--show-toplevel"])?;
    let file_root = git_text(git, &dir, &["rev-parse", "--show-toplevel"])?;
    if !same_path(&root, &file_root) {
        return Err("This path is outside the current project.".to_owned());
    }

    let rel = if kind == Kind::Tree {
        let folder = Place {
            path: selected.path.clone(),
            host: workspace.host.clone(),
        };
        git_text(git, &folder, &["rev-parse", "--show-prefix"])?
            .trim_end_matches('/')
            .to_owned()
    } else {
        let prefix = git_text(git, &dir, &["rev-parse", "--show-prefix"])?;
        format!("{prefix}{name}")
    };

    if rel.is_empty() {
        return Ok(repo_home(&repo));
    }

    let git_ref = current_ref(git, workspace)?;
    Ok(format!(
        "https://github.com/{repo}/{kind}/{}/{}",
        encode_ref(&git_ref),
        encode_path(&rel)
    ))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Blob,
    Tree,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Blob => "blob",
            Self::Tree => "tree",
        })
    }
}

fn locate(
    git: &impl Git,
    workspace: &Place,
    selected: &Selected,
) -> Result<(Kind, Place, String), String> {
    let host = workspace.host.clone();
    let path = selected.path.trim_end_matches(['/', '\\']).to_owned();
    if path.is_empty() {
        return Err("The selected path does not exist.".to_owned());
    }

    let folder = match selected.folder {
        Some(folder) => folder,
        None => git
            .run(
                &Place {
                    path: path.clone(),
                    host: host.clone(),
                },
                &["rev-parse", "--is-inside-work-tree"],
            )
            .is_ok(),
    };

    if folder {
        Ok((
            Kind::Tree,
            Place {
                path: path.clone(),
                host,
            },
            String::new(),
        ))
    } else {
        let parent =
            parent_path(&path).ok_or_else(|| "The selected path does not exist.".to_owned())?;
        let name =
            file_name(&path).ok_or_else(|| "The selected path does not exist.".to_owned())?;
        Ok((Kind::Blob, Place { path: parent, host }, name))
    }
}

fn require_work_tree(git: &impl Git, place: &Place) -> Result<(), String> {
    git.run(place, &["rev-parse", "--is-inside-work-tree"])
        .map(|_| ())
        .map_err(|_| "This folder is not a Git repository.".to_owned())
}

fn require_github_repo(git: &impl Git, workspace: &Place) -> Result<String, String> {
    let url = github_remote_url(git, workspace)
        .ok_or_else(|| "This repository has no GitHub remote.".to_owned())?;
    github_repo(&url).ok_or_else(|| "The remote is not a github.com repository.".to_owned())
}

fn github_remote_url(git: &impl Git, workspace: &Place) -> Option<String> {
    let remotes = git.run(workspace, &["remote"]).ok()?;
    let names: Vec<&str> = remotes
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();

    if names.contains(&"origin") {
        if let Ok(url) = git.run(workspace, &["remote", "get-url", "origin"]) {
            let url = url.trim().to_owned();
            if !url.is_empty() {
                return Some(url);
            }
        }
    }

    for name in names {
        if name == "origin" {
            continue;
        }
        if let Ok(url) = git.run(workspace, &["remote", "get-url", name]) {
            let url = url.trim().to_owned();
            if github_repo(&url).is_some() {
                return Some(url);
            }
        }
    }
    None
}

fn current_ref(git: &impl Git, workspace: &Place) -> Result<String, String> {
    if let Ok(branch) = git.run(workspace, &["symbolic-ref", "--short", "-q", "HEAD"]) {
        let branch = branch.trim();
        if !branch.is_empty() {
            return Ok(branch.to_owned());
        }
    }
    let sha = git
        .run(workspace, &["rev-parse", "-q", "--verify", "HEAD"])
        .map_err(|_| "This repository has no commits yet.".to_owned())?;
    let sha = sha.trim();
    if sha.is_empty() {
        Err("This repository has no commits yet.".to_owned())
    } else {
        Ok(sha.to_owned())
    }
}

fn git_text(git: &impl Git, place: &Place, args: &[&str]) -> Result<String, String> {
    git.run(place, args)
        .map(|text| text.trim_end_matches(['\r', '\n']).to_owned())
}

fn repo_home(repo: &str) -> String {
    format!("https://github.com/{repo}")
}

/// Returns `owner/repo` when `url` is a github.com remote.
pub fn github_repo(url: &str) -> Option<String> {
    let url = url.trim().trim_end_matches('/');
    let url = url
        .strip_suffix(".git")
        .unwrap_or(url)
        .trim_end_matches('/');
    let rest = strip_github_prefix(url)?;
    let rest = rest.strip_prefix(':').or_else(|| rest.strip_prefix('/'))?;
    let mut parts = rest.split('/');
    let owner = parts.next().filter(|part| !part.is_empty())?;
    let repo = parts.next().filter(|part| !part.is_empty())?;
    if parts.next().is_some() {
        return None;
    }
    if owner.contains(':') || repo.contains(':') {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

fn strip_github_prefix(url: &str) -> Option<&str> {
    let lower = url.to_ascii_lowercase();
    let host = ["ssh.github.com", "www.github.com", "github.com"]
        .into_iter()
        .find_map(|name| {
            lower.find(name).and_then(|at| {
                let boundary = at == 0 || matches!(lower.as_bytes()[at - 1], b'@' | b'/' | b':');
                boundary.then_some((at, name.len()))
            })
        })?;
    let (at, len) = host;
    let before = &url[..at];
    if !valid_remote_prefix(before) {
        return None;
    }
    let after = &url[at + len..];
    if let Some(port) = after.strip_prefix(':') {
        let digits = port.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return Some(after);
        }
        return Some(&after[1 + digits..]);
    }
    Some(after)
}

fn valid_remote_prefix(before: &str) -> bool {
    if before.is_empty() {
        return true;
    }
    let before = before.strip_suffix('@').unwrap_or(before);
    if before.is_empty() {
        return false;
    }
    if let Some((scheme, rest)) = before.split_once("://") {
        if scheme.is_empty()
            || !scheme
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
            || !scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        {
            return false;
        }
        return rest.is_empty() || rest.chars().all(|c| c != '/' && c != '@');
    }
    !before.contains('/') && !before.contains(':')
}

/// Percent-encodes a branch or commit, keeping `/`.
pub fn encode_ref(value: &str) -> String {
    encode(value, true)
}

/// Percent-encodes each path segment.
pub fn encode_path(value: &str) -> String {
    value
        .split('/')
        .map(|part| encode(part, false))
        .collect::<Vec<_>>()
        .join("/")
}

fn encode(value: &str, keep_slash: bool) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b'/' if keep_slash => out.push('/'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn parent_path(path: &str) -> Option<String> {
    let path = Path::new(path);
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(|parent| parent.to_string_lossy().into_owned())
        .or_else(|| {
            path.parent()
                .map(|_| "/".to_owned())
                .filter(|_| path.as_os_str() != "/")
        })
}

fn file_name(path: &str) -> Option<String> {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

fn same_path(left: &str, right: &str) -> bool {
    let left = normalize_path(left);
    let right = normalize_path(right);
    if cfg!(windows) {
        left.eq_ignore_ascii_case(&right)
    } else {
        left == right
    }
}

fn normalize_path(path: &str) -> String {
    let trimmed = path.trim().trim_end_matches(['/', '\\']);
    if cfg!(windows) {
        trimmed.replace('/', "\\")
    } else {
        trimmed.to_owned()
    }
}

/// Local `git` for `--print` and `--selftest`.
pub struct LocalGit;

impl Git for LocalGit {
    fn run(&self, cwd: &Place, args: &[&str]) -> Result<String, String> {
        if cwd.host.is_some() {
            return Err("Local git cannot run on an SSH host.".to_owned());
        }
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&cwd.path)
            .args(args)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    }
}

/// Resolves a possibly relative path against `root`.
pub fn absolute_path(root: &str, path: &str) -> String {
    let candidate = PathBuf::from(path);
    if candidate.is_absolute() {
        path.to_owned()
    } else {
        Path::new(root).join(path).to_string_lossy().into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct MapGit {
        replies: HashMap<String, Result<String, String>>,
    }

    impl Git for MapGit {
        fn run(&self, cwd: &Place, args: &[&str]) -> Result<String, String> {
            let key = format!("{} {}", cwd.path, args.join(" "));
            self.replies
                .get(&key)
                .cloned()
                .unwrap_or_else(|| Err(format!("unexpected git {key}")))
        }
    }

    #[test]
    fn parses_github_remotes() {
        for url in [
            "https://github.com/jaywcjlove/winc-open-on-github.git",
            "https://github.com/jaywcjlove/winc-open-on-github",
            "https://www.github.com/jaywcjlove/winc-open-on-github.git",
            "git@github.com:jaywcjlove/winc-open-on-github.git",
            "ssh://git@github.com/jaywcjlove/winc-open-on-github.git",
            "ssh://git@ssh.github.com:443/jaywcjlove/winc-open-on-github.git",
            "https://github.com/jaywcjlove/winc-open-on-github/",
        ] {
            assert_eq!(
                github_repo(url).as_deref(),
                Some("jaywcjlove/winc-open-on-github"),
                "{url}"
            );
        }
        assert_eq!(
            github_repo("https://gitlab.com/jaywcjlove/winc-open-on-github.git"),
            None
        );
        assert_eq!(github_repo("https://github.com/jaywcjlove"), None);
    }

    #[test]
    fn encodes_refs_and_paths() {
        assert_eq!(encode_ref("feature/login"), "feature/login");
        assert_eq!(encode_ref("feat ure"), "feat%20ure");
        assert_eq!(encode_path("docs/a b.md"), "docs/a%20b.md");
        assert_eq!(encode_path("你好.md"), "%E4%BD%A0%E5%A5%BD.md");
    }

    #[test]
    fn missing_origin_falls_back_to_another_github_remote() {
        let git = MapGit {
            replies: HashMap::from([
                (
                    "/repo rev-parse --is-inside-work-tree".into(),
                    Ok("true\n".into()),
                ),
                ("/repo remote".into(), Ok("upstream\nbackup\n".into())),
                (
                    "/repo remote get-url upstream".into(),
                    Ok("https://github.com/jaywcjlove/winc-open-on-github.git\n".into()),
                ),
            ]),
        };
        let url = github_url(&git, &Place::local("/repo"), None).unwrap();
        assert_eq!(url, "https://github.com/jaywcjlove/winc-open-on-github");
    }

    #[test]
    fn origin_is_used_when_it_exists() {
        let git = MapGit {
            replies: HashMap::from([
                (
                    "/repo rev-parse --is-inside-work-tree".into(),
                    Ok("true\n".into()),
                ),
                ("/repo remote".into(), Ok("origin\nupstream\n".into())),
                (
                    "/repo remote get-url origin".into(),
                    Ok("git@github.com:jaywcjlove/winc-open-on-github.git\n".into()),
                ),
            ]),
        };
        let url = github_url(&git, &Place::local("/repo"), None).unwrap();
        assert_eq!(url, "https://github.com/jaywcjlove/winc-open-on-github");
    }

    fn temp_repo() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "open-on-github-{}-{}-{}",
            std::process::id(),
            stamp,
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("docs")).unwrap();
        git(&dir, &["init", "-b", "master"]);
        git(&dir, &["config", "user.email", "plugin@example.com"]);
        git(&dir, &["config", "user.name", "Plugin"]);
        fs::write(dir.join("readme.md"), "readme\n").unwrap();
        fs::write(dir.join("docs").join("a b.md"), "doc\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-m", "init"]);
        dir
    }

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    #[test]
    fn builds_file_folder_and_fallback_urls() {
        let dir = temp_repo();
        git(
            &dir,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/jaywcjlove/winc-open-on-github.git",
            ],
        );
        let root = dir.to_string_lossy().into_owned();
        let workspace = Place::local(root.clone());
        let runner = LocalGit;

        assert_eq!(
            github_url(&runner, &workspace, None).unwrap(),
            "https://github.com/jaywcjlove/winc-open-on-github"
        );

        let file = Selected {
            path: dir.join("readme.md").to_string_lossy().into_owned(),
            folder: Some(false),
        };
        assert_eq!(
            github_url(&runner, &workspace, Some(&file)).unwrap(),
            "https://github.com/jaywcjlove/winc-open-on-github/blob/master/readme.md"
        );

        let spaced = Selected {
            path: dir
                .join("docs")
                .join("a b.md")
                .to_string_lossy()
                .into_owned(),
            folder: Some(false),
        };
        assert_eq!(
            github_url(&runner, &workspace, Some(&spaced)).unwrap(),
            "https://github.com/jaywcjlove/winc-open-on-github/blob/master/docs/a%20b.md"
        );

        let folder = Selected {
            path: dir.join("docs").to_string_lossy().into_owned(),
            folder: Some(true),
        };
        assert_eq!(
            github_url(&runner, &workspace, Some(&folder)).unwrap(),
            "https://github.com/jaywcjlove/winc-open-on-github/tree/master/docs"
        );

        git(&dir, &["remote", "remove", "origin"]);
        git(
            &dir,
            &[
                "remote",
                "add",
                "upstream",
                "git@github.com:jaywcjlove/winc-open-on-github.git",
            ],
        );
        assert_eq!(
            github_url(&runner, &workspace, None).unwrap(),
            "https://github.com/jaywcjlove/winc-open-on-github"
        );

        let _ = fs::remove_dir_all(dir);
    }
}
