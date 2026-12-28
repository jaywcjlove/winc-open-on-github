mod github;
mod protocol;

use github::{absolute_path, github_url, Git, LocalGit, Place, Selected};
use protocol::{prepare_stdio, serve, Host, Incoming};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const RUN_TIMEOUT: Duration = Duration::from_secs(15);

fn main() {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("--selftest") => process::exit(selftest()),
        Some("--print") => {
            let path = args.next();
            process::exit(print_url(path.as_deref()));
        }
        Some(flag) => {
            eprintln!("unknown argument: {flag}");
            process::exit(2);
        }
        None => {
            prepare_stdio();
            run_plugin();
        }
    }
}

fn run_plugin() {
    let state = Arc::new(Mutex::new(State::default()));
    let host = Host::stdio();
    serve(&host, {
        let state = state.clone();
        move |host, incoming| match incoming {
            Incoming::Notification { method, params } => {
                handle_notification(host, &state, &method, params);
                true
            }
            Incoming::Request { id, method, .. } => {
                host.respond(&id, Err((-32601, format!("Unknown method {method}"))));
                true
            }
            Incoming::Exit => false,
        }
    });
}

#[derive(Default)]
struct State {
    workspace: Option<Place>,
}

fn handle_notification(host: &Host, state: &Mutex<State>, method: &str, params: Value) {
    match method {
        "winc/initialize" => {
            state.lock().unwrap().workspace = place_from(&params["workspace"]);
        }
        "winc/workspaceChanged" => {
            state.lock().unwrap().workspace = place_from(&params);
        }
        "winc/action" => {
            let workspace = state.lock().unwrap().workspace.clone();
            if let Err(message) = open_action(host, workspace.as_ref(), &params) {
                notify_error(host, &message);
            }
        }
        _ => {}
    }
}

fn open_action(host: &Host, workspace: Option<&Place>, params: &Value) -> Result<(), String> {
    let action = params["action"].as_str().unwrap_or_default();
    let context = &params["context"];
    let workspace = workspace
        .cloned()
        .or_else(|| place_from(context))
        .ok_or_else(|| "No project folder is open.".to_owned())?;
    let git = HostGit { host: host.clone() };

    let selected = if action == "open-repo" {
        None
    } else if action == "open-file" {
        Some(selected_from(context, &workspace)?)
    } else {
        return Err(format!("Unknown action {action}."));
    };

    let url = github_url(&git, &workspace, selected.as_ref())?;
    if url.len() > 2048 {
        return Err("The GitHub URL is too long.".to_owned());
    }
    host.notify("winc/openUrl", json!({ "url": url }));
    Ok(())
}

fn selected_from(context: &Value, workspace: &Place) -> Result<Selected, String> {
    let path = context["path"]
        .as_str()
        .or_else(|| context["remote"]["path"].as_str())
        .ok_or_else(|| "No file or folder is selected.".to_owned())?;
    let folder = match context["target"].as_str() {
        Some("folder") => Some(true),
        Some("file" | "editor" | "tab") => Some(false),
        _ => None,
    };
    Ok(Selected {
        path: if workspace.host.is_some() {
            path.to_owned()
        } else {
            absolute_path(&workspace.path, path)
        },
        folder,
    })
}

fn place_from(value: &Value) -> Option<Place> {
    if let (Some(host), Some(path)) = (
        value["remote"]["host"].as_str(),
        value["remote"]["path"].as_str(),
    ) {
        return Some(Place {
            path: path.to_owned(),
            host: Some(host.to_owned()),
        });
    }
    value["path"].as_str().map(Place::local)
}

fn notify_error(host: &Host, message: &str) {
    host.notify(
        "winc/notify",
        json!({ "message": message, "level": "error" }),
    );
}

struct HostGit {
    host: Host,
}

impl Git for HostGit {
    fn run(&self, cwd: &Place, args: &[&str]) -> Result<String, String> {
        let mut argv = vec!["git".to_owned(), "-C".to_owned(), cwd.path.clone()];
        argv.extend(args.iter().map(|arg| (*arg).to_owned()));
        let reply = self.host.request(
            "winc/run",
            json!({
                "argv": argv,
                "cwd": cwd.cwd_json(),
                "timeout": 15
            }),
            RUN_TIMEOUT,
        )?;
        if reply["timedOut"].as_bool() == Some(true) {
            return Err("git timed out.".to_owned());
        }
        let code = reply["code"].as_i64().unwrap_or(1);
        if code != 0 {
            return Err(reply["stderr"].as_str().unwrap_or("git failed.").to_owned());
        }
        Ok(reply["stdout"].as_str().unwrap_or_default().to_owned())
    }
}

fn print_url(path: Option<&str>) -> i32 {
    let root = env::current_dir()
        .ok()
        .and_then(|dir| dir.to_str().map(str::to_owned))
        .unwrap_or_else(|| ".".to_owned());
    let workspace = Place::local(root.clone());
    let selected = path.map(|path| Selected {
        path: absolute_path(&root, path),
        folder: fs::metadata(absolute_path(&root, path))
            .ok()
            .map(|meta| meta.is_dir()),
    });
    match github_url(&LocalGit, &workspace, selected.as_ref()) {
        Ok(url) => {
            println!("{url}");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    }
}

fn selftest() -> i32 {
    match run_selftest() {
        Ok(()) => {
            println!("selftest passed");
            0
        }
        Err(message) => {
            eprintln!("{message}");
            1
        }
    }
}

fn run_selftest() -> Result<(), String> {
    let dir = temp_dir()?;
    let result = (|| {
        git(&dir, &["init", "-b", "master"])?;
        git(&dir, &["config", "user.email", "plugin@example.com"])?;
        git(&dir, &["config", "user.name", "Plugin"])?;
        fs::create_dir_all(dir.join("docs")).map_err(|error| error.to_string())?;
        fs::write(dir.join("readme.md"), "readme\n").map_err(|error| error.to_string())?;
        fs::write(dir.join("docs").join("note.md"), "note\n").map_err(|error| error.to_string())?;
        git(&dir, &["add", "."])?;
        git(&dir, &["commit", "-m", "init"])?;
        git(
            &dir,
            &[
                "remote",
                "add",
                "origin",
                "https://github.com/jaywcjlove/winc-open-on-github.git",
            ],
        )?;

        expect_print(
            &dir,
            None,
            "https://github.com/jaywcjlove/winc-open-on-github",
        )?;
        expect_print(
            &dir,
            Some("readme.md"),
            "https://github.com/jaywcjlove/winc-open-on-github/blob/master/readme.md",
        )?;
        expect_print(
            &dir,
            Some("docs"),
            "https://github.com/jaywcjlove/winc-open-on-github/tree/master/docs",
        )?;

        git(&dir, &["remote", "remove", "origin"])?;
        git(
            &dir,
            &[
                "remote",
                "add",
                "upstream",
                "git@github.com:jaywcjlove/winc-open-on-github.git",
            ],
        )?;
        expect_print(
            &dir,
            None,
            "https://github.com/jaywcjlove/winc-open-on-github",
        )?;
        Ok(())
    })();
    let _ = fs::remove_dir_all(&dir);
    result
}

fn temp_dir() -> Result<PathBuf, String> {
    let dir = env::temp_dir().join(format!(
        "open-on-github-selftest-{}-{}",
        process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    Ok(dir)
}

fn git(dir: &std::path::Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("git {args:?} failed"))
    }
}

fn expect_print(dir: &std::path::Path, path: Option<&str>, expected: &str) -> Result<(), String> {
    let exe = env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(exe);
    command.arg("--print").current_dir(dir);
    if let Some(path) = path {
        command.arg(path);
    }
    let output = command.output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let actual = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if actual == expected {
        Ok(())
    } else {
        Err(format!("expected {expected}, got {actual}"))
    }
}
