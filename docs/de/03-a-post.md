# Kapitel 3　Das Leben eines Beitrags

Zurück: [Einen Raum eröffnen](02-open.md) · Weiter: [Der Sitzplan](04-chart.md)

Unter Problem 0001 schreibt Tante Wang: „Ab sieben Uhr abends belegen Fremdautos die Plätze 3 bis 8.“ Sie tippt „In den Raum schreiben“, und der Bildschirm zeigt „Eingetragen ✓“.

Auf einem Testrechner, ohne Netz, dauert das 64 Millisekunden (Median von zehn Pushes; schnellster 59, langsamster 81). Durch wessen Hände geht der Beitrag in diesen 64 Millisekunden?

## Ein Laden nur für Stammgäste

Das Haus ist wie ein Laden, der nur Stammgäste einlässt. Ein Beitrag geht durch fünf Hände:

| | Wer | Wie | Fragt |
|---|---|---|---|
| 1 | sshd | Pförtner | Gehört dir dieser Schlüssel wirklich? |
| 2 | Die Shell des Relays | Platzanweiser | Hat dieser Schlüssel einen Platz in diesem Raum? Zum Schauen oder zum Schreiben? |
| 3 | git | Warenannahme | Legt die Ware in Quarantäne; die Regale bleiben, wie sie sind |
| 4 | Der Hook des Relays | Prüfer | Hält jedes Stück die Gesetze ein? |
| 5 | git | Einräumen | Alles gut: ins Regal. Ein schlechtes Stück: die ganze Lieferung geht zurück |

Nach dem Einräumen führt jemand Buch: wer, wann, was. Die Geräte der anderen Mitglieder holen den Beitrag bei ihrer nächsten Synchronisierung.

Die Hände 1, 3 und 5 hat nicht Teehaus geschrieben: Der Pförtner ist OpenSSH, Annahme und Einräumen sind git. Teehaus hat nur den Platzanweiser und den Prüfer geschrieben.

## Zuerst der Pförtner: was sshd ist

**ssh** ist eine verschlüsselte Telefonleitung von deinem Gerät zu einem Server. Andere sehen, dass telefoniert wird, verstehen aber nichts.

Damit ein Anruf zustande kommt, muss am anderen Ende jemand abheben. **sshd** ist das Programm auf dem Server, das am Telefon wartet und abhebt. Das d am Ende steht für Daemon: immer im Hintergrund bereit. Fast jeder Linux-Server hat es; das Fernanmelden an Servern beruht weltweit darauf, seit mehr als zwanzig Jahren.

Wenn sshd abhebt, tut es zwei Dinge:

1. **Es prüft, wer anruft.** Es fragt nach einem Schlüssel, nicht nach einem Passwort. Dein Gerät hält die private Hälfte eines Schlüssels, der Server kennt die öffentliche. sshd stellt eine mathematische Aufgabe, die nur lösen kann, wer die private Hälfte hält. Die private Hälfte geht nie über das Netz.
2. **Es tut, was du verlangst.** Normalerweise gibt es dir eine Kommandozeile, und du kannst auf dem Server alles tun.

Das Zweite kann Teehaus nicht zulassen: Ein Gast könnte sich anmelden und Dateien direkt ändern. Deshalb ändert Teehaus zwei Einstellungen von sshd (die Datei aus Kapitel 2):

- **Wo Schlüssel nachgeschlagen werden**: nicht in einer Datei; jedes Mal das Relay fragen: „Steht dieser Schlüssel auf einem Sitzplan?“
- **Nach der Prüfung**: keine Kommandozeile. Was immer du willst, sshd übergibt dich nur an das Relay und sagt ihm: „Das ist der Schlüssel.“ Das ist ein **erzwungener Befehl**.

„Das Relay sitzt hinter OpenSSH“ heißt also: sshd steht an der Tür und prüft Schlüssel; das Relay steht drinnen und entscheidet, wohin du darfst.

## Neun Schritte

Tante Wangs Beitrag, von Anfang bis Ende:

1. Die **Oberfläche** gibt den Satz mit einem einzigen Befehl, `note`, an die **Engine**. Die Oberfläche weiß nichts von git oder ssh.
2. Die **Engine** schreibt in ihrer lokalen Kopie eine Datei `talk/0001/20261129T000558Z-wang.md`: Problemnummer, Zeit, ihre Kennung. Sie macht einen Commit, dessen Nachricht die Zeile `Problem: 0001` trägt, und signiert ihn mit dem Schlüssel dieses Geräts.
3. Der Beitrag ist jetzt auf ihrem Gerät; ein Netzausfall kann ihn nicht mehr verlieren. Offline zeigt der Bildschirm „Hier gespeichert; wird gesendet, sobald online“. Die Engine versucht weiter zu pushen.
4. **sshd** bestätigt mit ihrem öffentlichen Schlüssel, dass sie die private Hälfte hält, und lässt sie dann nichts anderes ausführen als `teahouse-relay shell <ihr Schlüssel>`.
5. **Die Shell des Relays** prüft den Sitzplan: Hat dieser Schlüssel einen Platz in `wutong`? Ja. Sie will schreiben, also ersetzt sich die Shell durch `git receive-pack`.
6. **git** legt den neuen Commit in Quarantäne, lässt `main` stehen und führt den Hook `pre-receive` aus.
7. **Der Hook des Relays** prüft Punkt für Punkt: Ist die Signatur gültig? Ist der Unterzeichner die Person im Dateinamen? Gibt es eine Zeile `Problem:`? Gibt es Problem 0001? Sie ist Gast – fügt dieser Push nur einen eigenen Beitrag hinzu? Liegt der Zeitstempel mehr als zehn Minuten vor der Uhr des Servers?
8. Alles gut: git rückt `main` einen Schritt vor. Irgendetwas falsch: Der ganze Push ist nichtig, die Engine bekommt die Gründe, die Oberfläche zeigt „Das Haus hat diese Änderung nicht angenommen.“ mit den Gründen, und was sie geschrieben hat, wird ein Entwurf; nichts geht verloren.
9. Die Geräte der anderen bekommen den Commit bei ihrer nächsten Synchronisierung. Von da an ist er in allen Händen, mit Inhalt, Signatur und seinem Platz in der Geschichte.

## Wenn abgelehnt wird

Die vier Pushes unten habe ich als Gast gemacht; rechts die Antwort des Hauses, wörtlich.

| Gepusht | Antwort des Hauses |
|---|---|
| Ein eigener neuer Beitrag | Angenommen |
| Eine Änderung an einem früheren eigenen Beitrag | posts are never edited, add a new post instead |
| Ein Beitrag mit Zeitstempel eine Stunde in der Zukunft | a stamp may be at most 10 minutes ahead of the relay's clock |
| Ein Beitrag, dessen Dateiname eine fremde Kennung trägt | is signed by zhou, not by you; name your post …-wang.md |

Der dritte erlaubt zehn Minuten, weil die Uhr eines Telefons falsch gehen kann. Zeitstempel in der Vergangenheit sind in Ordnung: Das kann einfach ein offline geschriebener, später gesendeter Beitrag sein. Beiträge werden in der Reihenfolge gezeigt, in der sie in den Raum kamen, nicht nach der Zeit im Dateinamen; den Stempel zu ändern bringt also nichts.

## Genau gelesen

**Wie der Pförtner an den Platzanweiser übergibt.** sshd fragt das Relay: „Kennst du diesen Schlüssel?“, und das Relay antwortet mit einer Zeile:

<!-- aus relay/src/admin.rs -->
```rust
            format!(
                "restrict,command=\"{binary} --root {root_s} shell {}\" {} teahouse",
                k.blob_b64(),
                k.openssh()
            )
```

**Was sie tut**: Sie baut eine Zeile „autorisierter Schlüssel“ im Format von sshd selbst. In der Mitte steht der Schlüssel; davor ist `command="… shell …"` der erzwungene Befehl, und `restrict` schaltet Portweiterleitung, Terminal und alle anderen Extras ab.

**Warum so**: Das ist die eigene Syntax von sshd, seit über zwanzig Jahren in Gebrauch; Teehaus hat nichts davon erfunden. Ein Schlüssel, der auf keinem Sitzplan steht, bekommt auch eine Zeile, nur mit `redeem-shell` als Befehl: Er kann eine Einladung einlösen und sonst nichts (Kapitel 7 und 9).

**Wie der Platzanweiser den Schlüssel an den Prüfer weitergibt.** Bevor sie sich durch git ersetzt, löscht die Shell eine Reihe von Umgebungsvariablen und setzt dann selbst drei:

<!-- aus relay/src/shell.rs -->
```rust
    ] {
        cmd.env_remove(v);
    }
    cmd.env("GIT_CONFIG_NOSYSTEM", "1");
    cmd.env("TEAHOUSE_KEY", key.blob_b64());
    cmd.env("TEAHOUSE_HOUSE", &id);
    cmd.env("TEAHOUSE_ROOT", &root_str);
    let err = cmd.exec();
```

Der Hook braucht diese Variablen als Erstes und lehnt ohne sie ab:

<!-- aus relay/src/hook.rs -->
```rust
pub fn pre_receive(root: &Root) -> Result<()> {
    let key_b64 = env("TEAHOUSE_KEY")?;
    let house = env("TEAHOUSE_HOUSE")?;
    let key = PublicKey::from_blob_b64(&key_b64)?;
    let updates = read_updates(io::stdin().lock())?;
    let git = Git::inherited();

    let members = members_at(&git, MAIN_REF)?;
```

**Was sie tut**: Shell und Hook sind zwei Läufe desselben Programms, mit git dazwischen. Die Shell gibt dem Hook über Umgebungsvariablen mit, „welcher Schlüssel pusht, in welchen Raum“. Ohne sie antwortet der Hook: „pushes must arrive through the relay“.

**Warum so**: Erst löschen, dann setzen. Wer pusht, kann kein eigenes `TEAHOUSE_KEY` mitbringen, um sich als jemand anderes auszugeben, denn die Shell löscht es zuerst. Und ein Push, der die Shell umgeht, gibt dem Hook nie einen Schlüssel; nichts wird durchgelassen.

Die letzte Zeile, `members_at(&git, MAIN_REF)`, liest den Sitzplan, wie er jetzt auf `main` steht – den Sitzplan **vor** diesem Push. Kapitel 8 erklärt, warum diese Zeile der Schlüssel zum ganzen Entwurf ist.

## Warum nicht selbst schreiben

In der Sicherheit ist selbst geschriebener Code der gefährlichste. Teehaus steht, so weit es geht, auf Dingen, die Jahrzehnte von Angriffen überstanden haben:

| Bedarf | Geliefert von | In Gebrauch seit |
|---|---|---|
| Menschen erkennen, verschlüsselte Übertragung | OpenSSH | 1999 |
| Speicherung, Synchronisierung, Geschichte | git | 2005 |
| Abfangen und Urteilen | git-Hooks | 2005 |
| Signaturen | ed25519 | 2011 |

Deshalb hat das Relay keinen eigenen Netzdienst, liest kein Netzprotokoll und läuft nicht dauernd: Für jede Verbindung startet es, urteilt und endet. Dauernd läuft sshd. Das Relay tut die eine Sache, die noch niemand getan hatte: **nach Platz urteilen**.

Zu dieser Denkweise gibt es einen klassischen Aufsatz: Saltzer und Schroeder, *The Protection of Information in Computer Systems* (1975). Teehaus nutzt vier seiner Grundsätze:

- **Sparsamkeit des Mechanismus**: Je weniger Code zu prüfen ist, desto besser. Das Relay nutzt keine Bibliotheken Dritter; jede Zeile, die über den Einlass entscheidet, steht in diesem Repository.
- **Sichere Voreinstellung**: Im Zweifel ablehnen.
- **Vollständige Vermittlung**: jeder Commit, jeder Pfad, jedes Mal; nichts wird durchgewinkt, weil es eben erst geprüft wurde.
- **Geringstes Privileg**: Ein Gast kann nur eigene Beiträge hinzufügen; ein Gehilfe kann den Sitzplan nicht anfassen.

## Übung

**In der App**: in einem echten Raum das Netz ausschalten und einen Beitrag schreiben. Der Bildschirm zeigt „Hier gespeichert; wird gesendet, sobald online“. Das Netz einschalten, auf „Eingetragen ✓“ warten, dann ein anderes Gerät synchronisieren und den Beitrag dort sehen.

**Auf der Kommandozeile** (Linux oder WSL): `./scripts/demo.sh` ausführen und Schritt 11 lesen, die letzten fünf Zeilen des Prüfprotokolls. Jede Zeile ist ein Ereignis: `shell.write` ist der Platzanweiser, der jemanden zum Schreiben einlässt, `push.denied` der Prüfer, der ablehnt, mit den Gründen.

**Ergebnis**: Jede Zeile des Prüfprotokolls passt zu einem der neun Schritte.

## Zusammenfassung

**In einem Wort**: fünf Hände.

**In einem Satz**: Pförtner und Einräumen sind alter Code anderer Leute; Teehaus schreibt nur den Platzanweiser und den Prüfer.

**In einem Absatz**: Eine Gruppe braucht nicht „einen Server, der meine Sachen speichert“, sondern „einen Ort, den niemand umgehen kann und der entscheidet, wer was geschrieben hat und ob er durfte“ (Voraussetzung). Deshalb setzt Teehaus seine Prüfungen an zwei Toren an, die ohnehin nicht zu umgehen sind: Nach der Schlüsselprüfung kann sshd die Person nur an das Relay übergeben, und nach der Annahme muss git zuerst den Hook fragen; das Relay selbst läuft nicht dauernd, lauscht nicht im Netz und nutzt keine Bibliotheken Dritter (Entwurf). So stellt jede Station zwischen dem Tippen und dem Eintrag im Raum dem Beitrag eine Frage; kann er sie nicht beantworten, kehrt er in deine Entwürfe zurück, kein Wort verloren (Folge).

**Neue Begriffe**: ssh · sshd · erzwungener Befehl · Engine · Push · Quarantäne · Hook · `pre-receive` · `post-receive` · Prüfprotokoll · Synchronisierung
