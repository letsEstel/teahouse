# Chapter 3　The life of a post

Previous: [Opening a room](02-open.md) · Next: [The seating chart](04-chart.md)

Under problem 0001, Auntie Wang writes: "After seven in the evening, outside cars take spaces 3 to 8." She taps "Write it into the room", and the screen says "Written in ✓".

On a test machine, without the network, this takes 64 milliseconds (median of ten pushes; fastest 59, slowest 81). Whose hands does the post pass through in those 64 milliseconds?

## A shop that only serves regulars

Think of the house as a shop that only lets in regulars. A post passes through five pairs of hands:

| | Who | Like | Asks |
|---|---|---|---|
| 1 | sshd | Doorman | Do you really own this key? |
| 2 | The relay's shell | Usher | Does this key have a seat in this room? Here to look or to write? |
| 3 | git | Receiving clerk | Puts the goods in quarantine; the shelves stay as they are |
| 4 | The relay's hook | Inspector | Does every item obey the laws? |
| 5 | git | Shelving | All good: on the shelf. One bad item: the whole lot goes back |

After shelving, someone keeps the books: who, when, what. The other members' devices pull the post at their next sync.

Hands 1, 3 and 5 were not written by Teahouse: the doorman is OpenSSH, receiving and shelving are git. Teahouse wrote only the usher and the inspector.

## First, the doorman: what sshd is

**ssh** is an encrypted phone line from your device to a server. Others can see that a call is taking place, but not understand it.

For a call to connect, someone must pick up at the other end. **sshd** is the program on the server that waits by the phone and answers. The final d stands for daemon: always waiting in the background. Almost every Linux server has it; remote login to servers everywhere relies on it, and has for more than twenty years.

When sshd answers, it does two things:

1. **Checks who is calling.** It asks for a key, not a password. Your device holds the private half of a key, the server knows the public half. sshd sets a mathematical puzzle that only the holder of the private half can answer. The private half never crosses the network.
2. **Does what you ask.** Normally it gives you a command line, and you may do anything on the server.

Teahouse cannot allow the second: a guest could log in and edit files directly. So Teahouse changes two of sshd's settings (the file from chapter 2):

- **Where to look up keys**: not in a file; ask the relay every time "is this key on a seating chart?"
- **After the check**: no command line. Whatever you want, sshd hands you to the relay only, telling it "this is the key". This is a **forced command**.

So "the relay sits behind OpenSSH" means: sshd stands at the door checking keys; the relay stands inside deciding where you may go.

## Nine steps

Auntie Wang's post, end to end:

1. The **interface** hands the sentence to the **engine** with a single command, `note`. The interface knows nothing of git or ssh.
2. The **engine** writes a file `talk/0001/20261129T000558Z-wang.md` in her local copy: problem number, time, her id. It makes a commit whose message carries the line `Problem: 0001`, and signs it with this device's key.
3. The post is now on her device; losing the network will not lose it. Offline, the screen says "Saved here; sends when online". The engine goes on to try a push.
4. **sshd** uses her public key to confirm she holds the private half, then lets her run nothing but `teahouse-relay shell <her key>`.
5. **The relay's shell** checks the seating chart: does this key have a seat in `wutong`? Yes. She wants to write, so the shell replaces itself with `git receive-pack`.
6. **git** puts the new commit in quarantine, leaves `main` where it is, and runs the `pre-receive` hook.
7. **The relay's hook** checks one item after another: is the signature good? Is the signer the person named in the file name? Is there a `Problem:` line? Does problem 0001 exist? She is a guest — does this push only add one post of her own? Is the time stamp more than ten minutes ahead of the server's clock?
8. All good: git moves `main` one step. Anything wrong: the whole push is void, the engine receives the reasons, the interface shows "The house did not accept this change." with the reasons, and what she wrote goes into a draft; nothing is lost.
9. The other members' devices receive the commit at their next sync. From then on it is in everyone's hands, with its content, its signature and its place in history.

## When it is refused

The four pushes below were made as a guest; the right column is the house's answer, verbatim.

| Pushed | The house's answer |
|---|---|
| A new post of her own | Accepted |
| An edit to a post she wrote earlier | posts are never edited, add a new post instead |
| A post stamped an hour from now | a stamp may be at most 10 minutes ahead of the relay's clock |
| A post whose file name carries someone else's id | is signed by zhou, not by you; name your post …-wang.md |

The third allows ten minutes because a phone's clock may be off. Stamps in the past are fine: that may simply be a post written offline and sent later. Posts are shown in the order they entered the room, not by the time in the file name, so changing the stamp gains nothing.

## Close reading

**How the doorman hands people to the usher.** sshd asks the relay "do you know this key?" and the relay answers with one line:

<!-- from relay/src/admin.rs -->
```rust
            format!(
                "restrict,command=\"{binary} --root {root_s} shell {}\" {} teahouse",
                k.blob_b64(),
                k.openssh()
            )
```

**What it does**: it builds an "authorized key" line in sshd's own format. In the middle is the key itself; in front, `command="… shell …"` is the forced command, and `restrict` turns off port forwarding, terminals and every other extra.

**Why it is written this way**: this is sshd's own syntax, in use for more than twenty years; Teahouse invented none of it. A key that is on no seating chart gets a line too, only with `redeem-shell` as the command: it can redeem an invitation and nothing else (chapters 7 and 9).

**How the usher hands the key to the inspector.** Before replacing itself with git, the shell first clears a set of environment variables, then sets three itself:

<!-- from relay/src/shell.rs -->
```rust
    ] {
        cmd.env_remove(v);
    }
    cmd.env("GIT_CONFIG_NOSYSTEM", "1");
    cmd.env("TEAHOUSE_KEY", key.blob_b64());
    cmd.env("TEAHOUSE_HOUSE", &id);
    cmd.env("TEAHOUSE_ROOT", &root_str);
    let err = cmd.exec();
```

The hook needs those variables first thing, and refuses without them:

<!-- from relay/src/hook.rs -->
```rust
pub fn pre_receive(root: &Root) -> Result<()> {
    let key_b64 = env("TEAHOUSE_KEY")?;
    let house = env("TEAHOUSE_HOUSE")?;
    let key = PublicKey::from_blob_b64(&key_b64)?;
    let updates = read_updates(io::stdin().lock())?;
    let git = Git::inherited();

    let members = members_at(&git, MAIN_REF)?;
```

**What it does**: the shell and the hook are two runs of the same program, with git in between. The shell passes "which key is pushing, to which room" to the hook through environment variables. Without them, the hook answers "pushes must arrive through the relay".

**Why it is written this way**: clear first, then set. Someone pushing cannot bring their own `TEAHOUSE_KEY` to pose as someone else, because the shell deletes it first. And a push that bypasses the shell never gives the hook a key, so nothing is let through.

The last line, `members_at(&git, MAIN_REF)`, reads the seating chart on `main` as it is now — the chart **before** this push. Chapter 8 explains why this line is the key to the whole design.

## Why not write it ourselves

In security, the most dangerous code is code you wrote yourself. Teahouse stands as far as it can on things that have survived decades of attack:

| Need | Provided by | In use since |
|---|---|---|
| Recognising people, encrypted transport | OpenSSH | 1999 |
| Storage, sync, history | git | 2005 |
| Interception and judgement | git hooks | 2005 |
| Signatures | ed25519 | 2011 |

So the relay has no network service of its own, parses no network protocol and does not keep running: for each connection it starts, judges and exits. What keeps running is sshd. The relay does the one thing nobody else had done: **judge by seat**.

There is a classic paper on this way of thinking: Saltzer and Schroeder, *The Protection of Information in Computer Systems* (1975). Teahouse uses four of its principles:

- **Economy of mechanism**: the less code to audit, the better. The relay uses no third-party libraries; every line deciding who gets in is in this repository.
- **Fail-safe defaults**: when in doubt, refuse.
- **Complete mediation**: every commit, every path, every time; nothing is waved through because it passed a moment ago.
- **Least privilege**: a guest can only add their own posts; a steward cannot touch the seating chart.

## Exercise

**In the app**: in a real room, switch off the network and write a post. The screen says "Saved here; sends when online". Switch the network on, wait for "Written in ✓", then sync another device and see the post there.

**On the command line** (Linux or WSL): run `./scripts/demo.sh` and read step 11, the last five lines of the audit log. Each line is one event: `shell.write` is the usher letting someone in to write, `push.denied` is the inspector refusing, followed by the reasons.

**Result**: every line of the audit log matches one of the nine steps.

## Summary

**In a word**: five pairs of hands.

**In a sentence**: doorman and shelving are other people's old code; Teahouse writes only the usher and the inspector.

**In a paragraph**: a group does not need "a server that stores my things" but "a place nobody can bypass that decides who wrote what and whether they may" (premise). So Teahouse puts its checks at two gates that cannot be bypassed anyway: after checking a key, sshd can only hand the person to the relay, and after receiving goods, git must ask the hook first; the relay itself does not keep running, does not listen on the network and uses no third-party libraries (design). So between the tap of a button and the post entering the room, every stage asks the post a question; if it cannot answer, it returns to your drafts, not a word lost (consequence).

**New words**: ssh · sshd · forced command · engine · push · quarantine · hook · `pre-receive` · `post-receive` · audit log · sync
