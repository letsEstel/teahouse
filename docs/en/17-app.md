# Chapter 17　The interface knows no git

Previous: [Machine members](16-machines.md) · Next: [Shape and colour](18-design.md)

This is the first chapter of part five. Part five covers `app/`: about 11,100 lines of Svelte, TypeScript and a little Rust — the Teahouse everyone sees on their phone and computer.

The interface has a dozen pages: seats, problems, proposals, notices, archive, inbox, my devices… They need all sorts of data. Yet there is only one opening between interface and engine. Why only one?

## Three backends, one opening

<!-- from app/src/api/backend.ts -->
```ts
// 界面和引擎之间只有这一个口子：call(命令名, 参数)。
// 命令名、参数、返回值见 docs/zh/b-commands.md（类型在 ./types.ts）。
//   fake  —— 现在：假数据（./fake.ts），截图和预览都用它
//   http  —— 第 2 步：开发期 POST http://127.0.0.1:7377/v1/<命令名>
//   tauri —— 打包后 invoke('<命令名>', 参数)（./tauri.ts）
```

Pages read with `api('problem', {...})` and write with `write('note', {...})`; both merely pass the command to the same `backend.call`. Behind `backend` can be three things:

| Backend | When | Data from |
|---|---|---|
| `fake` | Preview in a browser, screenshots, the Walnut Garden | Seven fictional stalls in `app/src/data/` |
| `http` | During development | `teahouse-client serve` on this machine (chapter 16) |
| `tauri` | The packaged app | The engine in the same process |

All three agree word for word on command names, arguments and return values. So a page tuned in the browser with fake data connects to a real room once packaged, without changing a line of the page.

**Why it is written this way**: with one opening, the interface never touches git, ssh or keys. It does not know what a "commit" is; it only knows "write a post". The rules are all on the side of engine and house; a mistake in the interface at worst puts a button in the wrong place, it cannot break a law.

The return value is always the same envelope: `{ok: true, data}` on success, `{ok: false, error: {code, message, params}}` on failure. `code` is one of a fixed few, such as `offline`, `relay_refused`, `history_changed`, and the interface picks a plain sentence by `code` (the on-screen words of chapters 13 and 14).

## The shell

The packaged app is a Tauri program: a window holding an interface made of web pages, and behind it the Rust engine, compiled into the same program.

<!-- from app/src-tauri/src/lib.rs -->
```rust
//! The interface calls `invoke('<command>', args)` with the command names of
//! docs/zh/b-commands.md. One raw invoke handler hands every such call to
//! `Client::call`, which answers with the §4 envelope (`{ok, data}` or
//! `{ok: false, error}`); the shell passes it through unchanged. Git work can
//! take a while, so each call runs on its own thread instead of the UI loop.
```

**What it does**: the shell has one handler, which hands any command unchanged to the engine's `Client::call` and the envelope unchanged back to the interface. Each call runs on its own thread, so a slow sync does not freeze the interface.

**Why it is written this way**: the shell adds no logic, which is why the `tauri` and `http` backends can be exactly the same. The shell itself handles only two things the engine cannot: storing a file the user picked under a path the engine can use (`stageFile`), and saving an attachment to the Downloads folder for other apps to open (`saveFile`).

While the app is in the foreground, the shell syncs every room every 60 seconds, stretching the interval when nothing is new, up to 10 minutes.

## Pages

| Page | File | Main action |
|---|---|---|
| Seats | `views/House.svelte` | Invite someone to a seat |
| Problem list, one problem | `views/Problems.svelte`, `views/Problem.svelte` | Raise a problem / suggest a problem, add a result, post |
| Proposal, make a proposal | `views/Proposal.svelte`, `views/Propose.svelte` | Adopt / decline; send to the host |
| Notices | `views/Board.svelte` | Post a notice, reply |
| Archive | `views/Archive.svelte` | See every file's history; take the whole room with you |
| Inbox | `views/Inbox.svelte` | See what concerns me |
| My devices | `views/Devices.svelte` | Add a device, remove one |
| Take a seat | `views/Join.svelte` | Paste an invitation or a pairing code |

Each page has one main action, and buttons state the consequence: not "Merge" but "Adopt into the room".

## Exercise

Node 22 needed. In `app/`:

```sh
npm ci
npm run dev
```

Open `http://localhost:5173`; without `VITE_BACKEND` set, the browser uses the `fake` backend. Addresses look like `#/wutong/house`; replacing `wutong` with `kant`, `family`, `startup`, `band` or `lab` gives the other stalls.

**Result**: without any server, every page opens. Searching any file in `views/` for `api(` and `write(` gives command names that all have a command of the same name in `client/src/lib.rs`.

## Summary

**In a word**: one opening.

**In a sentence**: the interface says only "what", never "how".

**In a paragraph**: the interface changes every day; the rules must not change with it (premise). So between interface and engine there is a single opening `backend.call(command, arguments)`, behind which can be fake data, local HTTP or the engine in the same process, all three word for word alike; the shell only passes commands on (design). So pages can be tuned on fake data and then connected to a real room; a mistake in the interface breaks only how things look, never the laws (consequence).

**New words**: interface · backend · `api` / `write` / `backend.call` · envelope · Tauri · `invoke` · shell · `fake` / `http` / `tauri`
