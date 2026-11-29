# Chapter 7　Doorman and usher

Previous: [Who may touch which file](06-rules.md) · Next: [Inspecting the goods](08-hook.md)

This is the first chapter of part three. Part three covers `relay/`: 7,421 lines of Rust that depend only on `core/`. It does not keep running and listens on no port; sshd runs it once for every connection (chapter 3).

A key the house has never seen knocks at the door. What happens?

## Five knocks

On a test relay, Auntie Wang (a guest of Wutong Lane No. 3) and a stranger's key knocked a few times:

| Who | Asks for | The usher's answer |
|---|---|---|
| Auntie Wang | Nothing (`ssh -T`) | 你的包厢 · Your rooms: wutong 梧桐里三号院 客人 (guest) |
| Auntie Wang | A clone of `nosuch`, a room that does not exist | room not found, or you have no seat in it |
| Auntie Wang | A clone of `lab`, which exists but has no seat for her | room not found, or you have no seat in it |
| Auntie Wang | A `bash` | only git fetch/clone/push are served here |
| A stranger's key | Anything | Can only redeem an invitation |

Rows two and three answer word for word the same. On purpose: a key asking "is there a room called lab?" should not learn the answer from the reply. The audit log records the real reason — `no such house` in one line, `not a member` in the other — and only the keeper sees it.

## Two ways of wiring

How does sshd know whom to hand a key to? There are two ways:

| | A: `AuthorizedKeysCommand` (default) | B: an `authorized_keys` file |
|---|---|---|
| How sshd looks up | Asks the relay at every connection: `teahouse-relay authorized-keys --key <key>` | Reads a file |
| When a chart changes | Counts from the next connection | The `post-receive` hook rewrites the relay's block in the file |
| A stranger's key | Gets a `redeem-shell` line and can redeem invitations | Not in the file, cannot even get in, **cannot redeem invitations** |
| Requires | The relay binary writable only by root, all the way up | Nothing |

The installer and Docker both use A. B is for when A is impossible, for example a test sshd started by an ordinary user on your own computer.

The line the relay returns to sshd differs between a seated key and a stranger's by a single word:

```text
restrict,command="teahouse-relay --root <root> shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse
restrict,command="teahouse-relay --root <root> redeem-shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse-stranger
```

Both were really printed, shortened in the middle.

## Close reading

**The usher does not tell you whether a room exists:**

<!-- from relay/src/shell.rs -->
```rust
    let house = match root.house(&id) {
        Ok(h) => h,
        Err(_) => {
            audit::log(
                root,
                Entry::new("shell.denied")
                    .house(&id)
                    .key(&key.short())
                    .field("reason", "no such house"),
            );
            bail!("{NOT_FOUND}");
        }
    };
    let members = house.members()?;
    let Some(member) = members.by_key(&key) else {
        audit::log(
            root,
            Entry::new("shell.denied")
                .house(&id)
                .key(&key.short())
                .field("reason", "not a member"),
        );
        bail!("{NOT_FOUND}");
    };
```

**What it does**: each kind of failure writes its own audit line with its own reason; the one knocking gets the same `NOT_FOUND`.

**Why it is written this way**: what a room is called, and whether it exists, is itself information. A family opening a room called `inheritance` to discuss an estate should not have that known to outsiders. Saying one sentence for both failures costs two `NOT_FOUND`s and closes a way of prying.

**A stranger's key may say one word:**

<!-- from relay/src/shell.rs -->
```rust
fn command(root: &Root, key: &PublicKey, words: Vec<String>, restricted: bool) -> Result<()> {
    let mut o = Opts { words };
    let verb = o.positional("command")?;
    if restricted && verb != "redeem" && verb != "invite-info" {
```

**What it does**: `restricted` is `redeem-shell`. Through this entrance the first word may only be `redeem` or `invite-info` (look at the name suggested in an invitation).

**Why it is written this way**: `redeem-shell` and `shell` are the same code with one switch. A stranger's key comes through the only door of the house open to the whole internet, so the less that can be done behind it, the better. Both words share the same rate limit (chapter 9).

**The doorman is tightened too:** the sshd snippet from chapter 2 has a few more lines.

<!-- from deploy/sshd/teahouse.conf -->
```text
    # Defence in depth; every key line also carries `restrict`.
    DisableForwarding yes
    PermitTTY no
    PermitUserRC no
    X11Forwarding no
    AllowAgentForwarding no
    AllowTcpForwarding no
    AcceptEnv GIT_PROTOCOL
```

**What it does**: no port forwarding, no terminal, no user start-up scripts; the only environment variable accepted is the one git needs.

**Why it is written this way**: every key line already starts with `restrict`; writing it again here is defence in depth: if one of the two is wrong, the other still holds. `scripts/sshd-test.sh` tests exactly this: with all these settings removed, relying on `restrict` alone, forwarding is still refused.

## Exercise

On a server with a house, with a device key that has a seat:

```sh
ssh -T teahouse@203.0.113.7
ssh teahouse@203.0.113.7
```

**Result**: the first prints which rooms you sit in, in which seat. The second (without `-T`) first prints `PTY allocation request failed on channel 0`: the relay never hands out a terminal, and the line is harmless; the rest is the same as the first. The last two lines of `/var/lib/teahouse/log/audit.log` on the server are both `shell.info`.

Developers can skip sshd: `teahouse-relay --root <dir> local-ssh` reads public keys from a folder and runs the same forced command sshd would; `scripts/demo.sh` runs this way. It checks no identity at all and **must only be used on your own computer**.

## Summary

**In a word**: ushering.

**In a sentence**: sshd checks only keys; the usher checks only seats, then turns itself into git.

**In a paragraph**: sshd can prove "this person holds this key" but knows nothing of Teahouse's seats (premise). So sshd asks the relay each time for a line with a forced command: seated keys go to `shell`, strangers' keys to `redeem-shell`, which can only redeem invitations; the usher answers "does not exist" and "no seat" alike, then replaces itself with `git upload-pack` or `git receive-pack` (design). So a changed seat counts from the next connection, and the only entrance open to the internet understands a single word (consequence).

**New words**: `AuthorizedKeysCommand` · `authorized_keys` · `restrict` · `shell` · `redeem-shell` · `SSH_ORIGINAL_COMMAND` · `local-ssh` · defence in depth
