# 第 17 章　界面不知道 git

上一章：[机器成员](16-machines.md) · 下一章：[形状和颜色](18-design.md)

这是第五部的第一章。第五部讲 `app/`：约 11 100 行 Svelte、TypeScript 和一点 Rust，就是每个人手机和电脑上看到的那个茶馆。

界面有十几个页面：座位、问题、提案、公告、档案、收件箱、我的设备……它们要的数据五花八门。可界面和引擎之间只有一个口子。为什么只留一个？

## 三种后端，一个口子

<!-- 摘自 app/src/api/backend.ts -->
```ts
// 界面和引擎之间只有这一个口子：call(命令名, 参数)。
// 命令名、参数、返回值见 docs/zh/b-commands.md（类型在 ./types.ts）。
//   fake  —— 现在：假数据（./fake.ts），截图和预览都用它
//   http  —— 第 2 步：开发期 POST http://127.0.0.1:7377/v1/<命令名>
//   tauri —— 打包后 invoke('<命令名>', 参数)（./tauri.ts）
```

页面读数据用 `api('problem', {...})`，写用 `write('note', {...})`；两个都只是把命令交给同一个 `backend.call`。`backend` 后面可以接三种东西：

| 后端 | 什么时候用 | 数据从哪里来 |
|---|---|---|
| `fake` | 浏览器里预览、截图、核桃园 | `app/src/data/` 里七个虚构的茶摊子 |
| `http` | 开发时 | 本机的 `teahouse-client serve`（第 16 章） |
| `tauri` | 打包好的 App | 同一个进程里的引擎 |

三种后端，命令名、参数、返回值一字不差。所以同一个页面，在浏览器里用假数据调好了样子，装进 App 就接上了真的包厢，一行页面代码都不用改。

**为什么这样写**：口子只有一个，界面就永远碰不到 git、ssh、钥匙。界面不知道"提交"是什么，它只知道"写一条留言"。规则全在引擎和茶屋那边；界面写错了，最多是一个按钮放错了地方，不会破坏法则。

返回值总是同一个信封：成功是 `{ok: true, data}`，失败是 `{ok: false, error: {code, message, params}}`。`code` 是固定的几种，比如 `offline`、`relay_refused`、`history_changed`，界面按 `code` 选一句人话来说（第 13、14 章那些屏幕上的话）。

## 外壳

打包好的 App 是一个 Tauri 程序：一个窗口，里面是网页做的界面，后面是编进同一个程序的 Rust 引擎。

<!-- 摘自 app/src-tauri/src/lib.rs -->
```rust
//! The interface calls `invoke('<command>', args)` with the command names of
//! docs/zh/b-commands.md. One raw invoke handler hands every such call to
//! `Client::call`, which answers with the §4 envelope (`{ok, data}` or
//! `{ok: false, error}`); the shell passes it through unchanged. Git work can
//! take a while, so each call runs on its own thread instead of the UI loop.
```

**这段在做什么**：外壳只有一个处理器，收到任何命令都原样交给引擎的 `Client::call`，再把信封原样交回界面。每次调用在自己的线程里跑，所以同步慢的时候界面不会卡住。

**为什么这样写**：外壳不加任何逻辑，所以 `tauri` 和 `http` 两种后端才能完全一样。外壳自己只管两件引擎管不了的事：把用户挑的文件存成一个路径交给引擎（`stageFile`），以及把附件存到"下载"文件夹里给别的 App 打开（`saveFile`）。

App 在前台时，外壳每 60 秒同步一次所有包厢，没有新东西就逐渐拉长间隔，最长 10 分钟。

## 页面

| 页面 | 文件 | 主要的动作 |
|---|---|---|
| 座位 | `views/House.svelte` | 邀请人入座 |
| 问题列表、一个问题 | `views/Problems.svelte`、`views/Problem.svelte` | 提出问题 / 提议一个问题、添加成果、留言 |
| 提案、发起提案 | `views/Proposal.svelte`、`views/Propose.svelte` | 采纳 / 不采纳；提交提案，交给东家 |
| 公告 | `views/Board.svelte` | 张贴、回应 |
| 档案 | `views/Archive.svelte` | 看每个文件的来历；带走整间包厢 |
| 收件箱 | `views/Inbox.svelte` | 看和我有关的事 |
| 我的设备 | `views/Devices.svelte` | 添加一台设备、移除 |
| 入座 | `views/Join.svelte` | 贴邀请或配对码 |

每页都有一个最主要的动作，按钮写出后果：不是"合并"，而是"采纳，写进包厢"。

## 练习

需要 Node 22。在 `app/` 里：

```sh
npm ci
npm run dev
```

打开 `http://localhost:5173`，没有设 `VITE_BACKEND`，浏览器里默认用 `fake` 后端。地址形如 `#/wutong/house`，把 `wutong` 换成 `kant`、`family`、`startup`、`band`、`lab`，就是另外几个茶摊子。

**结果**：不装任何服务器，每一个页面都点得开。`views/` 里任何一个文件搜 `api(` 和 `write(`，看到的命令名都能在 `client/src/lib.rs` 里找到同名的命令。

## 小结

**一个词**：一个口子。

**一句话**：界面只说"做什么"，从不说"怎么做"。

**一段话**：界面会天天改，规则不能跟着变（前提）。所以界面和引擎之间只有一个口子 `backend.call(命令, 参数)`，后面可以接假数据、本机 HTTP 或同一进程里的引擎，三者一字不差；外壳只是把命令原样转交（设计）。于是页面可以先用假数据调好再接上真包厢；界面写错了，坏的只是样子，法则不会因此失守（意味着）。

**本章新词**：界面 interface · 后端 backend · `api` / `write` / `backend.call` · 信封 envelope · Tauri · `invoke` · 外壳 shell · `fake` / `http` / `tauri`
