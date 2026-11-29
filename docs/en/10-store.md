# Chapter 10　Ledger and store

Previous: [Invitations and pairing](09-invite.md) · Next: [Succession](11-succession.md)

Zhou Xiaoman uploaded a parking map under problem 0001. The photo accidentally shows a car's number plate, and she wants it gone. If the photo were in git, could it be deleted?

## A deleted file is still there

A small experiment: commit a 5 MB file to a git repository, delete it in the next commit, then clone the repository.

The cloned working directory contains only `a.md`; the photo is gone. Yet `.git` is 5.0 MB. The photo is still in the history, and everyone who clones has a copy.

A room's history only grows (chapter 8), and every member's device holds a complete copy (chapter 12). Once a photo is in git, it can never be removed.

So Teahouse keeps attachments **outside** git:

| | Where | Can it be deleted? |
|---|---|---|
| The attachment itself | The house's attachment store `blobs/<room>/<SHA-256>`, named by the hash of its content | The host can delete it for good |
| A reference to it | A small text file in git, `*.ref.md`: hash, size, type | Stays in the history; marked `purged` once deleted |

When the host deletes the photo in the interface, the file in the attachment store is gone. Only the host can do this, so Zhou Xiaoman asks Chen Li. What stays in the history is "there was an attachment here; deleted".

A few numbers: each attachment at most 100 MiB; a room's attachments together at most 2 GiB by default; binary files over 1 MiB are refused in git, so nobody can bypass the store.

## What is on the house's disk

```text
/var/lib/teahouse/
  relay.conf            where the program is; whether an authorized_keys file is used
  houses/<id>.git       one bare repository per room
  hooks/                pre-receive, post-receive, shared by all rooms
  log/audit.log         the audit log, append-only, one JSON object per line
  blobs/<id>/<hash>     each room's attachments
  invites/<id>/         unused invitations, hashes only
  relay_signing_key     the relay's own ed25519 key, for signing the commits it writes
  tmp/                  scratch
```

A new room is prepared under `tmp/` and moved into `houses/` with one `rename`. On Linux, a `rename` within one disk either happens completely or not at all, so a room either does not exist or is complete; there is no half-opened state.

## Close reading

**An attachment is accepted by its content:**

<!-- from relay/src/blobs.rs -->
```rust
        let got = h.finish_hex();
        if got != hash {
            bail!("the upload hashes to {got}, not {hash} / 附件内容和哈希不符");
        }
        if let Some(f) = out {
            f.sync_all()?;
            fs::rename(&tmp, &dest)?;
        }
```

**What it does**: the uploader first says "I am sending a file with hash X and size N". The relay hashes as it receives, then compares: not X, refused. If it matches, the file is first written to disk (`sync_all`), then renamed from its temporary name to its real one.

**Why it is written this way**: the file name is the hash of the content, so name and content cannot disagree: the store does not have to trust the uploader. The same picture uploaded twice has the same name and is stored once. Temporary file first, `rename` after: after a power cut the store holds only complete files, or nothing.

**The audit log, one write per line:**

<!-- from relay/src/audit.rs -->
```rust
//! Append-only audit log: one JSON object per line.
//!
//! Each line is written with a single `write` on an `O_APPEND` descriptor, so
//! concurrent pushes cannot interleave inside a line. Failing to log never
//! blocks a decision that was already made, but it is reported on stderr.
```

**What it does**: one JSON line per event, opened in append mode, each line written with a single `write`.

**Why it is written this way**: two people pushing at once means two relay processes writing the log at once. In append mode the kernel puts each `write` at the end of the file, so no line is cut in half by another. The last sentence matters too: failing to log never changes a decision already made. The log is a ledger, not a door.

**The relay does not interpret git itself:**

<!-- from relay/src/git.rs -->
```rust
//! The relay never re-implements git. Every question about objects, history
//! or trailers is answered by git itself, so the relay agrees with git about
//! what a commit *is*. Output is parsed in `-z` (NUL-separated) form wherever
//! git offers it, so unusual file names cannot confuse the parser.
```

**What it does**: questions such as "which files does this commit change?" or "does its trailer have `Problem:`?" go to the git program; the relay does not parse git's object format.

**Why it is written this way**: the same reason as chapter 4. If the relay parsed commits itself, it could understand one commit differently from git; asking git, it cannot. `-z` makes git separate its output with NUL bytes: a file name may contain newlines, spaces and quotes, but never a NUL.

## What is in the audit log

| Event | When |
|---|---|
| `shell.info` | Someone runs `ssh -T` to see where they sit |
| `shell.read` / `shell.write` | The usher lets someone in to read / write |
| `shell.denied` | A room that does not exist, or no seat |
| `shell.refused` | Not a git request, e.g. `bash`. **Watch this one** |
| `push.allowed` / `push.denied` | Inspection passed / refused, with reasons |
| `push.applied` | `main` really moved |
| `seats.changed` | The seating chart changed |
| `invite.*`, `pair.*`, `device.removed` | Invitations and devices |
| `blob.put`, `blob.purged` | Attachments uploaded, deleted |

Some things the relay never sees; they are only in sshd's own log (`journalctl -u ssh`): port forwarding attempts, and failed logins of strangers' keys under the `authorized_keys` wiring. Appendix C lists every event.

## Exercise

On a computer with git, repeat the experiment from the start of the chapter:

```sh
git init -q t && cd t && git config user.email a@b && git config user.name a
echo hi > a.md && git add . && git commit -qm a
head -c 5000000 /dev/urandom > photo.jpg && git add . && git commit -qm photo
git rm -q photo.jpg && git commit -qm "delete photo"
cd .. && git clone -q --no-local t t2 && du -sh t2/.git
```

**Result**: `du` prints about 5.0M, while `t2` contains only `a.md`. A git "deletion" is one more entry at the end of the history; every earlier entry is still there.

## Summary

**In a word**: two ledgers.

**In a sentence**: text goes into git and stays forever; attachments go into the store and can be deleted.

**In a paragraph**: git's history only grows, and every member holds all of it (premise). So attachments live outside git, named by the hash of their content, with one line of reference in git; the audit log is append-only with one write per line; a new room is built in a temporary directory and moved into place at once; every question about git is asked of git (design). So a mistaken photo can be deleted and the deletion is recorded; a power cut never leaves half a room or half an attachment; relay and git always understand a commit the same way (consequence).

**New words**: attachment store · `*.ref.md` · `purged` · quota · bare repository · atomic `rename` · `O_APPEND` · `-z`
