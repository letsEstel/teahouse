# Kapitel 14　Synchronisieren

Zurück: [Zuerst lokal](13-write.md) · Weiter: [Eingang und alles mitnehmen](15-inbox.md)

Im Oktober 2026 konnte sich die Maschine, die die Apps baut, nicht mehr mit dem Haus der Entwicklergruppe verbinden; sie meldete „Relay 的主机钥匙变了“ – der Hostschlüssel des Relays habe sich geändert. Das Haus war dasselbe Haus, kein Byte anders. Warum wurde es von einem anderen Rechner aus für einen Betrüger gehalten?

Zuerst das Synchronisieren selbst, dann zurück zu dieser Geschichte.

## Beide Seiten haben sich bewegt

Tante Wang hat in der U-Bahn einen Beitrag geschrieben (Kapitel 13); zur selben Zeit hat Zhou Xiaoman zu Hause ein Ergebnis hinzugefügt. Über der Erde haben sich Tante Wangs Kopie und das `main` des Hauses je einen Schritt bewegt, und keine ist Vorfahre der anderen.

Eine Synchronisierung hat vier Schritte:

1. **Holen**: das `main` des Hauses und alle Vorschlagszweige.
2. **Vorschlagszweige**: für jeden ein Dreiwegevergleich: was das Haus bei der letzten Synchronisierung hatte, was es jetzt hat, was lokal ist. Lokal unverändert: das des Hauses nehmen; lokal geändert: unseres pushen.
3. **`main`**: zurück, vorspulen; voraus, pushen; beide bewegt, unsere Commits auf dem `main` des Hauses **neu abspielen** und dabei neu signieren. Hat inzwischen jemand anderes eine Problemnummer belegt, die wir eröffnet haben, neu nummerieren.
4. **Pushen**: alle Zweige auf einmal, damit das Haus sie zusammen beurteilt (Kapitel 8). Hat zwischen Schritt 1 und 4 jemand gepusht, lehnt das Haus unseren als „kein Vorspulen“ ab, und die Engine beginnt wieder bei Schritt 1, höchstens ein paarmal. Nur eine Ablehnung nach den eigenen Bedingungen des Hauses zählt als `relay_refused`.

Tante Wangs Beitrag landet also nach Zhou Xiaomans Ergebnis. Beiträge werden in der Reihenfolge gezeigt, in der sie in den Raum kamen (Kapitel 3), ihrer erscheint also danach.

## Die Geschichte im Haus verändert

Das Neuabspielen löst „beide sind vorangegangen“. Es gibt einen anderen Fall: Commits, die dieses Gerät gesehen hat, sind im Haus **verschwunden**.

`main` geht nur vorwärts (Kapitel 8), normalerweise kann das also nicht passieren. Passiert es doch, wurde das Repository im Haus ersetzt: Der Gastgeber hat etwas entfernt, das nicht bleiben durfte, und den Raum neu eröffnet, oder der Raum wurde aus einer Sicherung wiederhergestellt, oder jemand hat am Haus manipuliert. Die Engine entscheidet für niemanden. Der Bildschirm sagt:

> **Die Geschichte dieses Raums wurde im Haus verändert**
> Der Fassung im Haus fehlen N Schritte, die du schon gesehen hast, und sie hat M neue; K Dateien unterscheiden sich.

Zwei Knöpfe: „Neue Fassung übernehmen“ oder „Vorerst bei der alten bleiben“. Wer bleibt, kann auf dem Gerät nur lesen, nicht schreiben, und kann es sich jederzeit anders überlegen.

Das ist die andere Seite von „jeder hält eine vollständige Kopie“: Schreibt ein Server heimlich die Geschichte um, bemerkt es jedes einzelne Gerät.

## Das Türschild: Hostschlüssel

Zurück zur Geschichte vom Anfang. Kapitel 3 erzählte, wie das Haus dich erkennt. Umgekehrt muss dein Gerät das Haus erkennen: Ist das wirklich unser Haus, kein Betrüger im Netz?

Das Mittel ist der **Hostschlüssel**. Jeder ssh-Server hat seinen eigenen Schlüssel, wie ein Türschild. Verbindet sich ein Gerät zum ersten Mal mit einem Haus (Einladung einlösen, koppeln), hält es den Fingerabdruck des Schilds in `known_hosts` im Ordner der Engine fest; danach vergleicht es jedes Mal und hält mit „Hostschlüssel geändert“ an, wenn sie sich unterscheiden.

Das Problem: **Ein Server hat drei Türschilder.** Die Installation des Systems erzeugt drei Hostschlüssel – Ed25519, ECDSA, RSA –, alle echt, mit verschiedenen Fingerabdrücken. Beim Verbinden sagt der Client zuerst, „welches Schild ich sehen möchte“, und der Server zeigt dieses.

Die Engine hielt damals nur den Fingerabdruck fest, nicht welches Schild. Welches sie beim nächsten Mal verlangte, hing von den Gewohnheiten der ssh-Geschichte des jeweiligen Rechners ab:

1. Die Baumaschine nahm auf dem Rechner eines Entwicklers Platz. Dieser Rechner verwaltete den Server normalerweise per ssh und war gewohnt, Ed25519 zu verlangen. Der festgehaltene Fingerabdruck war also der von Ed25519.
2. Schlüssel und Eintrag wurden bei GitHub gespeichert; die Baumaschine lief danach auf den Maschinen von GitHub.
3. Die Maschine von GitHub war brandneu, ohne Gewohnheiten, und verlangte in der Standardreihenfolge ECDSA.
4. Die Fingerabdrücke passten nicht: Halt.

Die Behebung (PR #66): mit dem Fingerabdruck auch festhalten, welches Schild; danach nur dieses Schild verlangen; bei der ersten Verbindung immer zuerst Ed25519 verlangen, gleich welche Gewohnheiten der Rechner hat; bei alten Einträgen ohne Art der Reihe nach probieren und sie ergänzen.

<!-- aus client/src/remote.rs -->
```rust
        Some(Pin {
            fp,
            kind: Some(kind),
        }) => match handshake(host, port, &kind)? {
            Ok((s, got)) if got == fp => s,
            // A different key, or none of that type any more.
            _ => return Err(host_key_changed(host)),
        },
```

**Was sie tut**: Diese Zeile von `known_hosts` hält den Fingerabdruck `fp` und die Art des Schilds `kind`. Der Handshake bittet das Haus, nur diese Art zu zeigen, berechnet den Fingerabdruck und macht nur weiter, wenn er dem festgehaltenen gleicht.

**Warum so**: Wer nur eine Art verlangt, bekommt ein Ergebnis, das nur vom Haus abhängt, nicht von den Gewohnheiten des Rechners. Dasselbe Haus zeigt auf jedem Gerät dasselbe Schild.

Die vier Schritte einer Synchronisierung, am Anfang von `sync.rs`:

<!-- aus client/src/sync.rs -->
```rust
//! 3. for `main`: fast-forward when behind, push when ahead, and when both
//!    moved, replays our commits on top of the relay's `main` (re-signed),
//!    renumbering a new problem whose number someone else took meanwhile;
//! 4. pushes everything in one push, so the relay judges it as a whole.
```

**Warum so**: Schritt 4 packt jeden Zweig in einen einzigen Push, damit das Haus „alles oder nichts“ urteilt. In mehreren Pushes könnte die Hälfte hineinkommen und die Hälfte abgelehnt werden, und Kopie und Haus wären nicht mehr einig.

## Noch nicht

1. **Das erste Mal ist blindes Vertrauen.** Was bei der ersten Verbindung festgehalten wird, ist „das in diesem Moment gesehene Schild“. Gäbe sich gerade dann jemand als das Haus aus, merkte sich das Gerät das falsche Schild. Einladungen tragen derzeit nur eine Adresse, nicht den Fingerabdruck des Schilds.
2. **Wechselt das Haus sein Schild, werden alle angehalten.** Neu installieren, auf einen neuen Server umziehen, einen geleakten Schlüssel ersetzen: Jedes Gerät meldet „Hostschlüssel geändert“, ohne sicheren Weg zu sagen, dass das normal ist. Die Nachfolge (Kapitel 11) läuft zwangsläufig darauf.
3. **Die Oberfläche erklärt „Schlüssel geändert“ noch nicht in einfachen Worten.**

Der Weg nach vorn, in dieser Reihenfolge:

1. **Den Fingerabdruck des Schilds in Einladungen packen.** Einladungen reisen über einen Kanal, dem der Gastgeber schon vertraut (ein Chat, persönlich); mit dem Fingerabdruck darin prüft sich die erste Verbindung selbst. Ein Gerät zu Tailscale hinzufügen oder ein Gerät in Signal per QR-Code verknüpfen beruht auf dieser Idee.
2. **Den `relay_signing_key` des Hauses für sein Schild bürgen lassen.** Geräte merken sich den Bürgen; wechselt das Haus sein Schild, lässt seine Signatur die Geräte automatisch durch. Bei einer Nachfolge könnten auch das alte Haus oder der Gastgeber bürgen.

Beides ändert das Einladungsformat und gehört zum Teehaus-Protokoll selbst.

## Übung

Auf einem Rechner, der schon einen Platz hat:

```sh
cat ~/.local/share/teahouse/known_hosts
```

Jede Zeile ist `<Adresse des Hauses> <Fingerabdruck hexadezimal> <Art des Schilds>`. Auf dem Haus:

```sh
ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub
```

**Ergebnis**: Wandelt man das Hexadezimal der lokalen Zeile in die Schreibweise von `ssh-keygen` um,

```sh
awk '{print $2}' ~/.local/share/teahouse/known_hosts | xxd -r -p | base64 | tr -d '='
```

ergibt sich dasselbe wie der Teil nach `SHA256:` auf dem Server. Das ist „der Kunde erkennt den Laden“.

## Zusammenfassung

**In einem Wort**: Türschild.

**In einem Satz**: Eine Synchronisierung fügt das Neue beider Seiten zusammen und pusht es auf einmal; ein Gerät merkt sich das Türschild des Hauses und hält an, wenn es nicht passt.

**In einem Absatz**: Jedes Gerät kann offline schreiben, und ein Haus kann vorgetäuscht oder manipuliert werden (Voraussetzung). Deshalb holt eine Synchronisierung, vergleicht, spielt neu ab und pusht auf einmal, und beginnt von vorn, wenn jemand zuvorkam; verschwindet Geschichte, die dieses Gerät gesehen hat, aus dem Haus, hält es an und lässt einen Menschen wählen; Geräte merken sich Fingerabdruck und Art des Hostschlüssels des Hauses und schauen nur auf dieses Schild (Entwurf). So finden offline geschriebene Einträge immer ihren Platz, und kein Server kann eine umgeschriebene Geschichte vor irgendeinem Gerät verbergen; aber die erste Verbindung ist noch blindes Vertrauen, und ein gewechseltes Schild muss noch von Hand behandelt werden (Folge).

**Neue Begriffe**: Synchronisierung · Vorspulen · Neuabspielen · Dreiwegevergleich · Hostschlüssel · `known_hosts` · Vertrauen beim ersten Kontakt (TOFU) · Geschichte verändert · libssh2
