# Anhang C　Prüfereignisse

[Vorwort](../../README.de.md) · Anhänge: [A Gesetze](a-laws.md) · [B Befehle](b-commands.md) · C Prüfereignisse · [D Glossar](d-glossary.md) · [E Bekannte Probleme](e-known.md) · [F Entwurfsprotokoll](f-records.md)

`/var/lib/teahouse/log/audit.log` wird nur angehängt, ein JSON-Objekt pro Zeile (Kapitel 10). Jede Zeile hat `ts` (UTC), `event` und `pid`; die übrigen Felder hängen vom Ereignis ab. Die Tabelle führt die Ereignisse auf, die `relay/src/` wirklich schreibt.

| Ereignis | Wann | Felder |
|---|---|---|
| `shell.info` | Jemand meldet sich ohne Befehl an (`ssh -T`) | `key`, `houses` |
| `shell.read` | Klonen oder Holen, an `git upload-pack` durchgelassen | `house`, `member`, `key`, `role` |
| `shell.write` | Push, an `git receive-pack` durchgelassen; als Nächstes urteilt der Hook | `house`, `member`, `key`, `role` |
| `shell.denied` | Den verlangten Raum gibt es nicht, oder der Schlüssel hat dort keinen Platz | `house`, `key`, `reason` |
| `shell.refused` | Keine git-Anfrage: `bash`, `scp`, ein seltsamer Pfad… **Darauf achten** | `key`, `command`, `reason` |
| `push.allowed` | Der Hook hat jeden Zweig durchgelassen | `house`, `member`, `key`, `role`, `refs` |
| `push.denied` | Der Hook hat den ganzen Push abgelehnt, oder der Platz der pushenden Person wurde inzwischen entfernt | `house`, `member`, `key`, `role`, `refs`, `reasons` oder `reason` |
| `push.applied` | `post-receive`: Die Zweige haben sich wirklich bewegt | `house`, `refs` |
| `seats.changed` | Ein Push hat den Sitzplan auf `main` geändert | `house` |
| `keys.synced` | Die `authorized_keys`-Datei wurde neu geschrieben (Verkabelung B) | `file`, `keys` |
| `house.opened` | Ein Raum wurde eröffnet | `house`, `member` (Gastgeber), `commit` |
| `house.adopted` | Nachfolge | `house`, `member` (neuer Gastgeber), `from`, `previous_host`, `commit` |
| `relay.init` | `init` | `binary` |
| `invite.created` | Der Gastgeber hat eine Einladung erstellt | `house`, `member`, `invite` (erste vier), `role`, `days` |
| `invite.redeemed` | Eine Einladung hat einem Schlüssel einen Platz gegeben | `house`, `member` (neu), `key`, `invite` |
| `invite.failed` | Ein Einlösen ist gescheitert: falscher Code, abgelaufen, voll, ratenbegrenzt… | `key`, `reason` |
| `invite.revoked` | Der Gastgeber hat eine Einladung widerrufen | `house`, `member`, `invite` |
| `pair.created` | Ein Schlüssel mit Platz hat einen Kopplungscode erstellt | `key`, `pair` (erste vier), `minutes` |
| `pair.redeemed` | Ein Kopplungscode hat ein Gerät hinzugefügt, eine Zeile pro Raum | `house`, `member`, `key` (das neue Gerät), `pair` |
| `device.removed` | Ein Mitglied hat eines seiner Geräte entfernt | `house`, `member`, `key` (das entfernte), `device` |
| `member.renamed` | Eine Umbenennung | `house`, `member` (wer umbenannt hat), `target`, `old` |
| `blob.put` | Ein Anhang wurde hochgeladen | `house`, `member`, `blob`, `size` |
| `blob.purged` | Der Gastgeber hat einen Anhang gelöscht | `house`, `member`, `blob`, `existed` |

## Nicht im Prüfprotokoll

Anfragen, die sshd abweist, bevor das Relay läuft, erscheinen nur im eigenen Protokoll von sshd (`journalctl -u ssh`):

| Versuch | Protokoll von sshd |
|---|---|
| Ein Schlüssel ohne Platz irgendwo (nur bei der Verkabelung mit `authorized_keys`; bei Verkabelung A erreicht er `redeem-shell`, und alles andere ist `shell.refused`) | `Failed publickey for teahouse from … ssh2: ED25519 SHA256:…` |
| Portweiterleitung mit `-L` / `-W` | `refused local port forward: originator …, target …` |
| Entfernte Weiterleitung mit `-R` | Nichts bei `LogLevel VERBOSE`; der Client sieht `remote port forwarding failed` |

Um bei jeder erfolgreichen oder gescheiterten Anmeldung den Fingerabdruck des Schlüssels zu sehen, `LogLevel` von sshd auf `VERBOSE` setzen.
