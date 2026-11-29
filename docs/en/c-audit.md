# Appendix C　Audit events

[Preface](../../README.md) · Appendices: [A Laws](a-laws.md) · [B Commands](b-commands.md) · C Audit events · [D Glossary](d-glossary.md) · [E Known issues](e-known.md) · [F Design record](f-records.md)

`/var/lib/teahouse/log/audit.log` is append-only, one JSON object per line (chapter 10). Every line has `ts` (UTC), `event` and `pid`; the other fields depend on the event. The table lists the events `relay/src/` actually writes.

| Event | When | Fields |
|---|---|---|
| `shell.info` | Someone logs in without a command (`ssh -T`) | `key`, `houses` |
| `shell.read` | Clone or fetch, let through to `git upload-pack` | `house`, `member`, `key`, `role` |
| `shell.write` | Push, let through to `git receive-pack`; the hook judges next | `house`, `member`, `key`, `role` |
| `shell.denied` | The requested room does not exist, or the key has no seat there | `house`, `key`, `reason` |
| `shell.refused` | Not a git request: `bash`, `scp`, an odd path… **Watch this one** | `key`, `command`, `reason` |
| `push.allowed` | The hook let every branch through | `house`, `member`, `key`, `role`, `refs` |
| `push.denied` | The hook refused the whole push, or the pusher's seat was removed meanwhile | `house`, `member`, `key`, `role`, `refs`, `reasons` or `reason` |
| `push.applied` | `post-receive`: the branches really moved | `house`, `refs` |
| `seats.changed` | A push changed the seating chart on `main` | `house` |
| `keys.synced` | The `authorized_keys` file was rewritten (wiring B) | `file`, `keys` |
| `house.opened` | A room was opened | `house`, `member` (host), `commit` |
| `house.adopted` | Succession | `house`, `member` (new host), `from`, `previous_host`, `commit` |
| `relay.init` | `init` | `binary` |
| `invite.created` | The host created an invitation | `house`, `member`, `invite` (first four), `role`, `days` |
| `invite.redeemed` | An invitation seated a key | `house`, `member` (new), `key`, `invite` |
| `invite.failed` | A redemption failed: wrong code, expired, full, rate-limited… | `key`, `reason` |
| `invite.revoked` | The host revoked an invitation | `house`, `member`, `invite` |
| `pair.created` | A seated key created a pairing code | `key`, `pair` (first four), `minutes` |
| `pair.redeemed` | A pairing code added a device, one line per room | `house`, `member`, `key` (the new device), `pair` |
| `device.removed` | A member removed one of their devices | `house`, `member`, `key` (the removed one), `device` |
| `member.renamed` | A rename | `house`, `member` (who renamed), `target`, `old` |
| `blob.put` | An attachment was uploaded | `house`, `member`, `blob`, `size` |
| `blob.purged` | The host deleted an attachment | `house`, `member`, `blob`, `existed` |

## Not in the audit log

Requests sshd turns away before the relay runs appear only in sshd's own log (`journalctl -u ssh`):

| Attempt | sshd log |
|---|---|
| A key with no seat anywhere (only under the `authorized_keys` wiring; under wiring A it reaches `redeem-shell`, and anything else is `shell.refused`) | `Failed publickey for teahouse from … ssh2: ED25519 SHA256:…` |
| `-L` / `-W` port forwarding | `refused local port forward: originator …, target …` |
| `-R` remote forwarding | Nothing at `LogLevel VERBOSE`; the client sees `remote port forwarding failed` |

To see the key fingerprint at every successful or failed login, set sshd's `LogLevel` to `VERBOSE`.
