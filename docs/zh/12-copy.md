# 第 12 章　本地副本

上一章：[继承](11-succession.md) · 下一章：[先写本地](13-write.md)

这是第四部的第一章。第四部讲 `client/`：12 842 行 Rust，每台设备上的**引擎**。界面（第五部）只是它的一扇窗。

断了网，王阿姨的手机为什么还能看到包厢里三个月来的每一条留言、每一版方案？

## 一年的包厢有多大

因为每台设备上都有整间包厢的完整副本：一个普通的 git 仓库。

一年的包厢有多大？我按一个很忙的包厢算：15 个人，每人每天两条留言，一年 365 天，一共 10 950 个提交，分在 40 个问题下面。用 git 造出这样一个仓库来量：

| | 数字 |
|---|---|
| 打包以后的大小 | 7.06 MiB |
| 在本机克隆一份 | 647 毫秒 |
| 把 10 950 个提交从头读一遍（`git log`） | 48–55 毫秒 |

（这是用 git 命令行量的。引擎用的是 libgit2，同一种格式，数字是同一个量级，但不是同一个程序。附件不在里面，见第 10 章。）

一年的讨论，比一张手机照片大不了多少。所以每个人都存一整份，是负担得起的。

副本放在每台设备的应用数据目录里：

| 系统 | 目录 |
|---|---|
| Windows | `%APPDATA%\teahouse` |
| macOS | `~/Library/Application Support/teahouse` |
| Linux | `~/.local/share/teahouse` |
| 安卓 | App 自己的数据目录 |

设备钥匙 `device` 也在这里（第 5 章）。

## 读，从不联网

引擎的所有"读"都只看本地副本里**已经提交**的东西：`main` 和各个提案分支。不看工作目录里没提交的文件，不碰网络。所以读必须快，也一定快。

同步是另一件事（第 14 章）：把茶屋上的新提交拉下来，把自己的推上去。读和同步分开，断网时读照常，只是看不到别人刚写的东西。

## 包厢里的文件长什么样

relay 只管路径和权限；文件里面写什么，是客户端之间的约定。

```text
<包厢>/
├── .teahouse/members.toml        座位表（第 4 章）
├── problems/0001-停车位.md       一个问题一个文件
├── works/0001/错峰共享方案.md    成果，按问题分目录
├── board/2026-10-25-meeting.md   公告
└── talk/0001/20261129T000558Z-wang.md   留言：问题编号 / 时间-作者
```

一个问题文件的开头有几行 `key: value`，夹在两行 `---` 之间，叫 **frontmatter**：

```markdown
---
title: 小区停车位不好找
status: active
owner: wang
---
晚上七点以后院内车位全满……

## 现状
院内共 42 个车位……
```

`status` 是三种之一：`open` 待认领、`active` 进行中、`solved` 已办成。第一个 `##` 之前的那段是摘要，每个 `##` 小节在界面上是一段。

## 代码精读

<!-- 摘自 client/src/house.rs -->
```rust
//! A snapshot of one teahouse's local clone, and every read view built from
//! it (docs/zh/b-commands.md "读取"). Reads only committed objects of the local
//! `main` and `refs/proposals/*`; never the network, never the working tree.
```

**这段在做什么**：`house.rs` 是引擎里最大的读模块（1 206 行）。界面要的每一个页面，座位、问题列表、一个问题的经过、档案，都从这里的一个"快照"算出来。

**为什么这样写**："只读已提交的对象"让读变成一个纯粹的计算：同一个提交，算出来的页面永远一样。工作目录可能被别的程序动过，可能写了一半；已提交的对象按哈希起名，一个字节也动不了。

<!-- 摘自 client/src/git.rs -->
```rust
//! The engine never runs an external git program: it must compile into the
//! Android app unchanged (docs/zh/05-keys.md, §7). Everything here reads
//! committed objects, never the working tree, and answers the same questions
//! the relay asks `git` itself (first-parent steps, trailers, diffs), so both
//! sides agree on what a commit is. `tests/read.rs` builds its clones with
//! the git program to keep the two in step. Rename detection stays off
//! everywhere: a move is a deletion plus an addition, as the relay's
//! `--no-renames` sees it.
```

**这段在做什么**：relay 一切都问 git 程序（第 10 章），引擎却不运行任何外部 git 程序，用的是编进引擎里的 libgit2。

**为什么这样写**：安卓手机上没有 git 程序，而引擎要原样编进手机 App。代价是 relay 和引擎用两套 git 实现，可能对同一个提交有不同的理解。所以 `tests/read.rs` 故意用 git 程序造测试仓库，再用引擎去读，两边对不上就失败。还有一个细节：两边都关掉了"改名检测"，一次移动就是一次删除加一次新增，否则同一个提交，两边可能一个看成改名、一个看成删了又加。

界面拿到的是 JSON。一个座位长这样：

<!-- 摘自 client/src/model.rs -->
```rust
pub struct Member {
    pub id: String,
    pub name: String,
    pub role: &'static str,
```

完整的字段见 `client/src/model.rs`，它和界面里的 `app/src/api/types.ts` 一一对应。

## 现在还不行的

- 设备钥匙现在是应用数据目录里的一个普通文件（权限 0600），还没有放进系统的钥匙串。旧的 CLIENT-API.md 写着"系统钥匙串"，那是计划，不是现状。
- 副本越来越大以后怎么办（只保留最近一段的浅克隆），还没有做，也还不需要：一年 7 MB。

## 练习

在一台已经入座的电脑上（Linux 或 WSL），关掉网络：

```sh
git -C ~/.local/share/teahouse/houses/<包厢编号> log --format='%h %an %s' main | head
```

（具体的目录名以 `ls ~/.local/share/teahouse/houses` 列出的为准。）

**结果**：断网也打印出最近的提交，每一行是一个人、一句提交说明。这台设备上的确是整间包厢。

## 小结

**一个词**：副本。

**一句话**：每台设备都存整间包厢，读只读本地。

**一段话**：服务器可以停，网络可以断，而一群人办事不能因此停下（前提）。所以每台设备都存一份完整的 git 副本，引擎的读只看本地已提交的对象，不联网，不看工作目录；引擎用编进去的 libgit2，并用测试保证它和 relay 背后的 git 对提交的理解一致（设计）。于是断网照样能读全部历史；一年的包厢只有几 MB，人人存得起；而"服务器上的才算数"这件事，交给下一章（意味着）。

**本章新词**：引擎 engine · 本地优先 local-first · 副本 clone · libgit2 · 快照 snapshot · frontmatter · 改名检测 rename detection · JSON
