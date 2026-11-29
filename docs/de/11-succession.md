# Kapitel 11　Nachfolge

Zurück: [Kassenbuch und Lager](10-store.md) · Weiter: [Die lokale Kopie](12-copy.md)

Die Frage vom Anfang von Kapitel 1: Gastgeber Chen Li ist weg, der Server auch. Die Gehilfin Zhou Xiaoman hält eine vollständige Kopie. Wie führt sie den Raum weiter? Und ist, was sie eröffnet, noch derselbe Raum?

## Dieselbe Geschichte, ein anderes Haus

Schritt 10 von `scripts/demo.sh` tut genau das: Das alte Relay wird nicht mehr benutzt, und Zhou Xiaoman eröffnet den Raum aus ihrer eigenen Kopie auf einem neuen Relay wieder.

```text
teahouse "wutong" re-opened by zhou — history kept up to cbbbabc4c4 — succession commit a53be0c070
previous host chenli now has a guest seat
梧桐里三号院 (3 / 15)
  guest    chenli           陈立
  host     zhou             周小满
  guest    wang             王阿姨
```

(Die Spalte der Schlüssel ist hier weggelassen.) Auf dem neuen Relay hält `main` die unveränderte Geschichte bis `cbbbabc4c4`, jeder Commit mit demselben Hash wie zuvor; danach kommt ein einziger **Nachfolge-Commit** `a53be0c070`, der nur den Sitzplan ändert: Zhou Xiaoman wird Gastgeberin, Chen Li Gast, sonst bewegt sich nichts (`succeed()` aus Kapitel 4).

Die Antwort auf „ist es derselbe Raum?“ steckt in den Hashes. Jeder git-Commit ist nach einem Hash seines Inhalts und des Commits vor ihm benannt; ändert man irgendetwas in der Vergangenheit, ändert sich jeder spätere Name. Auf dem neuen Relay gleicht jeder Hash vor `cbbbabc4c4` dem alten, und jedes Mitglied kann mit seiner eigenen Kopie vergleichen: Kein Wort dieser Geschichte wurde geändert.

## Wer nachfolgen darf

Nur der Gehilfe. Der Betreiber führt auf dem neuen Server den Befehl aus:

```sh
teahouse-relay --root /var/lib/teahouse adopt wutong --from ~/clones/wutong --key @~/.ssh/id_ed25519.pub
```

`--from` ist die Kopie des Gehilfen, `--key` dessen öffentlicher Schlüssel.

<!-- aus relay/src/admin.rs -->
```rust
    let members = members_at(&src, &tip)?;
    let Some(me) = members.by_key(&key) else {
        bail!("that key has no seat in this teahouse");
    };
    if me.role != Role::Steward {
        bail!(
            "only the steward (伙计) can re-open a room; {} is {}",
            me.id,
            me.role
        );
    }
```

**Was sie tut**: Sie liest den Sitzplan am neuesten `main` der Kopie, sucht den Platz dieses Schlüssels und bricht ab, wenn es nicht der des Gehilfen ist.

**Warum so**: Das Urteil stützt sich auf den Sitzplan in der Kopie, nicht auf irgendetwas auf dem neuen Server, der noch nichts enthält. Den Platz des Gehilfen hat der Gastgeber selbst in den Sitzplan geschrieben; das Recht nachzufolgen ist, was der Gastgeber damals vergeben hat.

Dann wird die Geschichte unverändert importiert und mit `git fsck` geprüft:

<!-- aus relay/src/admin.rs -->
```rust
        let refspec = format!("{tip}:refs/heads/main");
        git.run(&["fetch", "--quiet", "--no-tags", &src_dir, &refspec])?;
        git.run(&["fsck", "--no-progress", "--no-dangling"])?;
```

**Was sie tut**: Sie holt das `main` der Kopie, wie es ist, und lässt git dann prüfen, dass jedes Objekt vollständig ist.

**Warum so**: Geholt werden die Commits selbst, nicht „die Dateien kopieren und neu committen“. Neu zu committen ergäbe neue Hashes: einen neuen Raum, der ähnlich aussieht, nicht denselben Raum.

## Noch nicht

Der Teil dieses Kapitels, der am deutlichsten gesagt werden muss.

1. **Nachfolge ist Handarbeit.** Die Geräte der anderen Mitglieder bemerken nicht, dass der Raum umgezogen ist. Zhou Xiaoman muss allen die Adresse des neuen Hauses sagen, und alle nehmen erneut Platz. v0.2 plant „überprüfbare Nachfolgemitteilungen“, damit Clients automatisch folgen; es gibt sie noch nicht.
2. **Nachfolge braucht nicht die eigene Signatur des Gehilfen.** `adopt` prüft nur „dieser öffentliche Schlüssel ist der des Gehilfen“, nicht, dass wer den Befehl ausführt, den privaten Schlüssel des Gehilfen hält. Öffentliche Schlüssel sind öffentlich; ein Gast mit einer Kopie könnte also auf einem anderen Server eine „Nachfolge“ eröffnen, in der der Gehilfe Gastgeber geworden ist. Clients folgen derzeit nicht automatisch, der Schaden ist also begrenzt; bevor automatisches Folgen (Punkt 1) gebaut wird, muss das behoben sein: Eine Nachfolgemitteilung muss mit dem Geräteschlüssel des Gehilfen signiert sein.
3. **Der Nachfolge-Commit ist nicht signiert.** Autor und Committer sind beide als der Gehilfe eingetragen, mit der E-Mail `<id>@teahouse.invalid` („Noch nicht“ in Kapitel 9).
4. **Ein neues Haus hat einen neuen Hostschlüssel.** Jedes Gerät meldet „Hostschlüssel geändert“, und es gibt noch keinen sicheren Weg, allen zu sagen, dass das ein normaler Umzug ist (Kapitel 14).

## Übung

`./scripts/demo.sh` ausführen und Schritt 10 lesen. Dann noch einmal ausführen und das Vorführverzeichnis behalten:

```sh
KEEP=1 ./scripts/demo.sh
```

Die letzte Zeile sagt, wo das Verzeichnis behalten wurde; darin ist `relay/` das alte Haus und `relay2/` das neue.

**Ergebnis**: `git log --format=%h main` in `houses/wutong.git` jedes Hauses: Die Ausgabe des neuen Hauses hat oben eine Zeile mehr, und jede Zeile darunter ist gleich.

## Zusammenfassung

**In einem Wort**: dieselbe Geschichte.

**In einem Satz**: Der Gehilfe eröffnet den Raum aus der eigenen Kopie unverändert in einem neuen Haus und fügt einen Commit hinzu, der den Sitzplan ändert.

**In einem Absatz**: Jedes Mitglied hält die ganze Geschichte, Daten gehen also nicht verloren, wenn der Server stillsteht; aber „abspalten können“ ist nichts Besonderes – schwer ist, welche Abspaltung zählt (Voraussetzung). Teehaus schreibt die Antwort in den Sitzplan: Der vom Gastgeber ernannte Gehilfe ist der Erbe; die Nachfolge importiert die Geschichte unverändert, samt Hashes, und fügt einen Nachfolge-Commit hinzu (Entwurf). So lässt sich ein Raum stilllegen, ohne zu verschwinden; aber „wer entscheidet“ ruht vorerst noch darauf, dass die Mitglieder es selbst anerkennen – automatische Nachfolge, vom Gehilfen signiert, ist noch nicht gebaut (Folge).

**Neue Begriffe**: Nachfolge · Erbe · `adopt` · Nachfolge-Commit · `Succession-From:` · `git fsck` · Hash-Kette
