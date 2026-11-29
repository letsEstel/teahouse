# Chapter 14　Syncing

Previous: [Local first](13-write.md) · Next: [Inbox and taking it all with you](15-inbox.md)

In October 2026, the machine that builds the apps could no longer connect to the development group's house; it reported "Relay 的主机钥匙变了" — the relay's host key had changed. The house was the same house, not a byte different. Why, from another computer, was it taken for an impostor?

Syncing itself first, then back to that story.

## Both sides moved

Auntie Wang wrote a post in the underground (chapter 13); at the same time Zhou Xiaoman added a result at home. Above ground, Auntie Wang's copy and the house's `main` have each moved one step, and neither is an ancestor of the other.

A sync has four steps:

1. **Fetch** the house's `main` and all proposal branches.
2. **Proposal branches**: a three-way comparison for each: what the house had at the last sync, what it has now, what is local. Unchanged locally: take the house's; changed locally: push ours.
3. **`main`**: behind, fast-forward; ahead, push; both moved, **replay** our commits on top of the house's `main`, signing them again. If a problem number we opened has meanwhile been taken by someone else, renumber.
4. **Push** all branches at once, so the house judges them together (chapter 8). If someone pushed between steps 1 and 4, the house refuses ours as "not a fast-forward", and the engine starts again from step 1, a few times at most. Only a refusal on the house's own terms counts as `relay_refused`.

So Auntie Wang's post lands after Zhou Xiaoman's result. Posts are shown in the order they entered the room (chapter 3), so hers appears after.

## History changed on the house

Replaying handles "both moved forward". There is another case: commits this device has seen are **gone** from the house.

`main` only moves forward (chapter 8), so normally this cannot happen. When it does, the repository on the house has been replaced: the host deleted something that should not stay and reopened the room, or the room was restored from a backup, or someone tampered with the house. The engine does not decide for anyone. The screen says:

> **This room’s history was changed in the house**
> The house’s version is missing N steps you had seen and has M new ones; K files differ.

Two buttons: "Accept the new version", or "Stay on the old version for now". Staying, the device can only read, not write, and can change its mind at any time.

This is the other side of "everyone holds a complete copy": if a server secretly rewrites history, every single device notices.

## The door plate: host keys

Back to the opening story. Chapter 3 told how the house recognises you. The other way round, your device must recognise the house: is this really our house, not an impostor on the network?

The means is the **host key**. Every ssh server has its own key, like a door plate. The first time a device connects to a house (redeeming an invitation, pairing), it records the plate's fingerprint in `known_hosts` in the engine folder; afterwards it compares every time, and stops with "host key changed" if they differ.

The trouble: **one server has three door plates.** Installing the system generates three host keys — Ed25519, ECDSA, RSA — all genuine, with different fingerprints. When connecting, the client first says "which plate would I like to see", and the server shows that one.

The engine back then recorded only the fingerprint, not which plate. Which plate it asked for next time depended on the habits of that computer's ssh history:

1. The build machine took its seat on a developer's computer. That computer normally used ssh to manage this server and was used to asking for Ed25519. So the recorded fingerprint was Ed25519's.
2. Key and record were stored in GitHub; the build machine afterwards ran on GitHub's machines.
3. GitHub's machine was brand new, without any habits, and asked for ECDSA in the default order.
4. The fingerprints did not match: stop.

The fix (PR #66): record which plate along with the fingerprint; afterwards ask only for that plate; on the first connection always ask for Ed25519 first, regardless of the computer's habits; for old records without the kind, try each in turn and fill it in.

<!-- from client/src/remote.rs -->
```rust
        Some(Pin {
            fp,
            kind: Some(kind),
        }) => match handshake(host, port, &kind)? {
            Ok((s, got)) if got == fp => s,
            // A different key, or none of that type any more.
            _ => return Err(host_key_changed(host)),
        },
```

**What it does**: this line of `known_hosts` holds the fingerprint `fp` and the plate's kind `kind`. The handshake asks the house to show only this kind, computes the fingerprint, and continues only if it equals the recorded one.

**Why it is written this way**: asking for one kind only, the outcome depends only on the house, not on the computer's habits. The same house shows the same plate on every device.

The four steps of a sync, at the top of `sync.rs`:

<!-- from client/src/sync.rs -->
```rust
//! 3. for `main`: fast-forward when behind, push when ahead, and when both
//!    moved, replays our commits on top of the relay's `main` (re-signed),
//!    renumbering a new problem whose number someone else took meanwhile;
//! 4. pushes everything in one push, so the relay judges it as a whole.
```

**Why it is written this way**: step 4 puts every branch into one push so the house judges it "all or nothing". In several pushes, half could get in and half be refused, and copy and house would no longer agree.

## Not yet

1. **The first time is blind trust.** What is recorded at the first connection is "the plate seen at that moment". If someone impersonated the house just then, the device would remember the false plate. Invitations now carry only an address, not the plate's fingerprint.
2. **When the house changes its plate, everyone is stopped.** Reinstalling, moving to a new server, replacing a leaked key: every device reports "host key changed", with no safe way to say this is normal. Succession (chapter 11) is bound to run into it.
3. **The interface does not yet explain "key changed" in plain words.**

The way forward, in order:

1. **Put the plate's fingerprint into invitations.** Invitations travel through a channel the host already trusts (a chat, in person); with the fingerprint inside, the first connection checks itself. Adding a device in Tailscale, or linking a device in Signal by QR code, works on this idea.
2. **Let the house's `relay_signing_key` vouch for its plate.** Devices remember the guarantor; when the house changes its plate, its signature lets devices through automatically. In a succession the old house or the host could vouch too.

Both change the invitation format and belong to the Teahouse protocol itself.

## Exercise

On a computer that already has a seat:

```sh
cat ~/.local/share/teahouse/known_hosts
```

Each line is `<house address> <fingerprint in hex> <kind of plate>`. On the house:

```sh
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
```

**Result**: converting the hex of the local line into `ssh-keygen`'s notation,

```sh
awk '{print $2}' ~/.local/share/teahouse/known_hosts | xxd -r -p | base64 | tr -d '='
```

prints the same as the part after `SHA256:` on the server. That is "the customer recognising the shop".

## Summary

**In a word**: door plate.

**In a sentence**: a sync joins what is new on both sides and pushes it at once; a device remembers the house's door plate and stops when it does not match.

**In a paragraph**: every device can write offline, and a house can be impersonated or tampered with (premise). So a sync fetches, compares, replays and pushes at once, starting over when someone got there first; when history this device has seen vanishes from the house, it stops and lets a person choose; devices remember the fingerprint and kind of the house's host key and look only at that plate (design). So writes made offline always find their place, and no server can hide a rewritten history from any device; but the first connection is still blind trust, and a changed plate still needs handling by hand (consequence).

**New words**: sync · fast-forward · replay · three-way · host key · `known_hosts` · trust on first use (TOFU) · history changed · libssh2
