# Appendix B　Commands

[Preface](../../README.md) · Appendices: [A Laws](a-laws.md) · B Commands · [C Audit events](c-audit.md) · [D Glossary](d-glossary.md) · [E Known issues](e-known.md) · [F Design record](f-records.md)

The code is the authority: relay commands are the usage `teahouse-relay` prints without arguments (`relay/src/main.rs`), engine commands are `call` in `client/src/lib.rs`, and the returned JSON fields are in `client/src/model.rs` and `app/src/api/types.ts`.

## Relay: for the keeper, on the server

All start with `sudo -u teahouse teahouse-relay --root /var/lib/teahouse`.

| Command | Does |
|---|---|
| `init [--binary PATH] [--authorized-keys FILE]` | Create or repair the data directory and hooks; run again after moving the program |
| `found <id> --name NAME [--signboard TEXT] [--days 1-30] [--address HOST[:PORT]] [--kind machine [--agent A]]` | A founding invitation; whoever redeems it is host (chapter 2) |
| `open <id> --name NAME --host-id ID --host-name NAME --host-key KEY\|@FILE [--signboard TEXT]` | Open a room directly when the host's public key is at hand |
| `adopt <id> --from DIR --key KEY\|@FILE [--rev REV]` | Succession: reopen from the steward's copy (chapter 11) |
| `list` | All rooms |
| `members <id>` | A room's seats |
| `check [<id>]` | Check repositories, seating charts and configuration (runs daily) |
| `authorized-keys [--key BASE64]` | Authorisation lines for sshd (wiring A, chapter 7) |
| `sync-keys --file FILE` | Rewrite the relay's block of an `authorized_keys` file (wiring B) |
| `version` | Version |

Called by sshd and git: `shell <key>`, `redeem-shell <key>`, `hook pre-receive|post-receive`. Development only: `local-ssh <user@host> <command>`, which checks no identity.

## Relay: for members, over ssh

The engine calls these for you; plain ssh works too: `ssh -T teahouse@<house> <command>`. In arguments, single quotes quote (`--name 'Auntie Wang'`); nothing is expanded.

| Command | Who | Does |
|---|---|---|
| (no command) | A seated key | Print the rooms you sit in |
| `blob-has <id> <sha256>` | Seated | Whether the attachment exists |
| `blob-put <id> <sha256> <size>` | Seated | Upload an attachment, hash checked while receiving; 100 MiB each, 2 GiB per room by default |
| `blob-get <id> <sha256>` | Seated | Download an attachment |
| `blob-purge <id> <sha256>` | Host | Delete an attachment for good |
| `invite <id> [--role guest\|steward] [--name NAME] [--days 1-30] [--kind machine [--agent A]]` | Host | Create an invitation code |
| `uninvite <id> <first four>` | Host | Revoke an invitation |
| `redeem <code> [--name NAME] [--agent A]` | Any key, strangers included | Redeem an invitation or pairing code |
| `invite-info <code>` | Any key | See the name suggested for you; uses nothing up; failed guesses count against the rate limit |
| `rename <id> --name NAME [--member M]` | The member; for others: the host | Rename, the id stays |
| `pair [--name DEVICE] [--minutes 1-60]` | Seated | Create a pairing code |
| `unpair <id> <device name or SHA256:fingerprint>` | The member | Remove another of one's own devices |

## Engine

`teahouse-client [--root DIR] call <command> '<JSON>'`; the interface uses `invoke`, development `POST http://127.0.0.1:7377/v1/<command>`, all three word for word alike (chapter 17).

| Kind | Commands |
|---|---|
| Read (local only, no network) | `houses` `house` `problem` `archive` `file` `blob` `inbox` `drafts` `devices` `export` |
| Sync | `sync` `join` |
| Write: content | `note` `openProblem` `updateProblem` `addWork` `updateWork` `postNotice` `updateNotice` `propose` `withdraw` |
| Write: management (steward) | `setStatus` `removeNote` `adopt` `decline` |
| Write: management (host) | `seat` `invite` `purgeBlob` |
| Seats and devices | `redeem` `inviteInfo` `rename` `pair` `unpair` |
| Other | `markSeen` `discardDraft` `acceptHistory` `keepHistory` (when the house's history was changed, chapter 14) |

A guest calling a content write command gets a proposal instead, with `becameProposal: true`; management commands never convert, and anyone else calling them gets `forbidden`.

An error's `code` is one of: `not_found` `not_a_member` `forbidden` `invalid` `conflict` `offline` `relay_refused` `too_large` `history_changed` `internal`.

Other engine subcommands: `key` (print this device's public key), `serve` (development HTTP), `mcp` (chapter 16), `watch` (chapter 15), `dev-seed` (chapter 19).

## Deploying by hand, without the installer

```sh
# 1. The program owned by root (sshd's requirement for AuthorizedKeysCommand)
cargo build --release
sudo install -d -m 0755 /usr/lib/teahouse && sudo install -o root -g root -m 0755 target/release/teahouse-relay /usr/lib/teahouse/ && sudo ln -sf /usr/lib/teahouse/teahouse-relay /usr/local/bin/

# 2. An unprivileged system user and data directory
sudo useradd --system --home-dir /var/lib/teahouse --create-home --shell /bin/sh teahouse
sudo -u teahouse teahouse-relay --root /var/lib/teahouse init --binary /usr/lib/teahouse/teahouse-relay

# 3. sshd: look keys up live from the seating charts
sudo install -m 0644 deploy/sshd/teahouse.conf /etc/ssh/sshd_config.d/teahouse.conf
sudo sshd -t && sudo systemctl reload ssh

# 4. Daily check
sudo install -m 0644 deploy/systemd/teahouse-check.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now teahouse-check.timer
```

The relay verifies signatures with `ssh-keygen`, which must be on the server (it comes with the OpenSSH client).

## Plain git as a member

```sh
git clone teahouse@relay.example.org:wutong && cd wutong
git config user.email <id>@teahouse
git config gpg.format ssh && git config user.signingkey ~/.ssh/id_ed25519
git config commit.gpgsign true
```

Every commit must be signed and carry a `Problem:` line in its message. Use `ssh -T`: the relay never hands out a terminal, and without `-T` a harmless `PTY allocation request failed` is printed first.

## Tests

| Command | Tests |
|---|---|
| `cargo test` | Unit tests; `relay/tests/e2e.rs` tests every law and attack with real git |
| `./scripts/demo.sh` | A walk-through: opening, seating, proposals, refusals, succession |
| `./scripts/sshd-test.sh [A\|B]` | Behind real OpenSSH: both wirings, forwarding, audit, the engine; no root, about 15 s |
| `./scripts/deploy-test.sh` | Runs `install.sh` and Docker on a fresh Ubuntu |
| `python3 scripts/check-book.py` | This book's code excerpts are still where they were |
| `cd app && npm run check` | All translation keys present, type checks |
