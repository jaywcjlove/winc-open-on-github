# Changelog

## 1.4.0

- Add Open Repository On Github below Open On Github in the context menus. It opens the repository home page.
- Add the Show menu icons setting. Turn it off to hide the icons before the menu items.
- Translate the menu items and the status bar tooltip into Simplified Chinese.

## 1.3.1

- Statically link the Windows C runtime, so the program starts without the Visual C++ redistributable.

## 1.3.0

- Run one native program on macOS, Linux and Windows instead of shell and PowerShell scripts.
- Read Git remotes through Winc, including a repository that has no `origin`.
- Require Winc 0.4.0 or later. Community code plugins appear in the marketplace of Winc versions later than 0.4.0.

## 1.2.3

- Change the plugin ID to `jaywcjlove.open-on-github`.
- Run the Windows commands with `-ExecutionPolicy Bypass`, so the scripts start when the default policy blocks `.ps1` files.
- When `origin` is missing, keep looking through the other remotes on Windows PowerShell 5.1.
- Document that the status bar GitHub icon appears after a file is open.

## 1.2.2

- Move the plugin into `plugins/open-on-github` for Winc Registry.

## 1.2.1

- Keep one file tree item, Open On Github, because Open In Default Browser opened the same page.

## 1.2.0

- The status bar GitHub button always opens the repository home page.
- File tree menu items open the selected file or folder page, such as `blob/<branch>/docs/feedback.zh.md`.

## 1.1.0

- Open the selected file or folder on GitHub from the file tree, tab and editor menus.
- Open On Github uses the selected path, such as `blob/<branch>/docs/feedback.zh.md`, instead of the repository home.
- Add a GitHub icon button to the status bar. It opens the current file.

## 1.0.0

- Show file menu items only for GitHub projects.
- Open In Default Browser opens the selected file on GitHub.
- Open On Github, at the bottom of the file menu, opens the repository home page.
