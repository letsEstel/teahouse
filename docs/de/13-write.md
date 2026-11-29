# Kapitel 13　Zuerst lokal

Zurück: [Die lokale Kopie](12-copy.md) · Weiter: [Synchronisieren](14-sync.md)

In der U-Bahn schreibt Tante Wang einen Beitrag und tippt „In den Raum schreiben“. Kein Empfang. Wo ist der Beitrag jetzt? Und wenn das Haus ihn später ablehnt, sind ihre Worte verloren?

## Vier Ausgänge eines Schreibvorgangs

Jeder „Schreib“-Befehl der Engine (Beitrag, Problem einbringen, Ergebnis hinzufügen, vorschlagen…) folgt derselben Reihenfolge:

1. **Vorprüfung**: zuerst mit den Regeln von `core/` prüfen (Kapitel 4 und 6). Platz zu niedrig, Text zu lang, falsches Format: sofort abgelehnt, nichts geschrieben.
2. **Lokal schreiben**: in der lokalen Kopie einen Commit machen und signieren.
3. **Senden versuchen**: einmal synchronisieren (Kapitel 14).
4. **Sehen, was geschah**:

| Ausgang | Auf dem Bildschirm | Lokale Kopie | Ihre Worte |
|---|---|---|---|
| Gesendet | Eingetragen ✓ | Commit bleibt | Im Raum |
| Kein Netz | Hier gespeichert; wird gesendet, sobald online | Commit bleibt, bei der nächsten Synchronisierung gesendet | Auf dem Gerät |
| Vom Haus abgelehnt | Das Haus hat diese Änderung nicht angenommen., mit Gründen | Commit **zurückgenommen** | Als Entwurf gespeichert: nichts Geschriebenes geht verloren |
| Vorprüfung nicht bestanden | Sofort erklärt | Unberührt | Noch im Eingabefeld |

Der Beitrag aus der U-Bahn ist also gerade ein signierter Commit in der Kopie auf ihrem Telefon. Über der Erde geht er bei der nächsten Synchronisierung hinaus.

Noch ein Fall: Ein Gast schreibt keinen Beitrag, sondern ein Ergebnis, ein Problem oder einen Aushang. Die Engine lehnt nicht ab; sie macht einen Vorschlag daraus, gibt `becameProposal: true` zurück, und die Oberfläche sagt „An Chen Li, den Gastgeber, geschickt“. Ein Gast muss nie erst herausfinden, was er direkt schreiben darf.

## Warum die Vorprüfung das Haus nicht ersetzen kann

Vorprüfung und Haus nutzen dasselbe `core/`, und die meisten Ablehnungen geschehen in der Vorprüfung, ohne Umweg. Aber die Vorprüfung zu bestehen heißt nicht, dass das Haus annimmt:

- Ihr Platz könnte inzwischen vom Gastgeber entfernt worden sein;
- jemand könnte dieselbe Problemnummer zuerst belegt haben;
- jemand könnte ihre Engine so geändert haben, dass die Vorprüfung übersprungen wird.

Der letzte Punkt ist der entscheidende. Gesetze lassen sich nur dort durchsetzen, wo niemand sie umgehen kann, und das ist das Haus. Die Vorprüfung lässt die Leute es früher wissen; das Haus macht die Regeln wahr.

## Genau gelesen

<!-- aus client/src/write.rs -->
```rust
        let pushed = match link.sync() {
            Ok(sync::Outcome::Synced) => true,
            Ok(sync::Outcome::NoRemote) => false,
            Err(e) if matches!(e.code, Code::Offline) => false,
            Err(mut e) => {
                self.undo(&undo)?;
                let draft = self.client.save_draft(&self.house, command, args, &e)?;
                e.params.insert("draft".into(), draft);
                return Err(e);
            }
        };
```

**Was sie tut**: Nach dem lokalen Schreiben einmal synchronisieren. Eine erfolgreiche Synchronisierung heißt „gesendet“; kein Netz (`Offline`) zählt auch als Erfolg, der Commit bleibt einfach lokal; jeder andere Fehler nimmt zuerst den eben geschriebenen Commit zurück, speichert Befehl und Argumente, wie sie waren, in `<App-Daten>/drafts/` und übergibt erst dann den Fehler an die Oberfläche.

**Warum so**: Ein abgelehnter Commit kann nicht lokal bleiben: Er würde bei der nächsten Synchronisierung wieder gepusht, wieder abgelehnt, für immer hängend. Aber was ein Mensch geschrieben hat, darf nicht verloren gehen. Also werden „der Commit“ und „das Geschriebene“ getrennt: Der Commit geht, der Inhalt kommt in einen Entwurf, um korrigiert und erneut eingereicht zu werden.

Wie ein Commit entsteht:

<!-- aus client/src/commit.rs -->
```rust
//! Making commits the way every client must: on top of a known tree, with
//! the `Problem:` and `Act:` trailers of docs/zh/13-write.md, signed with the
//! device key in git's ssh signature format.
```

**Was sie tut**: Jeder Commit wird auf einem bekannten Baum gebaut, seine Nachricht endet mit zwei Zeilen `Problem:` und `Act:` (`Act:` hält die Art der Handlung fest, etwa `note`, `propose`, `seat`), und er wird mit dem Geräteschlüssel im ssh-Signaturformat von git signiert.

**Warum so**: Die Engine nutzt nicht `git commit`, denn auf einem Telefon gibt es kein git-Programm (Kapitel 12); sie setzt Commits mit libgit2 zusammen und signiert sie mit dem Schlüssel aus Kapitel 5. Das Signaturformat ist genau das eigene `gpg.format=ssh` von git, das Relay kann es also mit `ssh-keygen` prüfen, und Commits, die Mitglieder mit einfachem git signieren, werden ebenso angenommen. „Auf einem bekannten Baum“ heißt: Die Engine ändert die Objekte von git direkt, nicht über das Arbeitsverzeichnis; was ein anderes Programm im Arbeitsverzeichnis getan hat, kann also nicht versehentlich in einen Commit geraten.

## Übung

In einem echten Raum:

1. Das Netz ausschalten, einen Beitrag schreiben. „Hier gespeichert; wird gesendet, sobald online“.
2. Einschalten; es wird zu „Eingetragen ✓“.
3. Als Gast ein Ergebnis ändern. Es wird ein Vorschlag.

**Ergebnis**: Die drei Schritte passen zur Tabelle oben. Die Zeile „vom Haus abgelehnt“ sieht man am leichtesten auf dem Test-Relay aus Kapitel 3, indem man von der Kommandozeile einen Beitrag pusht, der eine Stunde in der Zukunft gestempelt ist.

## Zusammenfassung

**In einem Wort**: zuerst lokal.

**In einem Satz**: Erst in die eigene Kopie schreiben, dann senden; bei Ablehnung geht der Commit zurück, die Worte bleiben.

**In einem Absatz**: Telefone verlieren den Empfang, Häuser lehnen ab, und was Menschen schreiben, darf an keinem von beiden verloren gehen (Voraussetzung). Deshalb wird jeder Schreibvorgang mit demselben `core/` vorgeprüft, lokal committet und signiert, dann synchronisiert; ohne Netz wartet er auf die nächste Synchronisierung, bei Ablehnung wird der Commit zurückgenommen und der Inhalt als Entwurf gespeichert; was ein Gast über seinen Platz hinaus schreibt, wird automatisch ein Vorschlag (Entwurf). So ist ein Schreibvorgang immer sofort erledigt, auch offline; durchgesetzt werden die Regeln dennoch nur im Haus, die Vorprüfung sagt es den Leuten nur früher (Folge).

**Neue Begriffe**: Vorprüfung · Entwurf · `becameProposal` · `Act:`-Trailer · `Offline` · `relay_refused`
