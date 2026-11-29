# Kapitel 15　Eingang und alles mitnehmen

Zurück: [Synchronisieren](14-sync.md) · Weiter: [Maschinen-Mitglieder](16-machines.md)

Teehaus hat keinen Push-Server: Keine Maschine beobachtet den Raum für dich und schickt eine Benachrichtigung aufs Telefon, wenn etwas passiert. Wenn Zhou Xiaoman also in einen Beitrag schreibt „@王阿姨 wie ist Ihr Kennzeichen?“, wie erfährt Tante Wang davon?

## Benachrichtigungen werden berechnet

Tante Wangs Telefon synchronisiert und bekommt neue Commits. Die Engine schaut sich jeden neuen Schritt an und fragt: Betrifft mich das? Wenn ja, ist es eine Benachrichtigung.

| Ein Schritt, der mich betrifft | Beispiel |
|---|---|
| Jemand erwähnt mich in einem Beitrag | `@王阿姨`, `@wang` |
| Jemand entscheidet über einen meiner Vorschläge | Der Gastgeber übernimmt ihren Plan zur zeitversetzten Nutzung |
| Jemand handelt bei einem Problem, das ich eingebracht habe oder betreue | Zhou Xiaoman fügt unter 0001 ein Ergebnis hinzu |
| Ein neuer Aushang | Die Sitzung des Eigentümerbeirats |
| Gastgeber, Gehilfe: ein Vorschlag wartet | Ein neuer Vorschlag |
| Die Geschichte des Hauses wurde verändert | Kapitel 14 |

Was ich selbst getan habe, benachrichtigt mich nie. Ein Schritt ergibt eine Benachrichtigung, die genaueste Art.

Der Name einer Benachrichtigung ist der Hash ihres Commits. Wie oft ein Schritt auch berechnet wird, auf welchem Gerät auch immer, es ist dieselbe Benachrichtigung. Jedes Gerät hält in seiner Kopie eine kleine Datei `teahouse-inbox.json`: wo der Eingang beginnt (was vorher kam, ist nicht neu) und was gesehen wurde.

Der Eingang stammt also ganz aus der eigenen Geschichte des Raums. Kein Dritter weiß, wer wem was geschickt hat, und offline ist er noch da, er wartet nur auf die nächste Synchronisierung, um zu wachsen.

## Nicht jedes @ ist eine Erwähnung

`wang@example.com` enthält ein @, erwähnt aber nicht Tante Wang. Engine und Oberfläche teilen eine Regel:

<!-- aus client/src/inbox.rs -->
```rust
/// The members a text names, by the interface's rule (app/src/lib/mentions.ts,
/// `splitMentions`), so that mail addresses and domains are not mentions:
/// no letter, digit or `._%+-` right before the `@`; and a name ending in a
/// letter or digit must not run on into a letter, digit, `_` or `.x` (a
/// Chinese name may: `@陈立辛苦了`).
```

**Was sie tut**: Ein @ direkt nach einem Buchstaben, einer Ziffer oder `._%+-` gehört zu einer E-Mail-Adresse und zählt nicht. Ein lateinischer Name, auf den direkt ein Buchstabe, eine Ziffer, `_` oder `.x` folgt, ist Teil eines längeren Wortes oder einer Domain und zählt nicht. Ein chinesischer Name darf direkt weiterlaufen: `@陈立辛苦了` („@Chen Li, danke für die Mühe“) erwähnt Chen Li.

**Warum so**: Die Oberfläche hebt Erwähnungen in einem Beitrag hervor, die Engine entscheidet, wer benachrichtigt wird. Mit verschiedenen Regeln gäbe es „hervorgehoben, aber niemand benachrichtigt“ oder umgekehrt. Deshalb nennt der Kommentar Datei und Funktion auf der Seite der Oberfläche, und beide werden wortgleich gehalten. Die Regel wurde in der jüngsten Änderung (#125) festgelegt.

## Den ganzen Raum mitnehmen

Unter „Archiv“ lässt „Den ganzen Raum mitnehmen“ die Engine einen Ordner exportieren:

<!-- aus client/src/export.rs -->
```rust
//! <to>/<house>-<YYYYMMDD>/
//!   <house>.bundle    every commit of main and of open proposals (git bundle v2)
//!   blobs/<sha256>    every attachment this device has
//!   files/…           main as plain files, attachments next to their references
//!   README.txt        what all this is
```

**Was sie tut**: `.bundle` ist das eigene Packformat von git, die ganze Geschichte in einer Datei; `blobs/` sind alle Anhänge, die dieses Gerät hat; `files/` ist der aktuelle Stand als gewöhnliche Dateien, die jeder Rechner öffnen kann; `README.txt` erklärt, was das alles ist.

**Warum so**: `files/` ist für Leute, die kein git nutzen: entpacken und lesen. `.bundle` ist für alle, die weitermachen wollen: `git clone wutong.bundle` ergibt die volle Geschichte mit den ursprünglichen Hashes, bereit für eine Nachfolge (Kapitel 11). Exportieren braucht weder das Haus noch ein Netz; die Daten waren immer in deinen Händen.

## Noch nicht

Benachrichtigungen erscheinen nur im Eingang der App. Der Benachrichtigungsbereich von Telefon und Rechner meldet sich noch nicht: Die App ist nicht an die Systembenachrichtigungen angebunden.

## Übung

In einem echten Raum:

1. Einen Beitrag mit `@` und dem Namen eines anderen Mitglieds in den Raum schreiben.
2. Auf dem Gerät dieser Person synchronisieren und den Eingang öffnen.
3. Unter „Archiv“ „Den ganzen Raum mitnehmen“ wählen, dann den exportierten Ordner öffnen.

**Ergebnis**: Schritt 2 zeigt eine Benachrichtigung über die Erwähnung, das eigene Gerät nicht. Der Ordner aus Schritt 3 enthält `.bundle`, `blobs/`, `files/` und `README.txt`; auf einem Rechner mit git gibt `git clone <id>.bundle x && git -C x log --oneline | wc -l` so viele Commits aus, wie das Archiv zeigt.

Maschinen (Kapitel 16) bekommen Benachrichtigungen ohne Oberfläche: `teahouse-client watch --once` synchronisiert einmal und gibt jede noch nicht ausgegebene Benachrichtigung aus, je eine JSON-Zeile.

## Zusammenfassung

**In einem Wort**: berechnet.

**In einem Satz**: Benachrichtigungen werden aus der eigenen Geschichte des Raums berechnet; die Daten lassen sich jederzeit ganz mitnehmen.

**In einem Absatz**: Ein Push-Dienst heißt, dass eine dritte Maschine weiß, wer mit wem wann spricht, und immer online sein muss (Voraussetzung). Deshalb berechnet jedes Gerät nach dem Synchronisieren aus den neuen Commits, was sein eigenes Mitglied betrifft, und benennt jede Benachrichtigung nach ihrem Commit-Hash; die Regel für Erwähnungen ist in Oberfläche und Engine wortgleich; der Export legt die ganze Geschichte, die Anhänge und einfache Dateien in einen Ordner (Entwurf). So beobachtet niemand den Raum für dich, und niemand weiß, was du bekommen hast; der Preis: Benachrichtigungen kommen erst mit der nächsten Synchronisierung (Folge).

**Neue Begriffe**: Eingang · Benachrichtigung · Erwähnung · `teahouse-inbox.json` · Export · git-Bundle · `watch`
