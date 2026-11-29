# Appendix E　Known issues

[Preface](../../README.md) · Appendices: [A Laws](a-laws.md) · [B Commands](b-commands.md) · [C Audit events](c-audit.md) · [D Glossary](d-glossary.md) · E Known issues · [F Design record](f-records.md)

The "Not yet" sections of all chapters, gathered here by importance. As of `main` 829a447 (2026-11-09).

## Security and trust

| # | Issue | Consequence | Direction | Chapter |
|---|---|---|---|---|
| 1 | Content is not encrypted | The keeper can read every room in the house | End-to-end encryption, not designed yet | 2 |
| 2 | The first connection to a house is blind trust; invitations carry an address but not the host key's fingerprint | If someone impersonates the house at that moment, the device trusts them from then on | Put the fingerprint into invitation and pairing codes | 2, 14 |
| 3 | When a house changes its host key (reinstall, move, succession), every device reports "host key changed", with no safe way to say this is normal | Succession is bound to hit this; each device must be handled by hand | Let `relay_signing_key` vouch for the host key | 11, 14 |
| 4 | `adopt` checks only the steward's public key, not a signature by the steward | Anyone with a copy can open a "succession" in the steward's name; clients do not follow automatically yet, so the harm is limited | A succession notice signed with the steward's device key, before automatic following is built | 11 |
| 5 | The commits of opening and of succession are unsigned; author and committer are the host or heir, email `@teahouse.invalid`. The old RELAY.md and law 13 said they were signed with the relay's key, which does not match the code | The very first entry of the history and the succession entry carry no signature to verify | Change the code to sign with `relay_signing_key`, or change the law's wording | 9 |
| 6 | Clients do not verify the signatures on commits the relay writes (invitations, pairing, renaming) | If the relay is compromised, clients accept its seat changes as they are | Clients remember the relay's signing key and verify | 9 |
| 7 | The device key is an ordinary file in the app data folder (0600), not in the system keychain | Any program of the same system user can read it | Move it into the keychain when packaging | 12, 16 |
| 8 | Only invitations are rate-limited; everything else relies on sshd's `MaxStartups` and `MaxSessions` | With wiring A, any key on the internet can open a `redeem-shell` session | Keep `MaxStartups` at its default or lower; fail2ban and the like later | 7 |

## Features

| # | Issue | Chapter |
|---|---|---|
| 9 | Succession is manual: members' devices do not follow to the new house by themselves (v0.2 plans "verifiable succession notices") | 11 |
| 10 | The system notification area does not alert; notifications live only in the app's inbox | 15 |
| 11 | Official releases are not automated; CI publishes only nightly | 20 |
| 12 | Hosting (we run the house, others book rooms) does not exist | 2 |
| 13 | Links between rooms (Yunxiang) do not exist | — |
| 14 | No web version, only a feasibility study (appendix F) | — |
| 15 | No ready-made command-line engine for Linux; it must be built from source | 16 |
| 16 | Font sizes and spacing have no common variables | 18 |
| 17 | The German has not been reviewed by a native speaker | 19 |

## Verified on one version only

The relay is verified behind OpenSSH 9.6p1 (Ubuntu 24.04) only, with both wirings, run by CI on every push. From 9.8 on, sshd splits off `sshd-session`; this should not matter, but has not been tried.
