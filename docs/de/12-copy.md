# Kapitel 12　Die lokale Kopie

Zurück: [Nachfolge](11-succession.md) · Weiter: [Zuerst lokal](13-write.md)

Dies ist das erste Kapitel von Teil vier. Teil vier behandelt `client/`: 12.842 Zeilen Rust, die **Engine** auf jedem Gerät. Die Oberfläche (Teil fünf) ist nur ein Fenster darauf.

Warum kann Tante Wangs Telefon offline noch jeden Beitrag und jede Fassung jedes Plans aus drei Monaten im Raum zeigen?

## Wie groß ist ein Jahr eines Raums?

Weil jedes Gerät eine vollständige Kopie des ganzen Raums hält: ein gewöhnliches git-Repository.

Wie groß ist ein Jahr eines Raums? Nehmen wir einen geschäftigen: 15 Leute, je zwei Beiträge am Tag, 365 Tage – 10.950 Commits über 40 Probleme. Ein solches Repository mit git gebaut und gemessen:

| | Wert |
|---|---|
| Größe nach dem Packen | 7,06 MiB |
| Lokal klonen | 647 Millisekunden |
| Alle 10.950 Commits von Anfang an lesen (`git log`) | 48–55 Millisekunden |

(Gemessen mit der git-Kommandozeile. Die Engine nutzt libgit2: gleiches Format, gleiche Größenordnung, aber nicht dasselbe Programm. Anhänge sind nicht enthalten; siehe Kapitel 10.)

Ein Jahr Diskussion ist kaum größer als ein Handyfoto. Jedem eine ganze Kopie zu geben ist also bezahlbar.

Die Kopie liegt im Anwendungsdatenordner jedes Geräts:

| System | Ordner |
|---|---|
| Windows | `%APPDATA%\teahouse` |
| macOS | `~/Library/Application Support/teahouse` |
| Linux | `~/.local/share/teahouse` |
| Android | Der eigene Datenordner der App |

Auch der Geräteschlüssel `device` liegt hier (Kapitel 5).

## Lesen geht nie ins Netz

Jedes „Lesen“ der Engine schaut nur auf das, was in der lokalen Kopie **committet** ist: `main` und die Vorschlagszweige. Nie auf nicht committete Dateien im Arbeitsverzeichnis, nie ins Netz. Lesen muss also schnell sein, und das ist es.

Synchronisieren ist etwas anderes (Kapitel 14): die neuen Commits des Hauses herunterholen und die eigenen hinaufschicken. Lesen und Synchronisieren sind getrennt; offline funktioniert Lesen wie immer, nur ohne das, was andere gerade geschrieben haben.

## Wie die Dateien eines Raums aussehen

Das Relay kümmert sich nur um Pfade und Rechte; was in den Dateien steht, ist eine Vereinbarung zwischen den Clients.

```text
<Raum>/
├── .teahouse/members.toml        der Sitzplan (Kapitel 4)
├── problems/0001-停车位.md       eine Datei pro Problem
├── works/0001/错峰共享方案.md    Ergebnisse, nach Problem
├── board/2026-10-25-meeting.md   Aushänge
└── talk/0001/20261129T000558Z-wang.md   Beiträge: Problemnummer / Zeit-Autor
```

Eine Problemdatei beginnt mit ein paar Zeilen `Schlüssel: Wert` zwischen zwei Zeilen `---`, ihrem **Frontmatter**:

```markdown
---
title: 小区停车位不好找
status: active
owner: wang
---
晚上七点以后院内车位全满……

## 现状
院内共 42 个车位……
```

`status` ist einer von dreien: `open` (unbeansprucht), `active` (in Arbeit), `solved` (erledigt). Der Absatz vor dem ersten `##` ist die Zusammenfassung; jeder `##`-Abschnitt ist ein Block in der Oberfläche.

## Genau gelesen

<!-- aus client/src/house.rs -->
```rust
//! A snapshot of one teahouse's local clone, and every read view built from
//! it (docs/zh/b-commands.md "读取"). Reads only committed objects of the local
//! `main` and `refs/proposals/*`; never the network, never the working tree.
```

**Was sie tut**: `house.rs` ist das größte Lesemodul der Engine (1.206 Zeilen). Jede Seite, die die Oberfläche braucht – Plätze, Problemliste, die Geschichte eines Problems, das Archiv –, wird hier aus einem einzigen „Schnappschuss“ berechnet.

**Warum so**: „Nur committete Objekte“ macht Lesen zu einer reinen Berechnung: Derselbe Commit ergibt immer dieselbe Seite. Das Arbeitsverzeichnis könnte ein anderes Programm angefasst haben oder halb geschrieben sein; committete Objekte sind nach ihrem Hash benannt und können sich um kein einziges Byte ändern.

<!-- aus client/src/git.rs -->
```rust
//! The engine never runs an external git program: it must compile into the
//! Android app unchanged (docs/zh/05-keys.md, §7). Everything here reads
//! committed objects, never the working tree, and answers the same questions
//! the relay asks `git` itself (first-parent steps, trailers, diffs), so both
//! sides agree on what a commit is. `tests/read.rs` builds its clones with
//! the git program to keep the two in step. Rename detection stays off
//! everywhere: a move is a deletion plus an addition, as the relay's
//! `--no-renames` sees it.
```

**Was sie tut**: Das Relay fragt das Programm git alles (Kapitel 10), die Engine aber führt gar kein externes git-Programm aus; sie nutzt libgit2, in die Engine einkompiliert.

**Warum so**: Ein Android-Telefon hat kein git-Programm, und die Engine muss unverändert in die Handy-App. Der Preis sind zwei git-Implementierungen, Relay und Engine, die einen Commit verschieden verstehen könnten. Deshalb baut `tests/read.rs` seine Test-Repositorys absichtlich mit dem Programm git und liest sie mit der Engine; sind die beiden uneins, scheitert der Test. Noch ein Detail: Beide Seiten schalten die Erkennung von Umbenennungen ab – ein Verschieben ist ein Löschen plus ein Hinzufügen –, sonst sähe eine Seite eine Umbenennung, wo die andere ein Löschen und ein Hinzufügen sieht.

Die Oberfläche bekommt JSON. Ein Platz sieht so aus:

<!-- aus client/src/model.rs -->
```rust
pub struct Member {
    pub id: String,
    pub name: String,
    pub role: &'static str,
```

Alle Felder stehen in `client/src/model.rs`, das eins zu eins zu `app/src/api/types.ts` passt.

## Noch nicht

- Der Geräteschlüssel ist eine gewöhnliche Datei im Anwendungsdatenordner (Modus 0600), noch nicht im Schlüsselbund des Systems. Das alte CLIENT-API.md sagte „Schlüsselbund des Systems“; das war der Plan, nicht der Stand.
- Was zu tun ist, wenn Kopien wachsen (nur eine jüngere Strecke behalten, ein flacher Klon), ist nicht gebaut und noch nicht nötig: Ein Jahr sind 7 MB.

## Übung

Auf einem Rechner, der schon einen Platz hat (Linux oder WSL), offline:

```sh
git -C ~/.local/share/teahouse/houses/<Raum-ID> log --format='%h %an %s' main | head
```

(Der genaue Ordnername ist, was `ls ~/.local/share/teahouse/houses` aufführt.)

**Ergebnis**: Auch offline werden die neuesten Commits ausgegeben, eine Person und eine Commit-Nachricht pro Zeile. Dieses Gerät hält wirklich den ganzen Raum.

## Zusammenfassung

**In einem Wort**: Kopie.

**In einem Satz**: Jedes Gerät behält den ganzen Raum; Lesen liest nur die lokale Kopie.

**In einem Absatz**: Server stehen still und Netze fallen aus, und eine Gruppe, die etwas erledigen will, kann nicht mit ihnen stehenbleiben (Voraussetzung). Deshalb behält jedes Gerät eine vollständige git-Kopie, die Engine liest nur committete lokale Objekte, nie das Netz oder das Arbeitsverzeichnis; sie nutzt ein einkompiliertes libgit2, und Tests halten es einig mit dem git hinter dem Relay (Entwurf). So lässt sich die ganze Geschichte offline lesen, ein Jahr eines Raums sind ein paar MB, die jeder behalten kann, und „es zählt nur, was auf dem Server ist“ bleibt dem nächsten Kapitel (Folge).

**Neue Begriffe**: Engine · zuerst lokal · Klon · libgit2 · Schnappschuss · Frontmatter · Erkennung von Umbenennungen · JSON
