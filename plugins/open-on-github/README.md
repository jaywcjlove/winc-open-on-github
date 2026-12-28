<div align="center" markdown="1">
  <img alt="Open On GitHub" src="https://github.com/user-attachments/assets/ebef4410-8292-480c-a2c7-ce7217ffc48d">
</div>
<br/><br/>

Open On GitHub
===

English · [简体中文](README.zh-CN.md)

When the open project is a GitHub repository, this plugin adds **Open On Github** at the bottom of the file tree menu, and a GitHub icon on the status bar and on the file tree header:

- **Open On Github** opens the selected file or folder on GitHub. A file uses `blob/<branch>/<path>`, and a folder uses `tree/<branch>/<path>`.
- The GitHub icon opens the repository home `https://github.com/<owner>/<repo>`. When no file is open, use the icon on the file tree header. After a file is open, the status bar also shows this icon.

These entries appear only when the project folder contains `.git` and the `origin` remote, or any remote when there is no `origin`, is on github.com.

## Requirements

| Program | Used for | macOS and Linux | Windows |
| --- | --- | --- | --- |
| git | reading the remote, branch and file path | `xcode-select --install` or `brew install git`, `sudo apt install git` | `winget install --id Git.Git` |
| sh | running the commands | included | not needed |
| PowerShell | running the commands | not needed | included in Windows |

On Linux, opening the browser uses `xdg-open`. Only github.com is supported.

## Commands

| Command | What it does |
| --- | --- |
| Open On Github | Opens `https://github.com/<owner>/<repo>/blob/<branch>/<path>` for a file, or `tree/<branch>/<path>` for a folder. On a detached HEAD it uses the current commit. |
| GitHub icon | Opens the repository home `https://github.com/<owner>/<repo>`. |

Owner and repository are read from `origin`, or from the first github.com remote when `origin` is missing. HTTPS, `git@github.com:owner/repo` and `ssh://` forms are understood, with or without `.git`.

## Load the plugin

In Winc, open **Settings → Plugins → Add Plugin → Load Development Plugin** and choose `plugins/open-on-github`.

## Known limits

- github.com only. GitHub Enterprise Server and other hosts are not treated as GitHub projects.
- The file link uses the current branch name. If that branch has not been pushed, GitHub may show a missing page.
- Untracked files still produce a GitHub URL from their path in the repository. GitHub shows the page only after the file is committed and pushed.
- The status bar GitHub icon appears after a file is open. When no file is open, use the GitHub icon on the file tree header.
