# Kapitel 10　Kassenbuch und Lager

Zurück: [Einladungen und Kopplung](09-invite.md) · Weiter: [Nachfolge](11-succession.md)

Zhou Xiaoman hat unter Problem 0001 einen Parkplan hochgeladen. Auf dem Foto ist versehentlich ein Nummernschild zu sehen, und sie will es weghaben. Läge das Foto in git, ließe es sich löschen?

## Eine gelöschte Datei ist noch da

Ein kleines Experiment: eine 5-MB-Datei in ein git-Repository committen, sie im nächsten Commit löschen, dann das Repository klonen.

Das geklonte Arbeitsverzeichnis enthält nur `a.md`; das Foto ist weg. Aber `.git` ist 5,0 MB groß. Das Foto ist noch in der Geschichte, und jeder, der klont, hat eine Kopie.

Die Geschichte eines Raums wächst nur (Kapitel 8), und jedes Gerät eines Mitglieds hält eine vollständige Kopie (Kapitel 12). Einmal in git, lässt sich ein Foto nie mehr entfernen.

Deshalb hält Teehaus Anhänge **außerhalb** von git:

| | Wo | Löschbar? |
|---|---|---|
| Der Anhang selbst | Im Anhangslager des Hauses `blobs/<Raum>/<SHA-256>`, benannt nach dem Hash seines Inhalts | Der Gastgeber kann ihn endgültig löschen |
| Ein Verweis darauf | Eine kleine Textdatei in git, `*.ref.md`: Hash, Größe, Typ | Bleibt in der Geschichte; nach dem Löschen als `purged` markiert |

Löscht der Gastgeber das Foto in der Oberfläche, ist die Datei im Anhangslager weg. Nur der Gastgeber kann das, also bittet Zhou Xiaoman Chen Li darum. In der Geschichte bleibt „hier war ein Anhang; gelöscht“.

Ein paar Zahlen: jeder Anhang höchstens 100 MiB; die Anhänge eines Raums zusammen standardmäßig höchstens 2 GiB; Binärdateien über 1 MiB werden in git abgelehnt, damit niemand das Lager umgeht.

## Was auf der Festplatte des Hauses liegt

```text
/var/lib/teahouse/
  relay.conf            wo das Programm liegt; ob eine authorized_keys-Datei benutzt wird
  houses/<id>.git       ein Bare-Repository pro Raum
  hooks/                pre-receive, post-receive, von allen Räumen geteilt
  log/audit.log         das Prüfprotokoll, nur anhängend, ein JSON-Objekt pro Zeile
  blobs/<id>/<hash>     die Anhänge jedes Raums
  invites/<id>/         unbenutzte Einladungen, nur Hashes
  relay_signing_key     der eigene ed25519-Schlüssel des Relays, um die Commits zu signieren, die es schreibt
  tmp/                  Zwischenablage
```

Ein neuer Raum wird unter `tmp/` vorbereitet und mit einem einzigen `rename` nach `houses/` verschoben. Unter Linux geschieht ein `rename` auf derselben Festplatte ganz oder gar nicht; ein Raum existiert also entweder nicht oder vollständig, einen halb eröffneten Zustand gibt es nicht.

## Genau gelesen

**Ein Anhang wird nach seinem Inhalt angenommen:**

<!-- aus relay/src/blobs.rs -->
```rust
        let got = h.finish_hex();
        if got != hash {
            bail!("the upload hashes to {got}, not {hash} / 附件内容和哈希不符");
        }
        if let Some(f) = out {
            f.sync_all()?;
            fs::rename(&tmp, &dest)?;
        }
```

**Was sie tut**: Wer hochlädt, sagt zuerst: „Ich schicke eine Datei mit Hash X und Größe N.“ Das Relay hasht beim Empfangen und vergleicht dann: nicht X, abgelehnt. Passt es, wird die Datei zuerst auf die Festplatte geschrieben (`sync_all`) und dann vom vorläufigen auf ihren echten Namen umbenannt.

**Warum so**: Der Dateiname ist der Hash des Inhalts, Name und Inhalt können also nicht auseinanderfallen: Das Lager muss dem Hochladenden nicht vertrauen. Dasselbe Bild zweimal hochgeladen hat denselben Namen und wird einmal gespeichert. Erst eine vorläufige Datei, danach `rename`: Nach einem Stromausfall enthält das Lager nur vollständige Dateien oder nichts.

**Das Prüfprotokoll, ein Schreibvorgang pro Zeile:**

<!-- aus relay/src/audit.rs -->
```rust
//! Append-only audit log: one JSON object per line.
//!
//! Each line is written with a single `write` on an `O_APPEND` descriptor, so
//! concurrent pushes cannot interleave inside a line. Failing to log never
//! blocks a decision that was already made, but it is reported on stderr.
```

**Was sie tut**: eine JSON-Zeile pro Ereignis, im Anhängemodus geöffnet, jede Zeile mit einem einzigen `write` geschrieben.

**Warum so**: Zwei Leute pushen zugleich, also schreiben zwei Prozesse des Relays zugleich ins Protokoll. Im Anhängemodus setzt der Kernel jedes `write` an das Ende der Datei, keine Zeile wird von einer anderen halbiert. Auch der letzte Satz zählt: Scheitert das Protokollieren, ändert das nie eine schon getroffene Entscheidung. Das Protokoll ist ein Kassenbuch, keine Tür.

**Das Relay deutet git nicht selbst:**

<!-- aus relay/src/git.rs -->
```rust
//! The relay never re-implements git. Every question about objects, history
//! or trailers is answered by git itself, so the relay agrees with git about
//! what a commit *is*. Output is parsed in `-z` (NUL-separated) form wherever
//! git offers it, so unusual file names cannot confuse the parser.
```

**Was sie tut**: Fragen wie „welche Dateien ändert dieser Commit?“ oder „hat sein Trailer ein `Problem:`?“ gehen an das Programm git; das Relay liest das Objektformat von git nicht selbst.

**Warum so**: Derselbe Grund wie in Kapitel 4. Läse das Relay Commits selbst, könnte es einen Commit anders verstehen als git; fragt es git, kann es das nicht. `-z` lässt git seine Ausgabe mit NUL-Bytes trennen: Ein Dateiname darf Zeilenumbrüche, Leerzeichen und Anführungszeichen enthalten, aber nie ein NUL.

## Was im Prüfprotokoll steht

| Ereignis | Wann |
|---|---|
| `shell.info` | Jemand führt `ssh -T` aus, um zu sehen, wo er sitzt |
| `shell.read` / `shell.write` | Der Platzanweiser lässt jemanden zum Lesen / Schreiben ein |
| `shell.denied` | Ein Raum, den es nicht gibt, oder kein Platz |
| `shell.refused` | Keine git-Anfrage, etwa `bash`. **Darauf achten** |
| `push.allowed` / `push.denied` | Prüfung bestanden / abgelehnt, mit Gründen |
| `push.applied` | `main` hat sich wirklich bewegt |
| `seats.changed` | Der Sitzplan hat sich geändert |
| `invite.*`, `pair.*`, `device.removed` | Einladungen und Geräte |
| `blob.put`, `blob.purged` | Anhänge hochgeladen, gelöscht |

Manches sieht das Relay nie; es steht nur im eigenen Protokoll von sshd (`journalctl -u ssh`): Versuche der Portweiterleitung und, bei der Verkabelung mit `authorized_keys`, fehlgeschlagene Anmeldungen fremder Schlüssel. Anhang C führt jedes Ereignis auf.

## Übung

Auf einem Rechner mit git das Experiment vom Anfang des Kapitels wiederholen:

```sh
git init -q t && cd t && git config user.email a@b && git config user.name a
echo hi > a.md && git add . && git commit -qm a
head -c 5000000 /dev/urandom > photo.jpg && git add . && git commit -qm photo
git rm -q photo.jpg && git commit -qm "delete photo"
cd .. && git clone -q --no-local t t2 && du -sh t2/.git
```

**Ergebnis**: `du` gibt etwa 5.0M aus, während `t2` nur `a.md` enthält. Ein „Löschen“ in git ist ein weiterer Eintrag am Ende der Geschichte; jeder frühere Eintrag ist noch da.

## Zusammenfassung

**In einem Wort**: zwei Bücher.

**In einem Satz**: Text kommt in git und bleibt für immer; Anhänge kommen ins Lager und lassen sich löschen.

**In einem Absatz**: Die Geschichte von git wächst nur, und jedes Mitglied hält sie ganz (Voraussetzung). Deshalb liegen Anhänge außerhalb von git, benannt nach dem Hash ihres Inhalts, mit einer Zeile Verweis in git; das Prüfprotokoll wird nur angehängt, ein Schreibvorgang pro Zeile; ein neuer Raum wird in einem vorläufigen Verzeichnis gebaut und auf einmal an seinen Platz verschoben; jede Frage zu git wird git gestellt (Entwurf). So lässt sich ein versehentliches Foto löschen, und das Löschen ist festgehalten; ein Stromausfall hinterlässt nie einen halben Raum oder einen halben Anhang; Relay und git verstehen einen Commit immer gleich (Folge).

**Neue Begriffe**: Anhangslager · `*.ref.md` · `purged` · Kontingent · Bare-Repository · atomares `rename` · `O_APPEND` · `-z`
