# Chapter 1　Three kinds of seat

[Preface](../../README.md) · Next: [Opening a room](02-open.md)

Chen Li opened the room Wutong Lane No. 3 and is its host. One day he takes a job in another city and stops paying for the server. The parking plan has only reached its second version. What happens to the room?

The answer lies in the second seat.

## Five writes in one evening

Wutong Lane No. 3 has nine people. Chen Li is the **host**, Zhou Xiaoman the **steward**, Auntie Wang, Li Jianguo and five others are **guests**. Problem 0001 is called "Hard to find a parking space": 42 spaces, 57 cars.

The five writes below really happened (`scripts/demo.sh`, see the exercise); the right column is what the server said.

| Who | Does what | Result |
|---|---|---|
| Zhou Xiaoman (steward) | Adds the result "parking map" under problem 0001 | Accepted |
| Zhou Xiaoman (steward) | Changes her own seat in the chart to host | Refused: the steward may only change problems/, works/, board/ and talk/ |
| Auntie Wang (guest) | Adds the result "time-sharing plan" directly | Refused: guests cannot write main except adding their own posts under talk/; push a proposal instead |
| Auntie Wang (guest) | Submits the same plan as a proposal | Accepted, as the proposal `night-share` |
| Chen Li (host) | Adopts the proposal | Written into the room |

There is a single rule: **what may be written directly depends on the seat; everything else first becomes a proposal and waits for someone entitled to decide.**

When Chen Li has gone, Zhou Xiaoman holds a complete copy of the room. She can reopen it unchanged on another server, become its host, and Chen Li becomes a guest. Not one entry of the history is lost. This is **succession**, the subject of chapter 11.

## The three seats

| | Host ■ | Steward ▲ | Guest ● |
|---|---|---|---|
| How many | Exactly 1 | 0 or 1 | The rest, at most 15 in all |
| Reads | Everything | Everything | Everything |
| Writes directly | Everything, the seating chart included | Problems, results, notices, posts | Only their own new posts |
| Proposals | Adopts or declines | Adopts or declines (except those touching the chart) | Makes, reworks, withdraws their own |
| Removes others' posts | Yes | Yes | No |
| Invites people, changes seats | Yes | No | No |
| When the host is gone | — | Inherits the room | — |

A few words:

- **Problem**: one thing the room wants to get done, such as "Hard to find a parking space". Each has a number.
- **Result**: whatever is produced around a problem: plans, tables, pictures, attachments.
- **Post**: words written under a problem or a notice. Once written, never edited.
- **Proposal**: something a guest wants to add or change. Adopted, it is written into the room; declined, it stays in the history too.
- **Seating chart**: the file that records who sits in the room, in which seat.

The steward's limit is the seating chart: if a steward adopts a proposal that changes the chart, the server refuses it all the same. A steward can run things, but cannot promote anyone, themselves included.

A new problem proposed by a guest can for now only be declined by the host: declining it writes an entry "about the room itself", and such entries belong to the host alone.

## Close reading

The passage below decides who may write which file directly. It can be read without knowing how to program.

<!-- from core/src/rules.rs -->
```rust
pub const STEWARD_DIRS: &[&str] = &["problems/", "works/", "board/", "talk/"];
```

<!-- from core/src/rules.rs -->
```rust
pub fn may_write_on_main(role: Role, path: &str) -> bool {
    match role {
        Role::Host => true,
        Role::Steward => STEWARD_DIRS
            .iter()
            .any(|d| path.starts_with(d) && path.len() > d.len()),
        Role::Guest => false,
    }
}
```

**What it does**: it answers a yes-or-no question by seat: may this seat change this file directly? The host always may; the steward only if the file lies inside one of the four folders; the guest never. A guest's own posts are let through another way, covered in chapter 6.

**Why it is written this way**: the steward's rights are a list of where they may go, not a list of where they may not. If the room gains a new folder one day, the steward cannot touch it until someone adds it to the list. A forgotten entry leaves the steward with a little less power, never a little more.

The half-condition `path.len() > d.len()` closes a small gap: the folder `works/` itself does not count as "inside works/"; only files such as `works/0001/plan.md` do.

## Exercise

**Without a server**: in the app, choose "Look around the Walnut Garden first".

1. In "Wutong Lane No. 3" you sit in Chen Li's seat, the host. On the seats page the square is the host, the triangle the steward, the circle a guest; free seats are drawn too.
2. In "Kant Reading Circle" you sit in Xu Qing's seat, a guest. Change a result under one of the problems.

**Result**: in the Kant Reading Circle the change goes to "Make a proposal", and the button reads "Send to the host"; in Wutong Lane No. 3 the same action writes straight into the room.

**With a Linux computer or WSL**: run `./scripts/demo.sh` from the repository root. It opens a temporary room with real git and real signatures, performs the five writes above and a succession, prints all twelve steps, and ends with "演示结束。" (end of demo).

## Summary

**In a word**: seat.

**In a sentence**: what you may write directly is decided by your seat; the rest first becomes a proposal.

**In a paragraph**: a group getting something done needs someone who can decide, without that person owning everything (premise). So a room has three seats: the host may change anything, the steward runs the daily content and inherits the room when the host is gone, the guest may only post and propose; the server checks these limits, nobody relies on good manners (design). So a room has an owner yet does not vanish when the owner leaves; every idea of a guest has a place to go and someone answerable for it (consequence).

**New words**: room · host · steward · guest · seating chart · problem · result · post · proposal · adopt · succession
