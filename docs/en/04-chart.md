# Chapter 4　The seating chart

Previous: [The life of a post](03-a-post.md) · Next: [Keys and fingerprints](05-keys.md)

This is the first chapter of part two. Part two covers `core/`: 2,554 lines of Rust that depend on no third-party library, read no files, touch no network, and answer only "does this obey the laws?" The relay and the engine on every device use the same `core/`, so server and clients cannot hold two versions of the laws.

All the power in a room is written in one text file a few dozen lines long. Whoever can change it is the host. So when the program reading that file does not understand a line, what should it do?

`core/`'s answer: refuse, never guess.

## Five broken charts

The seating chart is `.teahouse/members.toml` in the room. Wutong Lane No. 3 begins like this:

```toml
version = 1

[teahouse]
name = "梧桐里三号院"
signboard = "车位、垃圾、楼道灯，咱们自己管。"

[[member]]
id = "chenli"
name = "陈立"
role = "host"
key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIQ+fVB/NtWS4vKtRKxWqjZeVSk+pJW+chz1lC5OWtD/"
```

Each `[[member]]` is a seat: id, name, role (host, steward or guest), device key.

As the host Chen Li, I pushed five broken charts to a test relay. The host may change anything, yet all five were refused:

| Changed | The relay's answer |
|---|---|
| One string in single quotes, `'guest'` | line 22: only basic "..." strings are supported |
| The steward also made host | exactly one host is required, found 2 |
| A field `phone = "138"` added to Auntie Wang | unknown field member[2].phone |
| A line `tags = ["a"]` | line 2: unsupported value "[\"a\"]" |
| A 16th seat | 16 members; a room has at most 15 seats |

Any ordinary TOML parser would read the first and fourth: single-quoted strings and arrays are valid TOML. Teahouse's parser does not.

## The rules

A seating chart must satisfy seven rules:

1. 1 to 15 seats.
2. Exactly one host.
3. At most one steward.
4. Everyone else is a guest.
5. No two ids alike, no two keys alike.
6. `kind = "machine"` marks a machine member (an AI, a build job, a script) — a label, not a limit on seats; `agent` may appear only on machine members.
7. Each person has 1 to 5 devices: the first in `key`, the rest as `[[device]]` tables, which requires `version = 2`.

An id may use lower-case letters, digits, `-` and `_`, 1 to 32 characters, starting with a letter or digit. Ids appear in the names of proposal branches (`refs/proposals/wang/…`) and in the file names of posts, so they must be boring.

The file format is a very small subset of TOML: comments, `key = value`, `[table]`, `[[array of tables]]`, double-quoted strings, integers, booleans. Arrays, inline tables, dotted keys, single-quoted strings, multi-line strings, floats and dates are all refused, with a line number.

## Close reading

<!-- from core/src/toml.rs -->
```rust
//! A strict parser for the small TOML subset used by `members.toml`.
//!
//! Supported: comments, `key = value` pairs, `[table]`, `[[array-of-tables]]`,
//! basic strings (`"..."` with escapes), integers and booleans.
//! Everything else (inline tables, arrays, dotted keys, literal or multi-line
//! strings, floats, dates) is rejected with a line-numbered error rather than
//! silently misread. Rejecting is the safe default for a file that decides who
//! may write to a teahouse.
```

**What it does**: the file's opening comment lists, as two lists, what it understands and what it does not.

**Why it is written this way**: why not use a mature TOML library? Because `core/` uses no third-party libraries (chapter 3), and more: two parsers reading two meanings into one file is a real class of security hole — the relay reads a guest, some client reads a host. The smaller the subset, the fewer the places where two pieces of code can disagree. A 309-line parser for the subset is cheaper to audit than a library for the whole grammar.

The checks on the chart itself:

<!-- from core/src/members.rs -->
```rust
        let n = self.members.len();
        if n == 0 {
            return e("a room needs at least one member (the host)");
        }
        if n > MAX_MEMBERS {
            return e(format!(
                "{n} members; a room has at most {MAX_MEMBERS} seats"
            ));
        }
        let hosts = self.members.iter().filter(|m| m.role == Role::Host).count();
        if hosts != 1 {
            return e(format!("exactly one host is required, found {hosts}"));
        }
```

**What it does**: counts the seats, counts the hosts. Rows two and five of the table above come from here.

**Why it is written this way**: these checks live in `core/`'s `validate()`, not in the relay. The relay calls it when a push arrives; it calls it when it writes seats itself (redeeming invitations, pairing devices, renaming, succession); clients call it too, both when reading a chart and before writing one. The laws are written once and used in three places.

Succession is also a transformation of the chart:

<!-- from core/src/members.rs -->
```rust
    pub fn succeed(&self) -> Result<Members, MembersError> {
        let Some(steward) = self.steward() else {
            return e("this room has no steward, so there is no heir");
        };
        let steward_id = steward.id.clone();
        let mut next = self.clone();
        for m in &mut next.members {
            if m.id == steward_id {
                m.role = Role::Host;
            } else if m.role == Role::Host {
                m.role = Role::Guest;
            }
        }
        next.validate()?;
        Ok(next)
    }
```

**What it does**: the steward becomes host, the former host becomes a guest, nothing else moves; then the new chart is checked again. No steward, no heir.

**Why it is written this way**: the former host is not deleted but kept in a guest's seat. After a succession, his identity, what he wrote, whom he invited, all remain in the history; if he comes back, he still has a seat.

## Exercise

From the repository root:

```sh
cargo test -p teahouse-core
```

**Result**: the last line is `test result: ok. 27 passed`. One of the tests, `rejects_what_it_does_not_understand` in `core/src/toml.rs`, lists a dozen lines of TOML such as `a = 'lit'`, `a = [1, 2]`, `a.b = 1`: valid in ordinary TOML, each one must be refused here; another obscure spelling added to the list still passes the test.

## Summary

**In a word**: no guessing.

**In a sentence**: the file that decides who may write is refused whenever it is not understood.

**In a paragraph**: all the power of a room is in one text file, which the relay and every device must read (premise). So the file uses a small subset of TOML, read by a 309-line parser in `core/` that depends on nothing; the seat rules are one `validate()` that every path changing the chart goes through (design). So no two programs can read two meanings into one chart, and anyone hoping to promote themselves with an obscure line of syntax gets a line number and an error (consequence).

**New words**: `core/` · `members.toml` · TOML subset · `[[member]]` · member id · `kind = "machine"` · `[[device]]` · `validate()` · `succeed()`
