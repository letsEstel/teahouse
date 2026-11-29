# Chapter 8　Inspecting the goods

Previous: [Doorman and usher](07-gate.md) · Next: [Invitations and pairing](09-invite.md)

The seating chart lives inside the room, next to the posts and plans, and it too arrives by push. So a push that changes the seating chart — which chart should judge it: the one before it, or the one it brings along?

## Three attempts by the steward Zhou Xiaoman

**First**: she changes her own seat to host in the chart and pushes. Judged by the chart the push brings, she is host already, the host may change anything, and the push is lawful.

Only one way of judging does not let a push vouch for itself: **judge by the chart before the push**. Before the push she is steward, a steward may not touch the chart: refused.

**Second**: she pushes two commits instead: the first makes her host, the second changes it back. Before and after the push the chart is identical.

Both commits are refused twice each: `Problem: meta` is for the host only, and a steward may not touch `.teahouse/members.toml`. The inspector does not look at the difference between before and after; it looks **at every commit**. History only grows: let in once, a forged seating chart would stay in the room's history forever, and anyone checking out that commit would see Zhou Xiaoman as host.

**Third**: she pushes a normal result, together with a tag `refs/tags/bad`. The tag is refused, and the normal result did not get in either: `main` on the relay is still at `7d10256`, while hers is at `3e7691c`. One fault anywhere in a push voids **the whole push**.

All three were really pushed on a test relay.

## The order of inspection

When a push reaches the hook, it is checked in this order. If anything fails, the whole push is void:

| | Checks | Where |
|---|---|---|
| 1 | The push came through the relay's shell (the variables are there) | Start of `pre_receive`, chapter 3 |
| 2 | The pusher is on the chart **before** the push | Same place, `members_at(&git, MAIN_REF)` |
| 3 | At most 64 branch updates | `pre_receive` |
| 4 | Each branch: lawful name, yours (first sieve of chapter 6); `main` only moves forward | `check_update` |
| 5 | At most 5,000 new commits per branch | `check_update` |
| 6 | Commits the relay does not have yet: each signed by its author's device key, a key on the chart **now** | `check_signatures` |
| 7 | Each commit: `Problem:`, paths, posts, attachments, chart (second and third sieves of chapter 6) | `check_commit` |
| 8 | The pusher's seat was not removed meanwhile | End of `pre_receive` |

git itself also limits the pack size (200 MiB) and checks every object it receives.

When everything passes, git moves the branches and runs `post-receive`: a line `push.applied`; `seats.changed` if the chart changed; and with wiring B of chapter 7, the key file is rewritten.

## Close reading

**`main` only moves forward:**

<!-- from relay/src/hook.rs -->
```rust
        RefKind::Main => {
            if !cx.git.is_ancestor(&u.old, &u.new)? {
                return Ok(vec![format!(
                    "{}: history can only grow; this push would rewrite it (force push refused) / 历史只能追加，不能改写",
                    u.refname
                )]);
            }
```

**What it does**: each git commit records which commit came before it. `is_ancestor` asks: is `main` before the push an ancestor of `main` after it? If yes, the new history continues the old one; if not, someone wants to replace the old history.

**Why it is written this way**: this holds for the host too. The host may change everything in the room, but only by **adding** a commit, never by erasing earlier ones. Together with server reflogs that never expire (`core.logAllRefUpdates=always`, `gc.reflogExpire=never`), every move of `main` is recorded on the server.

**Signatures are judged by the chart as it is now:**

<!-- from relay/src/hook.rs -->
```rust
pub fn write_allowed_signers(git: &Git, rev: &str, path: &Path) -> Result<()> {
    let mut lines = std::collections::BTreeSet::new();
    for x in members_at(git, rev)?.members {
        for k in x.keys() {
            lines.insert(format!(
                "{}@teahouse namespaces=\"git\" {}",
                x.id,
                k.openssh()
            ));
        }
    }
```

**What it does**: from the chart now on `main`, it writes every key of every device as a list of "allowed signers": `wang@teahouse` with Auntie Wang's key. git, with `ssh-keygen`, checks each new commit's signature against the list; then the hook checks once more that the signer is the commit's author `<id>@teahouse`.

**Why it is written this way**: the list uses only the chart as it is at the moment of the push, so a removed device's new commits stop counting at once (law 13). Why check only "commits the relay does not have yet"? When a proposal is adopted, its commits were checked when they were pushed to the proposal branch; and history is not judged again by today's chart, or else everything a person wrote would become unlawful the moment they left the room.

**Each branch passes its name first:**

<!-- from relay/src/hook.rs -->
```rust
pub fn check_update(cx: &Context<'_>, u: &Update) -> Result<Vec<String>> {
    let kind = classify_ref(&u.refname);
    let op = op_of(u);
    let role = cx.pusher.role;
    if let RefDecision::Deny(why) = decide_ref(role, &cx.pusher.id, &kind, op) {
        return Ok(vec![format!("{}: {why}", u.refname)]);
    }
```

**What it does**: `check_update` returns a "list of problems" for one branch; an empty list means no problem. `pre_receive` joins the lists of all branches; one entry anywhere voids the whole push, and all the reasons are printed to the pusher together.

**Why it is written this way**: at most 20 reasons are listed, then "more problems omitted". Listing them all lets the pusher fix everything in one go instead of trying one at a time; the limit of 20 keeps a hostile push from flooding the log.

## Fail closed

Whenever the hook is unsure, it refuses: a missing environment variable, an unreadable chart, an unknown branch, a malformed file, a clock earlier than 1970. This is **fail closed**.

The opposite is fail open: on an error, act as if nothing happened. It is sometimes right elsewhere (a broken firewall should not cut the power to a building), but not here: one wrong pass and a guest has become host, written into the history for good.

## Exercise

`relay/tests/e2e.rs` drives the whole path with real git and covers every law, attacks included: self-promotion, a chart changed and changed back, evil merges, a guest's chart change landed through the steward, force pushes, deleting `main`, a bad branch smuggled next to a good one, 16 seats, two hosts, look-alike paths, removed members, pushes that bypass the shell, concurrent pushes.

```sh
cargo test -p teahouse-relay --test e2e
```

**Result**: everything passes. In `e2e.rs`, `steward_cannot_sneak_a_change_in_and_out_again` pushes two commits, the first changing the chart, the second changing it back, and expects a refusal. With the two lines of the second commit removed, it still passes, because the reason for refusing was in the first commit all along: this is "looking at every commit".

## Summary

**In a word**: before.

**In a sentence**: a push is judged by the chart before it, commit by commit, and one fault voids it whole.

**In a paragraph**: the seating chart is inside the room too, and arrives by push as well (premise). So the hook trusts only the chart already on `main`; signatures count only with keys on the chart now; `main` only moves forward; every commit is checked on its own; when unsure, refuse (design). So no push can promote its pusher, not even the host can rewrite history, a removed device stops counting at once, and what someone wrote before leaving stays valid (consequence).

**New words**: `pre-receive` · `post-receive` · ancestor · force push · reflog · allowed signers · all or nothing · fail closed · complete mediation
