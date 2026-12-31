<div align="center" markdown="1">
  <img alt="Open On GitHub" src="https://github.com/user-attachments/assets/ebef4410-8292-480c-a2c7-ce7217ffc48d">
</div>
<br/><br/>

Open On GitHub
===

English · [简体中文](README.zh-CN.md)

When the open project is a GitHub repository, this plugin adds **Open On Github** and **Open Repository On Github** at the bottom of the file tree menu, and a GitHub icon on the status bar at the bottom of the window:

- **Open On Github** opens the selected file or folder on GitHub. A file uses `blob/<branch>/<path>`, and a folder uses `tree/<branch>/<path>`.
- **Open Repository On Github** and the status bar GitHub icon open the repository home `https://github.com/<owner>/<repo>`.

These entries appear only when the project folder contains `.git` and the `origin` remote, or any remote when there is no `origin`, is on github.com.

## Requirements

| Program | Used for | macOS and Linux | Windows |
| --- | --- | --- | --- |
| git | reading the remote, branch and file path | `xcode-select --install` or `brew install git`, `sudo apt install git` | `winget install --id Git.Git` |
| Winc | running the plugin | 0.4.0 or later | 0.4.0 or later |

The plugin is one native program. Winc downloads the build for the current system when the plugin is installed from the marketplace, Git, a folder or a ZIP. Only github.com is supported.

Community code plugins appear in the marketplace of Winc versions later than 0.4.0.

## Commands

| Command | What it does |
| --- | --- |
| Open On Github | Opens `https://github.com/<owner>/<repo>/blob/<branch>/<path>` for a file, or `tree/<branch>/<path>` for a folder. On a detached HEAD it uses the current commit. |
| Open Repository On Github | Opens the repository home `https://github.com/<owner>/<repo>`. |
| Status bar GitHub icon | Opens the repository home `https://github.com/<owner>/<repo>`. |

Owner and repository are read from `origin`, or from the first github.com remote when `origin` is missing. HTTPS, `git@github.com:owner/repo` and `ssh://` forms are understood, with or without `.git`.

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| Show menu icons | On | Shows an icon before the menu items. Turn it off on the plugin's page in Winc settings to hide them. |

## Data

The program reads the open project path, the selected file or folder path, Git remote names and URLs, the current branch or commit, and the path of that selection inside the repository. It does not store data. It asks Winc to open the resulting `https://github.com/...` address in the system browser, and it does not send repository data to any other service.

## Load the plugin

In Winc, open **Settings → Plugins → Add Plugin → Load Development Plugin** and choose `plugins/open-on-github`. A folder loaded in place does not download the release archives. Build the program and copy it to `.winc-bin/open-on-github`, or `.winc-bin/open-on-github.exe` on Windows:

```sh
cargo build --release --manifest-path plugins/open-on-github/Cargo.toml
mkdir -p plugins/open-on-github/.winc-bin
cp plugins/open-on-github/target/release/open-on-github plugins/open-on-github/.winc-bin/
```

## Known limits

- github.com only. GitHub Enterprise Server and other hosts are not treated as GitHub projects.
- The file link uses the current branch name. If that branch has not been pushed, GitHub may show a missing page.
- Untracked files still produce a GitHub URL from their path in the repository. GitHub shows the page only after the file is committed and pushed.
- The status bar GitHub icon appears after a file is open.
