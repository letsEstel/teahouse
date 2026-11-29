# Chapter 12　The local copy

Previous: [Succession](11-succession.md) · Next: [Local first](13-write.md)

This is the first chapter of part four. Part four covers `client/`: 12,842 lines of Rust, the **engine** on every device. The interface (part five) is only a window onto it.

Offline, why can Auntie Wang's phone still show every post and every version of every plan from three months in the room?

## How big is a year of a room?

Because every device holds a complete copy of the whole room: an ordinary git repository.

How big is a year of a room? Take a busy one: 15 people, two posts each a day, 365 days — 10,950 commits across 40 problems. Building such a repository with git and measuring it:

| | Figure |
|---|---|
| Size after packing | 7.06 MiB |
| Cloning it locally | 647 milliseconds |
| Reading all 10,950 commits from the start (`git log`) | 48–55 milliseconds |

(Measured with the git command line. The engine uses libgit2: same format, same order of magnitude, but not the same program. Attachments are not included; see chapter 10.)

A year of discussion is not much bigger than one phone photo. So keeping a whole copy each is affordable.

The copy lives in each device's application data folder:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\teahouse` |
| macOS | `~/Library/Application Support/teahouse` |
| Linux | `~/.local/share/teahouse` |
| Android | The app's own data folder |

The device key `device` is here too (chapter 5).

## Reading never goes online

Every "read" of the engine looks only at what is **committed** in the local copy: `main` and the proposal branches. Never at uncommitted files in the working directory, never at the network. So reading must be fast, and is.

Syncing is another matter (chapter 14): pulling the house's new commits down and pushing one's own up. Reading and syncing are separate; offline, reading works as always, only without what others have just written.

## What the files in a room look like

The relay cares only about paths and permissions; what goes inside the files is an agreement between clients.

```text
<room>/
├── .teahouse/members.toml        the seating chart (chapter 4)
├── problems/0001-停车位.md       one file per problem
├── works/0001/错峰共享方案.md    results, by problem
├── board/2026-10-25-meeting.md   notices
└── talk/0001/20261129T000558Z-wang.md   posts: problem number / time-author
```

A problem file starts with a few `key: value` lines between two `---` lines, its **frontmatter**:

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

`status` is one of three: `open` (unclaimed), `active` (in progress), `solved` (done). The paragraph before the first `##` is the summary; each `##` section is one block in the interface.

## Close reading

<!-- from client/src/house.rs -->
```rust
//! A snapshot of one teahouse's local clone, and every read view built from
//! it (docs/zh/b-commands.md "读取"). Reads only committed objects of the local
//! `main` and `refs/proposals/*`; never the network, never the working tree.
```

**What it does**: `house.rs` is the engine's largest read module (1,206 lines). Every page the interface needs — seats, the problem list, a problem's history, the archive — is computed from one "snapshot" here.

**Why it is written this way**: "only committed objects" makes reading a pure computation: the same commit always gives the same page. The working directory may have been touched by another program or be half written; committed objects are named by their hash and cannot change by a single byte.

<!-- from client/src/git.rs -->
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

**What it does**: the relay asks the git program everything (chapter 10), but the engine runs no external git program at all; it uses libgit2, compiled into the engine.

**Why it is written this way**: an Android phone has no git program, and the engine must go into the phone app unchanged. The price is two git implementations, relay and engine, that could understand one commit differently. So `tests/read.rs` builds its test repositories with the git program on purpose and reads them with the engine; if the two disagree, the test fails. One more detail: both sides turn rename detection off — a move is a deletion plus an addition — or one side might see a rename where the other sees a deletion and an addition.

The interface receives JSON. A seat looks like this:

<!-- from client/src/model.rs -->
```rust
pub struct Member {
    pub id: String,
    pub name: String,
    pub role: &'static str,
```

All the fields are in `client/src/model.rs`, which matches `app/src/api/types.ts` one for one.

## Not yet

- The device key is an ordinary file in the application data folder (mode 0600), not yet in the system's keychain. The old CLIENT-API.md said "system keychain"; that was the plan, not the state.
- What to do as copies grow (keep only a recent stretch, a shallow clone) is not built and not yet needed: a year is 7 MB.

## Exercise

On a computer that already has a seat (Linux or WSL), offline:

```sh
git -C ~/.local/share/teahouse/houses/<room id> log --format='%h %an %s' main | head
```

(The exact folder name is whatever `ls ~/.local/share/teahouse/houses` lists.)

**Result**: even offline, the latest commits are printed, one person and one commit message per line. This device really does hold the whole room.

## Summary

**In a word**: copy.

**In a sentence**: every device keeps the whole room; reading reads only the local copy.

**In a paragraph**: servers stop and networks drop, and a group getting something done cannot stop with them (premise). So every device keeps a complete git copy, the engine reads only committed local objects, never the network or the working directory; it uses a compiled-in libgit2 and tests keep it agreeing with the git behind the relay (design). So the whole history can be read offline, a year of a room is a few MB that anyone can keep, and "only what is on the server counts" is left to the next chapter (consequence).

**New words**: engine · local-first · clone · libgit2 · snapshot · frontmatter · rename detection · JSON
