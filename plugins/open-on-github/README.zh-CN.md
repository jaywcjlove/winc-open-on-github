<div align="center" markdown="1">
  <img alt="Open On GitHub" src="https://github.com/user-attachments/assets/13476b1b-82b1-412b-ae32-6b6d611bce6f">
</div>
<br/><br/>

Open On GitHub
===

[English](README.md) · 简体中文

当前项目是 GitHub 仓库时，本插件会在文件树右键菜单最底部加入 **在 GitHub 上打开** 和 **打开 GitHub 仓库主页**，并在编辑器底部的状态栏显示 GitHub 图标：

- **在 GitHub 上打开**：打开所选文件或文件夹的 GitHub 详情页。文件是 `blob/<分支>/<路径>`，文件夹是 `tree/<分支>/<路径>`。
- **打开 GitHub 仓库主页** 和状态栏的 GitHub 图标都会打开仓库主页 `https://github.com/<所有者>/<仓库>`。

项目目录中含有 `.git`，且 `origin` 远程地址（没有 `origin` 时为任一远程地址）位于 github.com 时，这些入口才会出现。

## 所需软件

| 程序 | 用途 | macOS 与 Linux | Windows |
| --- | --- | --- | --- |
| git | 读取远程地址、当前分支和文件路径 | `xcode-select --install` 或 `brew install git`，`sudo apt install git` | `winget install --id Git.Git` |
| Winc | 运行插件 | 0.4.0 或更高版本 | 0.4.0 或更高版本 |

插件是一份原生程序。从插件市场、Git、文件夹或 ZIP 安装时，Winc 会下载当前系统对应的构建。仅支持 github.com。

社区代码插件会出现在高于 0.4.0 的 Winc 插件市场中。

## 命令

| 命令 | 作用 |
| --- | --- |
| 在 GitHub 上打开 | 打开所选文件的 `https://github.com/<所有者>/<仓库>/blob/<分支>/<路径>`，或所选文件夹的 `tree/<分支>/<路径>`。处于分离 HEAD 时使用当前提交。 |
| 打开 GitHub 仓库主页 | 打开仓库主页 `https://github.com/<所有者>/<仓库>`。 |
| 状态栏 GitHub 图标 | 打开仓库主页 `https://github.com/<所有者>/<仓库>`。 |

所有者和仓库名称取自 `origin`；没有 `origin` 时，取第一个位于 github.com 的远程地址。支持 HTTPS、`git@github.com:owner/repo` 和 `ssh://` 形式，带或不带 `.git` 均可。

## 设置

| 设置 | 默认值 | 作用 |
| --- | --- | --- |
| 显示菜单图标 | 开启 | 在菜单项前显示图标。在 Winc 设置中本插件的页面关闭此项，即可隐藏这些图标。 |

## 数据

程序会读取当前项目路径、所选文件或文件夹路径、Git 远程名称和地址、当前分支或提交，以及该选择在仓库内的路径。程序不保存数据。它请 Winc 在系统浏览器中打开生成的 `https://github.com/...` 地址，不会把仓库数据发给其他服务。

## 加载插件

在 Winc 中打开 **设置 → 插件 → 添加插件 → 加载开发插件**，选择 `plugins/open-on-github`。就地加载的文件夹不会下载发布压缩包。请先编译程序，再复制到 `.winc-bin/open-on-github`；Windows 上复制为 `.winc-bin/open-on-github.exe`：

```sh
cargo build --release --manifest-path plugins/open-on-github/Cargo.toml
mkdir -p plugins/open-on-github/.winc-bin
cp plugins/open-on-github/target/release/open-on-github plugins/open-on-github/.winc-bin/
```

## 已知限制

- 仅支持 github.com。GitHub Enterprise Server 及其他托管服务不会被识别为 GitHub 项目。
- 文件链接使用当前分支名。该分支尚未推送时，GitHub 可能显示页面不存在。
- 未跟踪的文件仍会按仓库内路径生成 GitHub 链接。只有提交并推送后，GitHub 才会显示该页面。
- 状态栏的 GitHub 图标在打开文件后显示。
