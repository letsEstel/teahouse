# Chapter 13　Local first

Previous: [The local copy](12-copy.md) · Next: [Syncing](14-sync.md)

In the underground, Auntie Wang writes a post and taps "Write it into the room". No signal. Where is the post now? And if the house refuses it later, are her words lost?

## Four endings of one write

Every "write" command of the engine (post, raise a problem, add a result, propose…) follows the same order:

1. **Preflight**: check with `core/`'s rules first (chapters 4 and 6). Seat too low, text too long, wrong format: refused on the spot, nothing written.
2. **Write locally**: make a commit in the local copy and sign it.
3. **Try to send**: sync once (chapter 14).
4. **See what happened**:

| Ending | On screen | Local copy | Her words |
|---|---|---|---|
| Sent | Written in ✓ | Commit stays | In the room |
| No network | Saved here; sends when online | Commit stays, sent at the next sync | On the device |
| Refused by the house | The house did not accept this change, with reasons | Commit **taken back** | Saved as a draft: nothing you wrote is lost |
| Failed preflight | Explained on the spot | Untouched | Still in the input box |

So the post from the underground is, right now, a signed commit in the copy on her phone. Above ground, it goes out at the next sync.

One more case: a guest writes not a post but a result, a problem or a notice. The engine does not refuse; it turns it into a proposal, returns `becameProposal: true`, and the interface says "Sent to Chen Li, the host". A guest never has to work out first what they may write directly.

## Why preflight cannot replace the house

Preflight and house use the same `core/`, and most refusals happen in preflight, without a round trip. But passing preflight does not mean the house will accept:

- her seat may have been removed by the host meanwhile;
- someone may have taken the same problem number first;
- someone may have changed her engine to skip preflight.

The last one is the point. Laws can only be enforced where nobody can go around them, and that is the house. Preflight lets people know earlier; the house makes the rules true.

## Close reading

<!-- from client/src/write.rs -->
```rust
        let pushed = match link.sync() {
            Ok(sync::Outcome::Synced) => true,
            Ok(sync::Outcome::NoRemote) => false,
            Err(e) if matches!(e.code, Code::Offline) => false,
            Err(mut e) => {
                self.undo(&undo)?;
                let draft = self.client.save_draft(&self.house, command, args, &e)?;
                e.params.insert("draft".into(), draft);
                return Err(e);
            }
        };
```

**What it does**: after writing locally, sync once. A successful sync means "sent"; no network (`Offline`) also counts as success, the commit simply stays local; any other error first takes back the commit just written, saves the command and its arguments as they were into `<app data>/drafts/`, and only then hands the error to the interface.

**Why it is written this way**: a refused commit cannot stay local: it would be pushed again at the next sync, refused again, stuck forever. But what a person wrote must not be lost. So "the commit" and "what was written" are separated: the commit goes, the content goes into a draft, to be fixed and submitted again.

How a commit is made:

<!-- from client/src/commit.rs -->
```rust
//! Making commits the way every client must: on top of a known tree, with
//! the `Problem:` and `Act:` trailers of docs/zh/13-write.md, signed with the
//! device key in git's ssh signature format.
```

**What it does**: every commit is built on a known tree, its message ends with two lines `Problem:` and `Act:` (`Act:` records the kind of action, e.g. `note`, `propose`, `seat`), and it is signed with the device key in git's ssh signature format.

**Why it is written this way**: the engine does not use `git commit`, because there is no git program on a phone (chapter 12); it assembles commits with libgit2 and signs them with the key from chapter 5. The signature format is exactly git's own `gpg.format=ssh`, so the relay can verify it with `ssh-keygen`, and commits signed by members using plain git are accepted too. "On a known tree" means the engine changes git's objects directly, not through the working directory, so whatever another program did in the working directory cannot end up in a commit by accident.

## Exercise

In a real room:

1. Switch off the network, write a post. "Saved here; sends when online".
2. Switch it on; it becomes "Written in ✓".
3. As a guest, change a result. It becomes a proposal.

**Result**: the three steps match the table above. The "refused by the house" row is easiest to see on the test relay of chapter 3, by pushing from the command line a post stamped an hour ahead.

## Summary

**In a word**: local first.

**In a sentence**: write into your own copy first, then send; if refused, the commit goes back, the words stay.

**In a paragraph**: phones lose their signal, houses refuse, and what people write must not be lost because of either (premise). So every write is preflighted with the same `core/`, committed and signed locally, then synced; without a network it waits for the next sync, when refused the commit is taken back and the content saved as a draft; a guest's write beyond their seat becomes a proposal automatically (design). So a write always completes at once, offline too; the rules are still enforced only at the house, preflight just tells people sooner (consequence).

**New words**: preflight · draft · `becameProposal` · `Act:` trailer · `Offline` · `relay_refused`
