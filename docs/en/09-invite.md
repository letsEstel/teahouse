# Chapter 9　Invitations and pairing

Previous: [Inspecting the goods](08-hook.md) · Next: [Ledger and store](10-store.md)

An invitation code is 16 characters after `TH-`. How long would it take to guess one? And if someone stole the house's disk, could they find unused codes on it?

## Li Jianguo takes a seat, then adds his computer

On a test relay:

1. The host Chen Li: `invite wutong --name 'Li Jianguo'`. The relay prints `TH-JD9S-7JPY-E6DJ-MK6T`.
2. Li Jianguo's new key: `redeem TH-JD9S-7JPY-E6DJ-MK6T`. The relay prints `house wutong` and `member li-jianguo`.
3. The same key redeems again: this invitation is not valid (mistyped, revoked or already used).
4. Li Jianguo: `pair --name 电脑` gives the pairing code `TH-QK80-AT8G-8F65-C529`.
5. The new key on his computer: `redeem TH-QK80-…`, again `house wutong` and `member li-jianguo`. The chart becomes `version = 2` with one `[[device]]` named "电脑" (computer).
6. Removing "电脑" with that very key: this is the device you are using; remove it from another of your devices.

Invitation codes and pairing codes look alike; `redeem` takes both and the relay tells them apart. The differences:

| | Invitation code | Pairing code |
|---|---|---|
| Made by | The host | Any seated key, for itself |
| Valid for | 1 to 30 days, 7 by default | 1 to 60 minutes, 10 by default |
| Redeeming gives | A new seat | Another device for an existing seat, in **every** room where that key sits |
| Uses | Once | Once |

## Unguessable, unstealable

An invitation code is 80 random bits: 10 bytes from the operating system's `/dev/urandom`, written as 16 characters of Crockford Base32 (no I, L, O, U, so they cannot be confused with 1, 0, V).

A guesser faces three limits: at most 5 failures per key per hour; at most 30 attempts a minute from everyone together; at most 50 unused invitations per house at a time. Even with all 50 open and 30 tries every minute, guessing one takes 7.7 × 10¹⁴ years on average.

Stealing the disk does not help: the house stores only the SHA-256 of a code, never the code.

<!-- from relay/src/invites.rs -->
```rust
pub(crate) fn code_hash(code: &str) -> String {
    teahouse_core::sha256::hex(format!("teahouse-invite:{code}").as_bytes())
```

**What it does**: prefixes the code with `teahouse-invite:` and takes the SHA-256. The founding invitation I generated, `TH-6G1B-T5QX-TJQ2-EB19`, is stored on the relay as the file `a134886fcd5e….inv`; computing the SHA-256 of `teahouse-invite:6G1BT5QXTJQ2EB19` myself, it begins with `a134886fcd5ef2c0`. The file holds only the first four characters `6G1B`, the seat, and the creation and expiry times.

**Why it is written this way**: on redemption, the relay hashes the code it receives and looks for a file of that name. The code itself is printed once, when it is made. The prefix `teahouse-invite:` makes the hash meaningful only here; the same input elsewhere (for attachments, say) gives a different value.

## The relay writes on your behalf

Taking a seat is not a push: the newcomer has no seat yet and cannot push. So the relay writes this commit itself:

```text
author 陈立 <chenli@teahouse>
committer Teahouse Relay <relay@teahouse>
gpgsig -----BEGIN SSH SIGNATURE-----

Li Jianguo 入座（邀请）

Problem: meta
Act: seat
Invite: JD9S
```

The author is the host: he sent the invitation. The committer is Teahouse Relay, signing with the relay's own key `relay_signing_key`. The trailers record that this is a seating, and which invitation (first four characters). Pairing and renaming are written the same way, with trailers such as `Device: add 电脑` or `Rename: …`.

A commit the relay writes obeys the same laws as a push:

<!-- from relay/src/invites.rs -->
```rust
        let cx = Context {
            git: &house.git,
            pusher: members.host(),
            now: now(),
            blobs: &blobs,
            signers: None,
        };
        let problems = hook::check_update(
            &cx,
```

**What it does**: treats the relay's commit as if "pushed by the host" and hands it to `check_update` from chapter 8. `signers: None` means it is not checked against members' signatures, since the relay signed it itself.

**Why it is written this way**: the relay writes on others' behalf in several places: invitations, pairing, removing devices, renaming. If each had its own checks, sooner or later one would miss a law. All of them go through the same function; the laws are written once.

After the checks, the commit lands on `main` by **compare-and-swap**: `main` moves only if it is still where it was when the relay read the chart. If someone pushed meanwhile, the relay reads the chart again and starts over, at most five times.

## Not yet

- Members' clients do not yet verify the signatures on commits the relay writes.
- The commits that open a room and that hand it to an heir are different from the above: author and committer are both the host (or heir), with the email `<id>@teahouse.invalid`, and **no signature**. Law 13 and the old RELAY.md said they were "signed with the relay's key"; that does not match the code: I opened a room and ran a succession on a test relay, and neither commit was signed. Either the code or the law's wording must change; appendix E records it.
- Blind trust on the first connection to a house (chapter 14). An invitation carries only an address, not the fingerprint of the house's host key.

## Exercise

On the server, as host, create an invitation in the app, then:

```sh
sudo ls /var/lib/teahouse/invites/wutong/
sudo cat /var/lib/teahouse/invites/wutong/*.inv
```

**Result**: the file name is 64 hexadecimal digits; its content holds the first four characters of your code but not the other twelve. The file name can be checked with Python:

```sh
python3 -c "import hashlib; print(hashlib.sha256(b'teahouse-invite:' + b'the code without TH- and dashes').hexdigest())"
```

## Summary

**In a word**: on behalf.

**In a sentence**: invitation codes are stored only as hashes; seats are written by the relay and judged like any push.

**In a paragraph**: ordinary people cannot and should not copy public keys around (premise). So the host sends an 80-bit one-time code, the house keeps only its hash, and on redemption the relay writes a seating commit in the host's name, signs it with its own key, runs it through the same checks as a push, and lands it on `main` by compare-and-swap; pairing a second device is the same mechanism (design). So adding a person or a device is one paste, codes can be neither guessed nor stolen, and each seating leaves its author, the relay as writer and the code's first four characters in the history (consequence).

**New words**: invitation code · pairing code · Crockford Base32 · rate limit · relay-written commit · `relay_signing_key` · compare-and-swap · `Act: seat`
