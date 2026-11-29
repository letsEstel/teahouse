# Chapter 15　Inbox and taking it all with you

Previous: [Syncing](14-sync.md) · Next: [Machine members](16-machines.md)

Teahouse has no push server: no machine watches the room for you and sends a notification to your phone when something happens. So when Zhou Xiaoman writes "@王阿姨 what is your number plate?" in a post, how does Auntie Wang find out?

## Notifications are computed

Auntie Wang's phone syncs and receives new commits. The engine looks at each new step and asks: does this concern me? If so, it is a notification.

| A step that concerns me | Example |
|---|---|
| Someone mentions me in a post | `@王阿姨`, `@wang` |
| Someone decides one of my proposals | The host adopts her time-sharing plan |
| Someone acts on a problem I raised or own | Zhou Xiaoman adds a result under 0001 |
| A new notice | The owners' committee meeting |
| Host, steward: someone's proposal is waiting | A new proposal |
| The house's history was changed | Chapter 14 |

What I did myself never notifies me. One step makes one notification, the most specific kind.

A notification's name is its commit's hash. However often a step is computed, on whichever device, it is the same notification. Each device keeps a small file `teahouse-inbox.json` in its copy: where the inbox starts (what came before is not news) and what has been seen.

So the inbox comes entirely from the room's own history. No third party knows who sent what to whom, and offline it is still there, only waiting for the next sync to grow.

## Not every @ is a mention

`wang@example.com` contains an @, but does not mention Auntie Wang. Engine and interface share one rule:

<!-- from client/src/inbox.rs -->
```rust
/// The members a text names, by the interface's rule (app/src/lib/mentions.ts,
/// `splitMentions`), so that mail addresses and domains are not mentions:
/// no letter, digit or `._%+-` right before the `@`; and a name ending in a
/// letter or digit must not run on into a letter, digit, `_` or `.x` (a
/// Chinese name may: `@陈立辛苦了`).
```

**What it does**: an @ directly after a letter, digit or `._%+-` belongs to an email address and does not count. A Latin name followed directly by a letter, digit, `_` or `.x` is part of a longer word or a domain and does not count. A Chinese name may run straight on: `@陈立辛苦了` ("@Chen Li, thanks for the hard work") mentions Chen Li.

**Why it is written this way**: the interface highlights mentions in a post, the engine decides who is notified. With different rules there would be "highlighted but nobody notified", or the reverse. So the comment names the file and function on the interface's side, and the two are kept word for word alike. The rule was settled in the latest change (#125).

## Taking the whole room with you

Under "Archive", "Take the whole room with you" makes the engine export a folder:

<!-- from client/src/export.rs -->
```rust
//! <to>/<house>-<YYYYMMDD>/
//!   <house>.bundle    every commit of main and of open proposals (git bundle v2)
//!   blobs/<sha256>    every attachment this device has
//!   files/…           main as plain files, attachments next to their references
//!   README.txt        what all this is
```

**What it does**: `.bundle` is git's own packing format, the whole history in one file; `blobs/` is every attachment this device has; `files/` is the current state as ordinary files any computer can open; `README.txt` explains what all this is.

**Why it is written this way**: `files/` is for people who do not use git: unpack and read. `.bundle` is for whoever wants to carry on: `git clone wutong.bundle` gives the full history with the original hashes, ready for a succession (chapter 11). Exporting needs neither the house nor a network; the data was always in your hands.

## Not yet

Notifications appear only in the app's inbox. The phone's and computer's system notification area does not alert yet: the app is not connected to system notifications.

## Exercise

In a real room:

1. Write a post containing `@` and another member's name, into the room.
2. On that person's device, sync and open the inbox.
3. Under "Archive", "Take the whole room with you", then open the exported folder.

**Result**: step 2 shows a notification of the mention, which your own device does not. The folder of step 3 holds `.bundle`, `blobs/`, `files/` and `README.txt`; on a computer with git, `git clone <id>.bundle x && git -C x log --oneline | wc -l` prints as many commits as the archive shows.

Machines (chapter 16) receive notifications without an interface: `teahouse-client watch --once` syncs once and prints every notification not yet printed, one JSON line each.

## Summary

**In a word**: computed.

**In a sentence**: notifications are computed from the room's own history; the data can be taken away whole at any time.

**In a paragraph**: a push service means a third machine knows who talks to whom and when, and must always be online (premise). So after syncing, each device computes from the new commits what concerns its own member, naming each notification by its commit hash; the rule for mentions is kept word for word alike in interface and engine; exporting puts the whole history, the attachments and plain files into one folder (design). So nobody watches the room for you and nobody knows what you received; the price is that notifications arrive only with the next sync (consequence).

**New words**: inbox · notification · mention · `teahouse-inbox.json` · export · git bundle · `watch`
