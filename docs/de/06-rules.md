# Kapitel 6　Wer welche Datei anfassen darf

Zurück: [Schlüssel und Fingerabdrücke](05-keys.md) · Weiter: [Pförtner und Platzanweiser](07-gate.md)

Tante Wang will in ihrem gestrigen Beitrag einen Tippfehler verbessern. Das Haus lehnt ab: „posts are never edited, add a new post instead“. In welcher Codezeile wird das gesagt? Und wie viele Prüfungen kamen davor?

## Drei Siebe

Was ein Push mitbringt, geht durch drei Siebe, von grob nach fein:

| Sieb | Fragt | Hängengeblieben (alles wirklich gepusht) |
|---|---|---|
| 1. Zweig | Welcher Zweig wird geändert? Darfst du ihn ändern? | Ein Gast pusht nach `refs/proposals/zhou/plan`: nur der eigene Vorschlagszweig · ein Tag `refs/tags/v1`: ein Raum hat nur main und Vorschlagszweige |
| 2. Pfad | Welche Dateien ändert jeder Commit? Darf dein Platz sie ändern? | Der Gastgeber pusht `.TeaHouse/members.toml`: imitiert .teahouse/ · ein Gast ändert `works/0001/…`: bitte Vorschlag machen |
| 3. Inhalt | Ist die Datei selbst in Ordnung? | Ein Beitrag von 33.000 Bytes: Beiträge und Aushänge höchstens 32 KiB |

Ein Raum hat nur zwei Arten Zweige: `main`, die maßgebliche Fassung des Raums, und die eigenen Vorschlagszweige jedes Mitglieds `refs/proposals/<Kennung>/<Name>`. Jede Änderung eines Gastes außer seinen eigenen neuen Beiträgen geht in seine eigenen Vorschlagszweige.

Das erste Sieb schaut nur auf Zweignamen, nicht auf Inhalte; es ist das billigste und kommt zuerst. Das zweite und dritte gehen Commit für Commit, Datei für Datei. Die Regeln selbst stehen in `core/src/rules.rs`, kleine Funktionen, die keine Dateien lesen und kein Netz berühren; auf einen echten Push wendet sie der Hook des Relays an, `relay/src/hook.rs` (Kapitel 8).

## Genau gelesen

**Erstes Sieb**: Wem gehört der Vorschlagszweig?

<!-- aus core/src/rules.rs -->
```rust
        RefKind::Proposal { owner, .. } => {
            // Your own namespace is yours; the host and the steward may also
            // clear others' proposals after deciding on them (the steward
            // adopts and declines too: 法则第 5 条, 2026-11-07).
            if *owner == member_id || (op == Op::Delete && role != Role::Guest) {
                Allow
            } else {
```

**Was sie tut**: Im eigenen Namensraum darf man anlegen, ändern und löschen. In einem fremden dürfen nur Gastgeber und Gehilfe handeln, und nur löschen: Nach dem Übernehmen oder Ablehnen räumen sie den Zweig auf.

**Warum so**: Ein Vorschlagszweig ist der einzige Ort, an dem ein Gast „immer wieder überarbeiten“ darf. Sein Besitzer darf ihn mit Gewalt überschreiben: Der Vorschlag ist noch nicht in der maßgeblichen Fassung, ihn zu überschreiben schreibt keine Geschichte um. Gastgeber und Gehilfe dürfen löschen, aber nicht ändern: Über einen Vorschlag zu entscheiden heißt nicht, einen fremden umzuschreiben.

**Zweites Sieb**: Was ein Gast mit einer Datei unter `talk/` gemacht hat.

<!-- aus relay/src/hook.rs -->
```rust
    let post = parse_talk_path(path);
    match (status, &post) {
        ('A', Some(p)) if p.author == me => None,
        ('A', Some(p)) => Some(format!(
            "{path} is signed by {}, not by you; name your post …-{me}.md / 只能以自己的名义留言（文件名结尾应是 -{me}.md）",
            p.author
        )),
        ('M', Some(_)) => Some(format!(
            "{path} was already posted; posts are never edited, add a new post instead / 留言写下后不能修改，请另发一条"
        )),
        ('D', Some(_)) => Some(format!(
            "{path}: guests cannot remove posts; ask the steward or host / 客人不能删除留言，请找伙计或东家"
        )),
```

**Was sie tut**: `status` ist das Wort von git dafür, was mit der Datei geschah: A hinzugefügt, M geändert, D gelöscht. `parse_talk_path` liest den Autor eines Beitrags aus seinem Pfad: `talk/0001/20261129T000558Z-wang.md` gehört `wang`. Einen eigenen Beitrag hinzuzufügen geht durch (`None` heißt: kein Problem); alles andere bekommt einen Grund. Die Antwort auf die Eingangsfrage ist die Zeile `('M', Some(_))`.

**Warum so**: Der Autor steht im Dateinamen, nicht im Inhalt. Wer einen Beitrag geschrieben hat, lässt sich entscheiden, ohne ihn zu öffnen, und den Dateinamen vergleicht git jedes Mal, unumgänglich. Die Signatur wiederum garantiert, dass der Autor im Dateinamen die pushende Person ist (Kapitel 8). Zusammen lässt sich ein Beitrag weder fälschen noch nachträglich ändern.

**Drittes Sieb, eine seiner Regeln**: Pfade, die wie der Sitzplan aussehen.

<!-- aus core/src/rules.rs -->
```rust
pub fn is_reserved_lookalike(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or("");
    if first == ".teahouse" {
        return false;
    }
    let normalised = first.trim_end_matches(['.', ' ']).to_ascii_lowercase();
    normalised == ".teahouse" || normalised.starts_with(".teahouse:") || normalised == "teahou~1"
}
```

**Was sie tut**: In git sind `.TeaHouse/` und `.teahouse/` zwei verschiedene Ordner. Unter Windows und macOS unterscheiden Dateinamen standardmäßig aber nicht zwischen Groß- und Kleinschreibung, Punkte und Leerzeichen am Ende von `.teahouse.` oder `.teahouse ` fallen weg, und `TEAHOU~1` ist der Kurzname von Windows für einen langen Namen. Auf dem Rechner eines Mitglieds ausgecheckt, könnten solche Pfade den echten Sitzplan überschreiben.

**Warum so**: Das gilt für alle, auch für den Gastgeber. Der Gastgeber darf den Sitzplan ändern, aber durch die Vordertür; ein solcher Pfad, wer auch immer ihn schreibt, lässt nur denselben Raum auf verschiedenen Rechnern verschieden aussehen.

## Der Rest des dritten Siebs

| Was | Regel |
|---|---|
| Beiträge, Aushänge | UTF-8-Klartext, höchstens 32 KiB (etwa zehntausend chinesische Zeichen), keine Steuerzeichen außer Tabulator und Zeilenumbrüchen |
| Zeitstempel eines Beitrags | Eine echte UTC-Zeit, höchstens 10 Minuten vor der Uhr des Relays |
| Jeder Commit | Genau eine Zeile `Problem:`: eine vierstellige Nummer (deren Problemdatei existieren muss), `board`, `proposal` oder `meta` |
| `Problem: meta` | Nur Commits des Gastgebers dürfen damit auf `main` |
| Problemdateien | Auf `main` eine `problems/<Nummer>-*.md` pro Nummer |
| Binärdateien | Über 1 MiB nicht in git; Anhänge gehen anderswohin (Kapitel 10) |

Die Zeile `Problem:` ist das Gerüst des ganzen Raums: Jeder Eintrag muss sagen, welchem Problem er gilt. Ein Commit, der es nicht kann, wird abgelehnt, selbst der des Gastgebers (Schritt 8 der Vorführung in Kapitel 1).

## Übung

In `core/src/rules.rs`, unter `may_write_on_main` (gelesen in Kapitel 1), stehen seine Tests:

<!-- aus core/src/rules.rs -->
```rust
        assert!(!may_write_on_main(Role::Steward, ".teahouse/members.toml"));
        assert!(!may_write_on_main(Role::Steward, "README.md"));
        assert!(!may_write_on_main(Role::Steward, "works"));
        assert!(!may_write_on_main(Role::Steward, "worksX/a"));
```

Darf ein Gehilfe `board/2026-12-01.md` schreiben? Nach diesem Muster `assert!(may_write_on_main(Role::Steward, "board/2026-12-01.md"));` hinzufügen und `cargo test -p teahouse-core` ausführen.

**Ergebnis**: Der Test besteht: `board/` steht auf der Liste des Gehilfen. `worksX/a` oben scheitert, weil es nicht in `works/` liegt: `starts_with("works/")` verlangt direkt nach `works` einen Schrägstrich; `path.len() > d.len()` schützt einen anderen Fall, den Ordner `works/` selbst.

## Zusammenfassung

**In einem Wort**: drei Siebe.

**In einem Satz**: Zuerst der Zweig, dann der Pfad, dann der Inhalt; jeder Eintrag muss sagen, welchem Problem er gilt.

**In einem Absatz**: Ein Raum enthält eine maßgebliche Fassung und die Entwürfe aller, Leute, die alles ändern dürfen, und Leute, die nur Beiträge schreiben dürfen (Voraussetzung). Deshalb haben die Regeln drei Schichten: Zweige sind `main` und die eigenen Vorschlagszweige jedes Mitglieds; Pfade werden nach Platz durchgelassen, und auf `main` darf ein Gast nur eigene Beiträge hinzufügen; Inhalte haben Grenzen bei Größe, Format und Zeit, und jeder Commit trägt eine Zeile `Problem:` (Entwurf). So heißt selbst etwas so Kleines wie „einen Tippfehler verbessern“, einen neuen Beitrag zu schreiben; dafür bleibt jeder Satz im Raum für immer so, wie er geschrieben wurde (Folge).

**Neue Begriffe**: Zweig (Ref) · `main` · Vorschlagszweig `refs/proposals/<id>/<name>` · `Problem:`-Trailer · `meta` · `board` · A / M / D · Dateisystem ohne Unterscheidung von Groß- und Kleinschreibung
