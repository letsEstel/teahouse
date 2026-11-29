# Appendix F　Design record

[Preface](../../README.md) · Appendices: [A Laws](a-laws.md) · [B Commands](b-commands.md) · [C Audit events](c-audit.md) · [D Glossary](d-glossary.md) · [E Known issues](e-known.md) · F Design record

The chapters describe how things are. This appendix records how they came to be: each decision, and what it replaced. The original drafts, proposals and incident reports (INVITE.md, DEVICES.md, MCP.md, IDENTITY.md, WEB.md and others) are in the git history; `git log --all -- docs/INVITE.md` finds them.

## Decisions, by date

| Date | Decision | Replaced | Now in chapter |
|---|---|---|---|
| 2026-10-18 | A room is not a place to chat: no real-time chat, no "typing…", no read receipts; only notices and posts that are never edited | — | 3 |
| 2026-10-18 | One colour, one meaning: red, yellow and blue only for the three seats | Red meaning host, pending, deletion and occupied at once | 18 |
| 2026-10-19 | Client first, local first: a complete copy on every device; the relay is meeting point and enforcer | Web first | 12 |
| 2026-10-19 | Seats by invitation code, so ordinary people never handle public keys; codes stored hashed; strangers' keys may only `redeem` | The host collecting public keys by hand | 9 |
| 2026-10-20 | No line between people and AIs; `kind` is only a label, a machine may hold any seat | Draft: "AIs may only be guests" | 16 |
| 2026-10-20 | Several devices per person: `[[device]]` tables, `version = 2`, at most 5 each, a pairing code valid for every room, machines may pair too | Drafted `keys = [...]` and `[[member.key]]`: rejected, as they would loosen the parser | 4, 9 |
| 2026-10-20 | Law 13 tightened: the signing key must be on the chart at the moment of the push | "Appeared in any version of the chart": a removed device could still sign new commits | 8 |
| 2026-10-20 | Web version only as a feasibility study: isomorphic-git in the browser; an HTTPS entrance where the device key signs a random challenge in exchange for a short-lived token, then the same shell and hook; browser storage can be wiped, so only a light window; libgit2 stays for now | — | appendix E #14 |
| 2026-10-25 to 26 | Host key incident: record the kind of plate with the fingerprint, look only at that one, always ask for Ed25519 first on first contact (#49, #64, #65; fixed for good by #66) | Fingerprint only | 14 |
| 2026-11-07 | The steward as administrator: may adopt and decline proposals (chart and `meta` still the host's alone); law 5 loosened so the steward may delete others' proposal branches (#91) | Only the host decided proposals | 1, 6 |
| 2026-11-08 | The name table: house / room / host / steward / guest / keeper / Walnut Garden / stall | Teahouse / owner / tea guest | appendix D |
| 2026-11-08 | Machine members renamed `kind = "machine"`, ids `bot-`; `ai` kept as the older spelling | `kind = "ai"` | 16 |
| 2026-11-08 | The command-line engine's release file renamed `teahouse-engine-cli-windows-x64.exe`, so it is not taken for a second installer | `teahouse-client-windows-x64.exe` | 20 |
| 2026-11-09 | An @ in mail addresses and domains is not a mention; one rule for interface and engine (#125) | — | 15 |

## Still open

- When succession takes effect (signed in advance by the host? after a period of inactivity?), and how clients verify a succession notice and follow automatically.
- The address format for links between rooms, e.g. `teahouse://<relay>/<room id>@<commit hash>/<path>`.
- Who runs relays; the legal risk of running a relay in a region with censorship.
