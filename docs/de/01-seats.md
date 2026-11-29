# Kapitel 1　Drei Arten von Plätzen

[Vorwort](../../README.de.md) · Weiter: [Einen Raum eröffnen](02-open.md)

Chen Li hat den Raum Wutong-Gasse Nr. 3 eröffnet und ist sein Gastgeber. Eines Tages nimmt er eine Stelle in einer anderen Stadt an und zahlt den Server nicht mehr. Der Parkplan ist erst bei seiner zweiten Fassung. Was wird aus dem Raum?

Die Antwort liegt im zweiten Platz.

## Fünf Schreibvorgänge an einem Abend

Die Wutong-Gasse Nr. 3 hat neun Leute. Chen Li ist **Gastgeber**, Zhou Xiaoman **Gehilfin**, Tante Wang, Li Jianguo und fünf weitere sind **Gäste**. Problem 0001 heißt „Kaum freie Parkplätze im Hof“: 42 Stellplätze, 57 Autos.

Die fünf Vorgänge unten sind wirklich passiert (`scripts/demo.sh`, siehe Übung); rechts steht, was der Server sagte.

| Wer | Tut was | Ergebnis |
|---|---|---|
| Zhou Xiaoman (Gehilfin) | Fügt unter Problem 0001 das Ergebnis „Parkplatzplan“ hinzu | Angenommen |
| Zhou Xiaoman (Gehilfin) | Ändert ihren eigenen Platz im Sitzplan auf Gastgeber | Abgelehnt: the steward may only change problems/, works/, board/ and talk/ |
| Tante Wang (Gast) | Fügt das Ergebnis „Plan zur Platzteilung“ direkt hinzu | Abgelehnt: guests cannot write main except adding their own posts under talk/ |
| Tante Wang (Gast) | Reicht denselben Plan als Vorschlag ein | Angenommen, als Vorschlag `night-share` |
| Chen Li (Gastgeber) | Übernimmt den Vorschlag | In den Raum geschrieben |

Es gibt eine einzige Regel: **Was direkt geschrieben werden darf, entscheidet der Platz; alles andere wird zuerst ein Vorschlag und wartet auf jemanden, der entscheiden darf.**

Wenn Chen Li weg ist, hält Zhou Xiaoman eine vollständige Kopie des Raums. Sie kann ihn unverändert auf einem anderen Server neu eröffnen, wird Gastgeberin, und Chen Li wird Gast. Kein Eintrag der Geschichte geht verloren. Das ist die **Nachfolge**, Thema von Kapitel 11.

## Die drei Plätze

| | Gastgeber ■ | Gehilfe ▲ | Gast ● |
|---|---|---|---|
| Wie viele | Genau 1 | 0 oder 1 | Die übrigen, insgesamt höchstens 15 |
| Liest | Alles | Alles | Alles |
| Schreibt direkt | Alles, auch den Sitzplan | Probleme, Ergebnisse, Aushänge, Beiträge | Nur eigene neue Beiträge |
| Vorschläge | Übernimmt oder lehnt ab | Übernimmt oder lehnt ab (außer solchen, die den Sitzplan berühren) | Macht, überarbeitet, zieht eigene zurück |
| Löscht fremde Beiträge | Ja | Ja | Nein |
| Lädt ein, ändert Plätze | Ja | Nein | Nein |
| Wenn der Gastgeber weg ist | — | Erbt den Raum | — |

Ein paar Begriffe:

- **Problem**: eine Sache, die der Raum erledigen will, etwa „Kaum freie Parkplätze im Hof“. Jedes hat eine Nummer.
- **Ergebnis**: was rund um ein Problem entsteht: Pläne, Tabellen, Bilder, Anhänge.
- **Beitrag**: was unter ein Problem oder einen Aushang geschrieben wird. Einmal geschrieben, nie geändert.
- **Vorschlag**: etwas, das ein Gast hinzufügen oder ändern will. Übernommen, wird es in den Raum geschrieben; abgelehnt, bleibt es ebenfalls in der Geschichte.
- **Sitzplan**: die Datei, die festhält, wer im Raum sitzt, auf welchem Platz.

Die Grenze des Gehilfen ist der Sitzplan: Übernimmt ein Gehilfe einen Vorschlag, der den Sitzplan ändert, lehnt der Server ihn trotzdem ab. Ein Gehilfe kann die Dinge führen, aber niemanden befördern, sich selbst eingeschlossen.

Ein neues Problem, das ein Gast vorschlägt, kann vorerst nur der Gastgeber ablehnen: Die Ablehnung schreibt einen Eintrag „über den Raum selbst“, und solche Einträge gehören allein dem Gastgeber.

## Genau gelesen

Die folgende Stelle entscheidet, wer welche Datei direkt schreiben darf. Man kann sie lesen, ohne programmieren zu können.

<!-- aus core/src/rules.rs -->
```rust
pub const STEWARD_DIRS: &[&str] = &["problems/", "works/", "board/", "talk/"];
```

<!-- aus core/src/rules.rs -->
```rust
pub fn may_write_on_main(role: Role, path: &str) -> bool {
    match role {
        Role::Host => true,
        Role::Steward => STEWARD_DIRS
            .iter()
            .any(|d| path.starts_with(d) && path.len() > d.len()),
        Role::Guest => false,
    }
}
```

**Was sie tut**: Sie beantwortet je nach Platz eine Ja-Nein-Frage: Darf dieser Platz diese Datei direkt ändern? Der Gastgeber (Host) immer; der Gehilfe (Steward) nur, wenn die Datei in einem der vier Ordner liegt; der Gast (Guest) nie. Die eigenen Beiträge eines Gastes werden auf einem anderen Weg durchgelassen, siehe Kapitel 6.

**Warum so**: Die Rechte des Gehilfen sind eine Liste, wohin er darf, nicht eine Liste, wohin er nicht darf. Bekommt der Raum eines Tages einen neuen Ordner, kann der Gehilfe ihn nicht anfassen, bis jemand ihn ausdrücklich in die Liste aufnimmt. Ein vergessener Eintrag lässt dem Gehilfen etwas weniger Macht, nie etwas mehr.

Die halbe Bedingung `path.len() > d.len()` schließt eine kleine Lücke: Der Ordner `works/` selbst zählt nicht als „in works/“; nur Dateien wie `works/0001/plan.md` zählen.

## Übung

**Ohne Server**: in der App „Erst den Walnussgarten ansehen“ wählen.

1. In „Wutong-Gasse Nr. 3“ sitzt du auf dem Platz von Chen Li, dem Gastgeber. Auf der Seite der Plätze ist das Quadrat der Gastgeber, das Dreieck der Gehilfe, der Kreis ein Gast; freie Plätze sind mitgezeichnet.
2. Im „Kant-Lesekreis“ sitzt du auf dem Platz von Xu Qing, einem Gast. Unter einem der Probleme ein Ergebnis ändern.

**Ergebnis**: Im Kant-Lesekreis landet die Änderung bei „Vorschlag machen“, und der Knopf heißt „An den Gastgeber schicken“; in der Wutong-Gasse Nr. 3 schreibt dieselbe Handlung direkt in den Raum.

**Mit einem Linux-Rechner oder WSL**: `./scripts/demo.sh` im Wurzelverzeichnis des Repositorys ausführen. Es eröffnet mit echtem git und echten Signaturen einen vorübergehenden Raum, führt die fünf Vorgänge oben und eine Nachfolge aus, gibt alle zwölf Schritte aus und endet mit „演示结束。“ (Ende der Vorführung).

## Zusammenfassung

**In einem Wort**: Platz.

**In einem Satz**: Was du direkt schreiben darfst, entscheidet dein Platz; der Rest wird zuerst ein Vorschlag.

**In einem Absatz**: Eine Gruppe, die etwas erledigen will, braucht jemanden, der entscheiden kann, ohne dass diese Person alles besitzt (Voraussetzung). Deshalb hat ein Raum drei Plätze: Der Gastgeber darf alles ändern, der Gehilfe führt die täglichen Inhalte und erbt den Raum, wenn der Gastgeber weg ist, der Gast darf nur Beiträge schreiben und vorschlagen; der Server prüft diese Grenzen, niemand verlässt sich auf gutes Benehmen (Entwurf). So hat ein Raum einen Besitzer und verschwindet doch nicht, wenn dieser geht; jede Idee eines Gastes hat einen Ort und jemanden, der dafür einsteht (Folge).

**Neue Begriffe**: Raum · Gastgeber · Gehilfe · Gast · Sitzplan · Problem · Ergebnis · Beitrag · Vorschlag · übernehmen · Nachfolge
