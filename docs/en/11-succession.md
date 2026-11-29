# Chapter 11　Succession

Previous: [Ledger and store](10-store.md) · Next: [The local copy](12-copy.md)

The question from the start of chapter 1: the host Chen Li is gone, and so is the server. The steward Zhou Xiaoman holds a complete copy. How does she carry on with the room? And is what she opens still the same room?

## The same history, another house

Step 10 of `scripts/demo.sh` does exactly this: the old relay is no longer used, and Zhou Xiaoman reopens the room on a new relay from her own copy.

```text
teahouse "wutong" re-opened by zhou — history kept up to cbbbabc4c4 — succession commit a53be0c070
previous host chenli now has a guest seat
梧桐里三号院 (3 / 15)
  guest    chenli           陈立
  host     zhou             周小满
  guest    wang             王阿姨
```

(The key column is left out here.) On the new relay, `main` holds the unchanged history up to `cbbbabc4c4`, every commit with the same hash as before; after it comes a single **succession commit** `a53be0c070` that changes only the seating chart: Zhou Xiaoman becomes host, Chen Li a guest, nothing else moves (`succeed()` from chapter 4).

The answer to "is it the same room?" is in the hashes. Every git commit is named by a hash of its content and of the commit before it; change anything in the past and every later name changes. On the new relay, every hash before `cbbbabc4c4` equals the old one, and any member can compare against their own copy: not a word of this history was changed.

## Who may succeed

Only the steward. The keeper runs the command on the new server:

```sh
teahouse-relay --root /var/lib/teahouse adopt wutong --from ~/clones/wutong --key @~/.ssh/id_ed25519.pub
```

`--from` is the steward's copy, `--key` the steward's public key.

<!-- from relay/src/admin.rs -->
```rust
    let members = members_at(&src, &tip)?;
    let Some(me) = members.by_key(&key) else {
        bail!("that key has no seat in this teahouse");
    };
    if me.role != Role::Steward {
        bail!(
            "only the steward (伙计) can re-open a room; {} is {}",
            me.id,
            me.role
        );
    }
```

**What it does**: reads the seating chart at the copy's latest `main`, finds this key's seat, and stops unless it is the steward's.

**Why it is written this way**: the judgement rests on the chart in the copy, not on anything on the new server, which holds nothing yet. The steward's seat was written into the chart by the host himself; the right to succeed is what the host gave back then.

The history is then imported unchanged and checked with `git fsck`:

<!-- from relay/src/admin.rs -->
```rust
        let refspec = format!("{tip}:refs/heads/main");
        git.run(&["fetch", "--quiet", "--no-tags", &src_dir, &refspec])?;
        git.run(&["fsck", "--no-progress", "--no-dangling"])?;
```

**What it does**: fetches the copy's `main` as it is, then has git check that every object is complete.

**Why it is written this way**: what is fetched is the commits themselves, not "copy the files and commit them again". Committing again would produce a new set of hashes: a new room that looks alike, not the same room.

## Not yet

The part of this chapter that most needs saying plainly.

1. **Succession is manual.** Other members' devices do not discover that the room has moved. Zhou Xiaoman must tell everyone the new house's address, and everyone takes their seat again. v0.2 plans "verifiable succession notices" so clients follow automatically; they do not exist yet.
2. **Succession does not need the steward's own signature.** `adopt` checks only that "this public key is the steward's", not that whoever runs the command holds the steward's private key. Public keys are public, so a guest with a copy could open, on another server, a "succession" in which the steward has become host. Clients do not follow automatically now, so the harm is limited; before automatic following (point 1) is built, this must be fixed: a succession notice must be signed with the steward's device key.
3. **The succession commit is unsigned.** Author and committer are both written as the steward, with the email `<id>@teahouse.invalid` ("Not yet" in chapter 9).
4. **A new house has a new host key.** Every device reports "host key changed", and there is no safe way yet to tell everyone this is a normal move (chapter 14).

## Exercise

Run `./scripts/demo.sh` and read step 10. Then run it again keeping the demo directory:

```sh
KEEP=1 ./scripts/demo.sh
```

The last line says where the directory was kept; in it, `relay/` is the old house and `relay2/` the new one.

**Result**: `git log --format=%h main` in `houses/wutong.git` of each house: the new house's output has one more line at the top, and every line below is identical.

## Summary

**In a word**: the same history.

**In a sentence**: the steward reopens the room unchanged on a new house from their own copy, adding one commit that changes the seating chart.

**In a paragraph**: every member holds the whole history, so data is not lost when the server stops; but "being able to fork" is nothing special — the hard part is which fork counts (premise). Teahouse writes the answer into the seating chart: the steward the host appointed is the heir; succession imports the history unchanged, hashes and all, and adds one succession commit (design). So a room can be shut down without disappearing; but "who decides" still rests for now on the members recognising it themselves — automatic succession, signed by the steward, is not built yet (consequence).

**New words**: succession · heir · `adopt` · succession commit · `Succession-From:` · `git fsck` · hash chain
