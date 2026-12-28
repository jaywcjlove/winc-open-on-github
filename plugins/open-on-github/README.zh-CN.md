<div align="center" markdown="1">
  <img alt="Open On GitHub" src="https://github.com/user-attachments/assets/ebef4410-8292-480c-a2c7-ce7217ffc48d">
</div>
<br/><br/>

Open On GitHub
===

[English](README.md) · 简体中文

当前项目是 GitHub 仓库时，本插件会在文件树右键菜单最底部加入 **Open On Github**，并在状态栏和文件树标题栏显示 GitHub 图标：

- **Open On Github**：打开所选文件或文件夹的 GitHub 详情页。文件是 `blob/<分支>/<路径>`，文件夹是 `tree/<分支>/<路径>`。
- GitHub 图标打开仓库主页 `https://github.com/<所有者>/<仓库>`。没有打开文件时，使用文件树标题栏的图标。打开文件后，状态栏也会显示这个图标。

项目目录中含有 `.git`，且 `origin` 远程地址（没有 `origin` 时为任一远程地址）位于 github.com 时，这些入口才会出现。

## 所需软件

| 程序 | 用途 | macOS 与 Linux | Windows |
| --- | --- | --- | --- |
| git | 读取远程地址、当前分支和文件路径 | `xcode-select --install` 或 `brew install git`，`sudo apt install git` | `winget install --id Git.Git` |
| sh | 运行命令 | 系统自带 | 不需要 |
| PowerShell | 运行命令 | 不需要 | Windows 自带 |

在 Linux 上通过 `xdg-open` 打开浏览器。仅支持 github.com。

## 命令

| 命令 | 作用 |
| --- | --- |
| Open On Github | 打开所选文件的 `https://github.com/<所有者>/<仓库>/blob/<分支>/<路径>`，或所选文件夹的 `tree/<分支>/<路径>`。处于分离 HEAD 时使用当前提交。 |
| GitHub 图标 | 打开仓库主页 `https://github.com/<所有者>/<仓库>`。 |

所有者和仓库名称取自 `origin`；没有 `origin` 时，取第一个位于 github.com 的远程地址。支持 HTTPS、`git@github.com:owner/repo` 和 `ssh://` 形式，带或不带 `.git` 均可。

## 加载插件

在 Winc 中打开 **设置 → 插件 → 添加插件 → 加载开发插件**，选择 `plugins/open-on-github`。

## 已知限制

- 仅支持 github.com。GitHub Enterprise Server 及其他托管服务不会被识别为 GitHub 项目。
- 文件链接使用当前分支名。该分支尚未推送时，GitHub 可能显示页面不存在。
- 未跟踪的文件仍会按仓库内路径生成 GitHub 链接。只有提交并推送后，GitHub 才会显示该页面。
- 状态栏的 GitHub 图标在打开文件后显示。没有打开文件时，使用文件树标题栏的 GitHub 图标。
