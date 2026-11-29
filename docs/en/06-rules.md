# Chapter 6　Who may touch which file

Previous: [Keys and fingerprints](05-keys.md) · Next: [Doorman and usher](07-gate.md)

Auntie Wang wants to fix a typo in yesterday's post. The house refuses: "posts are never edited, add a new post instead". On which line of code is that said? And how many checks came before it?

## Three sieves

What a push brings passes three sieves, coarse to fine:

| Sieve | Asks | Caught (all really pushed) |
|---|---|---|
| 1. Branch | Which branch is being changed? May you change it? | A guest pushes to `refs/proposals/zhou/plan`: only your own proposal branch · a tag `refs/tags/v1`: a room has only main and proposal branches |
| 2. Path | Which files does each commit change? May your seat change them? | The host pushes `.TeaHouse/members.toml`: imitates .teahouse/ · a guest changes `works/0001/…`: push a proposal instead |
| 3. Content | Is the file itself acceptable? | A post of 33,000 bytes: posts and notices are limited to 32 KiB |

A room has only two kinds of branch: `main`, the room's authoritative copy, and each member's own proposal branches `refs/proposals/<id>/<name>`. Every change a guest makes, except their own new posts, goes to their own proposal branches.

The first sieve looks only at branch names, not content, so it is the cheapest and comes first. The second and third go commit by commit, file by file. The rules themselves are in `core/src/rules.rs`, small functions that read no files and touch no network; what applies them to a real push is the relay's hook `relay/src/hook.rs` (chapter 8).

## Close reading

**First sieve**: whose proposal branch is it.

<!-- from core/src/rules.rs -->
```rust
        RefKind::Proposal { owner, .. } => {
            // Your own namespace is yours; the host and the steward may also
            // clear others' proposals after deciding on them (the steward
            // adopts and declines too: 法则第 5 条, 2026-11-07).
            if *owner == member_id || (op == Op::Delete && role != Role::Guest) {
                Allow
            } else {
```

**What it does**: in your own namespace you may create, change and delete. In someone else's, only host and steward may act, and only by deleting: after adopting or declining, they clear the branch.

**Why it is written this way**: a proposal branch is the only place a guest may "rework again and again". Its owner may force-push over it: the proposal is not in the authoritative copy yet, so overwriting it rewrites no history. Host and steward may delete but not change: deciding on a proposal does not mean rewriting someone else's.

**Second sieve**: what a guest did to a file under `talk/`.

<!-- from relay/src/hook.rs -->
```rust
    let post = parse_talk_path(path);
    match (status, &post) {
        ('A', Some(p)) if p.author == me => None,
        ('A', Some(p)) => Some(format!(
            "{path} is signed by {}, not by you; name your post …-{me}.md / 只能以自己的名义留言（文件名结尾应是 -{me}.md）",
            p.author
        )),
        ('M', Some(_)) => Some(format!(
            "{path} was already posted; posts are never edited, add a new post instead / 留言写下后不能修改，请另发一条"
        )),
        ('D', Some(_)) => Some(format!(
            "{path}: guests cannot remove posts; ask the steward or host / 客人不能删除留言，请找伙计或东家"
        )),
```

**What it does**: `status` is git's word for what happened to the file: A added, M modified, D deleted. `parse_talk_path` reads the post's author from its path: `talk/0001/20261129T000558Z-wang.md` belongs to `wang`. Adding your own post passes (`None` means no problem); everything else gets a reason. The answer to the opening question is the line `('M', Some(_))`.

**Why it is written this way**: the author is in the file name, not the file's content. Who wrote a post can be decided without opening it, and the file name is compared by git every time, unavoidably. The signature in turn guarantees that the author in the file name is the person pushing (chapter 8). Together, a post can neither be forged nor edited afterwards.

**Third sieve, one of its rules**: paths that look like the seating chart.

<!-- from core/src/rules.rs -->
```rust
pub fn is_reserved_lookalike(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or("");
    if first == ".teahouse" {
        return false;
    }
    let normalised = first.trim_end_matches(['.', ' ']).to_ascii_lowercase();
    normalised == ".teahouse" || normalised.starts_with(".teahouse:") || normalised == "teahou~1"
}
```

**What it does**: in git, `.TeaHouse/` and `.teahouse/` are two different folders. But on Windows and macOS, file names ignore case by default, trailing dots and spaces in `.teahouse.` or `.teahouse ` are dropped, and `TEAHOU~1` is Windows's short name for a long one. Checked out on a member's computer, such paths could overwrite the real seating chart.

**Why it is written this way**: this applies to everyone, the host included. The host may change the seating chart, but through the front door; such a path, whoever writes it, only makes one room look different on different computers.

## The rest of the third sieve

| What | Rule |
|---|---|
| Posts, notices | UTF-8 plain text, at most 32 KiB (about ten thousand Chinese characters), no control characters except tab and line breaks |
| A post's stamp | A real UTC time, at most 10 minutes ahead of the relay's clock |
| Every commit | Exactly one `Problem:` line: a four-digit number (whose problem file must exist), `board`, `proposal` or `meta` |
| `Problem: meta` | Only the host's commits may bring it onto `main` |
| Problem files | On `main`, one `problems/<number>-*.md` per number |
| Binary files | Over 1 MiB, not in git; attachments go elsewhere (chapter 10) |

The `Problem:` line is the skeleton of the whole room: every entry must say which problem it faces. A commit that cannot is refused, even the host's (step 8 of the demo in chapter 1).

## Exercise

In `core/src/rules.rs`, below `may_write_on_main` (read in chapter 1), are its tests:

<!-- from core/src/rules.rs -->
```rust
        assert!(!may_write_on_main(Role::Steward, ".teahouse/members.toml"));
        assert!(!may_write_on_main(Role::Steward, "README.md"));
        assert!(!may_write_on_main(Role::Steward, "works"));
        assert!(!may_write_on_main(Role::Steward, "worksX/a"));
```

May a steward write `board/2026-12-01.md`? Following this pattern, add `assert!(may_write_on_main(Role::Steward, "board/2026-12-01.md"));` and run `cargo test -p teahouse-core`.

**Result**: the test passes: `board/` is on the steward's list. `worksX/a` above fails because it is not inside `works/`: `starts_with("works/")` requires a slash right after `works`; `path.len() > d.len()` guards a different case, the folder `works/` itself.

## Summary

**In a word**: three sieves.

**In a sentence**: branch first, then path, then content; every entry must say which problem it faces.

**In a paragraph**: a room holds an authoritative copy and everyone's drafts, people who may change everything and people who may only post (premise). So the rules come in three layers: branches are `main` and each member's own proposal branches; paths are let through by seat, and on `main` a guest may only add their own posts; content has limits of size, format and time, and every commit carries a `Problem:` line (design). So something as small as "fix a typo" means writing a new post; in return, every sentence in the room stays forever as it was written (consequence).

**New words**: ref · `main` · proposal branch `refs/proposals/<id>/<name>` · `Problem:` trailer · `meta` · `board` · A / M / D · case-insensitive file system
