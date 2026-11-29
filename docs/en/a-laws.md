# Appendix A　The laws

[Preface](../../README.md) · Appendices: A Laws · [B Commands](b-commands.md) · [C Audit events](c-audit.md) · [D Glossary](d-glossary.md) · [E Known issues](e-known.md) · [F Design record](f-records.md)

These are all the laws the relay enforces. Each is tested by `relay/tests/e2e.rs` and `scripts/sshd-test.sh`; the rules themselves are in `core/src/rules.rs` and `core/src/members.rs`, and `relay/src/hook.rs` applies them to pushes. The numbering follows the old RELAY.md; law 20 is reserved for public viewing (#78), which does not exist yet.

| # | Law | Applies to | Chapter |
|---|---|---|---|
| 1 | Only keys on the seating chart can connect to a room; a room that does not exist and a room without your seat look identical | Read, write | 7 |
| 2 | Only `refs/heads/main` and `refs/proposals/<id>/<name>` exist. Tags and other branches are refused | All | 6 |
| 3 | `main` cannot be created, deleted or rewritten by a push: fast-forward only, even for the host | All | 8 |
| 4 | Guests land on `main` only by **adding** their own posts (`talk/…/<stamp>-<own id>.md`, with the references of the post's attachments in the same commit): no edits, no deletions, no merges, nothing else. Everything else goes to their own proposal namespace | Guest | 6 |
| 5 | Anyone may create, rework (force) or delete proposals in **their own** namespace; only host and steward may delete someone else's (cleaning up after deciding) | All | 6 |
| 6 | On `main`, the steward may change only `problems/`, `works/`, `board/` and `talk/`. Checked **per commit**, including what a merge itself introduces (`git diff-tree -c`) | Steward | 1, 8 |
| 7 | Every commit carries exactly one `Problem:` line: a four-digit number (whose `problems/<number>-*.md` exists in that commit), `board` (may touch only `board/` and `talk/board/`), `proposal` (posts about proposals; may touch only `talk/proposals/`) or `meta`. A post must sit under the topic its commit faces, and that problem or notice must exist in the same commit; a post about a proposal needs the proposal open or already decided | All | 6 |
| 8 | Commits with `Problem: meta` may land on `main` only from the host | Steward | 6 |
| 9 | `.teahouse/` holds only `members.toml`; a commit that changes it must leave a valid chart (1–15 seats, exactly one host, at most one steward, unique ids and keys, ed25519 only) | All | 4 |
| 10 | Paths that would become `.teahouse/` on Windows or macOS (`.TeaHouse/`, `.teahouse./`, `TEAHOU~1`) are refused | All | 6 |
| 11 | At most 64 branch updates and 5,000 new commits per push; pack ≤ 200 MiB; every received object is checked | All | 8 |
| 12 | Posts and notices are UTF-8 plain text of at most 32 KiB, with no control characters except tab and line breaks. A post's stamp is a real UTC time at most 10 minutes ahead of the relay's clock; display follows the order of entering `main`, not the stamp | All | 3, 6 |
| 13 | Every **new** commit a push brings must be signed (git's ssh signature) with a device key of its author `<id>@teahouse` that is on the chart **at the moment of the push**. Commits the relay already holds (an adopted proposal, say) and history are not checked again. Commits the relay writes itself for invitations, pairing and renaming arrive by no push; they are signed with the relay's own key, committer `Teahouse Relay`; the commits of opening and succession are currently **unsigned** (appendix E) | All | 8, 9 |
| 14 | On `main`, one `problems/<number>-*.md` per number. Proposals may collide; the host's engine renumbers on adoption | All | 6 |
| 15 | Attachments stay out of git: every `*.ref.md` is well-formed (`blob: sha256:…`, `size` ≤ 100 MiB, `type`) and, unless marked `purged`, its attachment is already in the store with that size. Binary files over 1 MiB are refused in git | All | 10 |
| 16 | Invitations: only the host creates them; one-time, 1–30 days, stored hashed; redeeming needs a free seat (≤ 15), a free steward seat for a steward invitation, and a key not yet in the room; rate-limited, audited. The seating commit is written by the relay, author the host | Host / holder of a code | 9 |
| 17 | `kind = "machine"` marks a machine member (older spelling `kind = "ai"`): a label, not a rank; any seat may be held by a machine, as the host decides. `agent` may appear only on machine members | All | 16 |
| 18 | A member may have several devices: `key` plus `[[device]]` tables naming them (`member`, optional `name`, `key`; `version = 2`), at most 5 in all. Each `[[device]]` names an existing member; every key in the chart is unique; ed25519 only. A commit signed by any of them is that member's | All | 4, 9 |
| 19 | Devices change by the host's own chart edits (law 8), or by the member: a pairing code adds a device to their seat in every room of the relay where they sit; from any of their devices they may remove another. The relay writes these commits (author the member, committer `Teahouse Relay`, `Act: seat`, `Device: add\|remove …`) and checks them like a push. Never the device in use, never the last one | The member / a device with a code | 9 |
| 21 | A name belongs to its owner: the host's name in an invitation is only a suggestion; members may change their own names, the host may change anyone's. Written by the relay (`Act: seat`, `Rename: <member>`); the id never changes; a new seat or name that another member already has (ignoring case) is refused; names that already repeat stay | The member / the host | 2 |

Laws 6–9 and 12 apply to every commit that would land on `main`, including commits from someone else's proposal. So a steward cannot adopt a guest's proposal that changes the seating chart; only the host can.
