# Anhang B　Befehle

[Vorwort](../../README.de.md) · Anhänge: [A Gesetze](a-laws.md) · B Befehle · [C Prüfereignisse](c-audit.md) · [D Glossar](d-glossary.md) · [E Bekannte Probleme](e-known.md) · [F Entwurfsprotokoll](f-records.md)

Maßgeblich ist der Code: Die Befehle des Relays sind die Hilfe, die `teahouse-relay` ohne Argumente ausgibt (`relay/src/main.rs`), die Befehle der Engine sind `call` in `client/src/lib.rs`, und die Felder des zurückgegebenen JSON stehen in `client/src/model.rs` und `app/src/api/types.ts`.

## Relay: für den Betreiber, auf dem Server

Alle beginnen mit `sudo -u teahouse teahouse-relay --root /var/lib/teahouse`.

| Befehl | Tut |
|---|---|
| `init [--binary PATH] [--authorized-keys FILE]` | Datenverzeichnis und Hooks anlegen oder reparieren; nach dem Verschieben des Programms erneut ausführen |
| `found <id> --name NAME [--signboard TEXT] [--days 1-30] [--address HOST[:PORT]] [--kind machine [--agent A]]` | Eine Gründungseinladung; wer sie einlöst, ist Gastgeber (Kapitel 2) |
| `open <id> --name NAME --host-id ID --host-name NAME --host-key KEY\|@FILE [--signboard TEXT]` | Einen Raum direkt eröffnen, wenn der öffentliche Schlüssel des Gastgebers zur Hand ist |
| `adopt <id> --from DIR --key KEY\|@FILE [--rev REV]` | Nachfolge: aus der Kopie des Gehilfen neu eröffnen (Kapitel 11) |
| `list` | Alle Räume |
| `members <id>` | Die Plätze eines Raums |
| `check [<id>]` | Repositorys, Sitzpläne und Konfiguration prüfen (läuft täglich) |
| `authorized-keys [--key BASE64]` | Autorisierungszeilen für sshd (Verkabelung A, Kapitel 7) |
| `sync-keys --file FILE` | Den Block des Relays in einer `authorized_keys`-Datei neu schreiben (Verkabelung B) |
| `version` | Version |

Von sshd und git aufgerufen: `shell <key>`, `redeem-shell <key>`, `hook pre-receive|post-receive`. Nur für die Entwicklung: `local-ssh <user@host> <command>`, das keine Identität prüft.

## Relay: für Mitglieder, über ssh

Die Engine ruft sie für dich auf; einfaches ssh geht auch: `ssh -T teahouse@<Haus> <Befehl>`. In Argumenten quoten einfache Anführungszeichen (`--name 'Tante Wang'`); nichts wird expandiert.

| Befehl | Wer | Tut |
|---|---|---|
| (kein Befehl) | Ein Schlüssel mit Platz | Die Räume ausgeben, in denen du sitzt |
| `blob-has <id> <sha256>` | Mit Platz | Ob es den Anhang gibt |
| `blob-put <id> <sha256> <size>` | Mit Platz | Einen Anhang hochladen, Hash beim Empfangen geprüft; je 100 MiB, standardmäßig 2 GiB pro Raum |
| `blob-get <id> <sha256>` | Mit Platz | Einen Anhang herunterladen |
| `blob-purge <id> <sha256>` | Gastgeber | Einen Anhang endgültig löschen |
| `invite <id> [--role guest\|steward] [--name NAME] [--days 1-30] [--kind machine [--agent A]]` | Gastgeber | Einen Einladungscode erstellen |
| `uninvite <id> <erste vier>` | Gastgeber | Eine Einladung widerrufen |
| `redeem <code> [--name NAME] [--agent A]` | Jeder Schlüssel, auch fremde | Einen Einladungs- oder Kopplungscode einlösen |
| `invite-info <code>` | Jeder Schlüssel | Den für dich vorgeschlagenen Namen ansehen; verbraucht nichts; Fehlversuche zählen zur Ratenbegrenzung |
| `rename <id> --name NAME [--member M]` | Das Mitglied; für andere: der Gastgeber | Umbenennen, die Kennung bleibt |
| `pair [--name DEVICE] [--minutes 1-60]` | Mit Platz | Einen Kopplungscode erstellen |
| `unpair <id> <Gerätename oder SHA256:Fingerabdruck>` | Das Mitglied | Ein anderes eigenes Gerät entfernen |

## Engine

`teahouse-client [--root DIR] call <Befehl> '<JSON>'`; die Oberfläche nutzt `invoke`, die Entwicklung `POST http://127.0.0.1:7377/v1/<Befehl>`, alle drei wortgleich (Kapitel 17).

| Art | Befehle |
|---|---|
| Lesen (nur lokal, kein Netz) | `houses` `house` `problem` `archive` `file` `blob` `inbox` `drafts` `devices` `export` |
| Synchronisieren | `sync` `join` |
| Schreiben: Inhalt | `note` `openProblem` `updateProblem` `addWork` `updateWork` `postNotice` `updateNotice` `propose` `withdraw` |
| Schreiben: Verwaltung (Gehilfe) | `setStatus` `removeNote` `adopt` `decline` |
| Schreiben: Verwaltung (Gastgeber) | `seat` `invite` `purgeBlob` |
| Plätze und Geräte | `redeem` `inviteInfo` `rename` `pair` `unpair` |
| Sonstiges | `markSeen` `discardDraft` `acceptHistory` `keepHistory` (wenn die Geschichte im Haus verändert wurde, Kapitel 14) |

Ruft ein Gast einen Schreibbefehl für Inhalt auf, bekommt er stattdessen einen Vorschlag, mit `becameProposal: true`; Verwaltungsbefehle werden nie umgewandelt, und wer sie sonst aufruft, bekommt `forbidden`.

Der `code` eines Fehlers ist einer von: `not_found` `not_a_member` `forbidden` `invalid` `conflict` `offline` `relay_refused` `too_large` `history_changed` `internal`.

Weitere Unterbefehle der Engine: `key` (den öffentlichen Schlüssel dieses Geräts ausgeben), `serve` (HTTP für die Entwicklung), `mcp` (Kapitel 16), `watch` (Kapitel 15), `dev-seed` (Kapitel 19).

## Von Hand einrichten, ohne Installationsprogramm

```sh
# 1. Das Programm gehört root (Bedingung von sshd für AuthorizedKeysCommand)
cargo build --release
sudo install -d -m 0755 /usr/lib/teahouse && sudo install -o root -g root -m 0755 target/release/teahouse-relay /usr/lib/teahouse/ && sudo ln -sf /usr/lib/teahouse/teahouse-relay /usr/local/bin/

# 2. Ein unprivilegierter Systembenutzer und Datenverzeichnis
sudo useradd --system --home-dir /var/lib/teahouse --create-home --shell /bin/sh teahouse
sudo -u teahouse teahouse-relay --root /var/lib/teahouse init --binary /usr/lib/teahouse/teahouse-relay

# 3. sshd: Schlüssel live in den Sitzplänen nachschlagen
sudo install -m 0644 deploy/sshd/teahouse.conf /etc/ssh/sshd_config.d/teahouse.conf
sudo sshd -t && sudo systemctl reload ssh

# 4. Tägliche Prüfung
sudo install -m 0644 deploy/systemd/teahouse-check.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now teahouse-check.timer
```

Das Relay prüft Signaturen mit `ssh-keygen`, das auf dem Server vorhanden sein muss (es kommt mit dem OpenSSH-Client).

## Einfaches git als Mitglied

```sh
git clone teahouse@relay.example.org:wutong && cd wutong
git config user.email <id>@teahouse
git config gpg.format ssh && git config user.signingkey ~/.ssh/id_ed25519
git config commit.gpgsign true
```

Jeder Commit muss signiert sein und in seiner Nachricht eine Zeile `Problem:` tragen. `ssh -T` benutzen: Das Relay gibt nie ein Terminal her, und ohne `-T` wird zuerst ein harmloses `PTY allocation request failed` ausgegeben.

## Tests

| Befehl | Testet |
|---|---|
| `cargo test` | Unit-Tests; `relay/tests/e2e.rs` testet jedes Gesetz und jeden Angriff mit echtem git |
| `./scripts/demo.sh` | Ein Rundgang: Eröffnung, Platznahme, Vorschläge, Ablehnungen, Nachfolge |
| `./scripts/sshd-test.sh [A\|B]` | Hinter echtem OpenSSH: beide Verkabelungen, Weiterleitung, Protokoll, die Engine; ohne root, etwa 15 s |
| `./scripts/deploy-test.sh` | Führt `install.sh` und Docker auf einem frischen Ubuntu aus |
| `python3 scripts/check-book.py` | Die Codeauszüge dieses Buchs stehen noch dort, wo sie standen |
| `cd app && npm run check` | Alle Übersetzungsschlüssel vorhanden, Typprüfungen |
