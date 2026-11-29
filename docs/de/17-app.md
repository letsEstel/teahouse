# Kapitel 17　Die Oberfläche kennt kein git

Zurück: [Maschinen-Mitglieder](16-machines.md) · Weiter: [Form und Farbe](18-design.md)

Dies ist das erste Kapitel von Teil fünf. Teil fünf behandelt `app/`: etwa 11.100 Zeilen Svelte, TypeScript und ein wenig Rust – das Teehaus, das alle auf Telefon und Rechner sehen.

Die Oberfläche hat ein Dutzend Seiten: Plätze, Probleme, Vorschläge, Aushänge, Archiv, Eingang, Meine Geräte… Sie brauchen alle möglichen Daten. Und doch gibt es zwischen Oberfläche und Engine nur eine Öffnung. Warum nur eine?

## Drei Backends, eine Öffnung

<!-- aus app/src/api/backend.ts -->
```ts
// 界面和引擎之间只有这一个口子：call(命令名, 参数)。
// 命令名、参数、返回值见 docs/zh/b-commands.md（类型在 ./types.ts）。
//   fake  —— 现在：假数据（./fake.ts），截图和预览都用它
//   http  —— 第 2 步：开发期 POST http://127.0.0.1:7377/v1/<命令名>
//   tauri —— 打包后 invoke('<命令名>', 参数)（./tauri.ts）
```

Seiten lesen mit `api('problem', {...})` und schreiben mit `write('note', {...})`; beide reichen den Befehl nur an dasselbe `backend.call` weiter. Hinter `backend` kann dreierlei stehen:

| Backend | Wann | Daten von |
|---|---|---|
| `fake` | Vorschau im Browser, Screenshots, der Walnussgarten | Sieben erfundene Stände in `app/src/data/` |
| `http` | Während der Entwicklung | `teahouse-client serve` auf diesem Rechner (Kapitel 16) |
| `tauri` | Die gepackte App | Die Engine im selben Prozess |

Alle drei stimmen bei Befehlsnamen, Argumenten und Rückgabewerten wortgleich überein. Eine Seite, die im Browser mit Testdaten abgestimmt wurde, verbindet sich also gepackt mit einem echten Raum, ohne eine Zeile der Seite zu ändern.

**Warum so**: Mit einer Öffnung berührt die Oberfläche nie git, ssh oder Schlüssel. Sie weiß nicht, was ein „Commit“ ist; sie kennt nur „einen Beitrag schreiben“. Die Regeln liegen alle auf der Seite von Engine und Haus; ein Fehler in der Oberfläche setzt schlimmstenfalls einen Knopf an die falsche Stelle, ein Gesetz kann er nicht brechen.

Der Rückgabewert ist immer derselbe Umschlag: `{ok: true, data}` bei Erfolg, `{ok: false, error: {code, message, params}}` bei Fehlschlag. `code` ist einer von wenigen festen, etwa `offline`, `relay_refused`, `history_changed`, und die Oberfläche wählt nach `code` einen einfachen Satz (die Bildschirmtexte aus Kapitel 13 und 14).

## Die Hülle

Die gepackte App ist ein Tauri-Programm: ein Fenster mit einer Oberfläche aus Webseiten, dahinter die Rust-Engine, ins selbe Programm kompiliert.

<!-- aus app/src-tauri/src/lib.rs -->
```rust
//! The interface calls `invoke('<command>', args)` with the command names of
//! docs/zh/b-commands.md. One raw invoke handler hands every such call to
//! `Client::call`, which answers with the §4 envelope (`{ok, data}` or
//! `{ok: false, error}`); the shell passes it through unchanged. Git work can
//! take a while, so each call runs on its own thread instead of the UI loop.
```

**Was sie tut**: Die Hülle hat einen Handler, der jeden Befehl unverändert an `Client::call` der Engine übergibt und den Umschlag unverändert an die Oberfläche zurück. Jeder Aufruf läuft in einem eigenen Thread, damit eine langsame Synchronisierung die Oberfläche nicht einfriert.

**Warum so**: Die Hülle fügt keine Logik hinzu, deshalb können die Backends `tauri` und `http` genau gleich sein. Die Hülle selbst erledigt nur zwei Dinge, die die Engine nicht kann: eine vom Benutzer gewählte Datei unter einem Pfad ablegen, den die Engine nutzen kann (`stageFile`), und einen Anhang im Download-Ordner speichern, damit andere Apps ihn öffnen (`saveFile`).

Solange die App im Vordergrund ist, synchronisiert die Hülle alle 60 Sekunden jeden Raum und dehnt den Abstand, wenn nichts neu ist, bis auf 10 Minuten.

## Seiten

| Seite | Datei | Haupthandlung |
|---|---|---|
| Plätze | `views/House.svelte` | Jemanden an den Tisch einladen |
| Problemliste, ein Problem | `views/Problems.svelte`, `views/Problem.svelte` | Problem einbringen / Problem vorschlagen, Ergebnis hinzufügen, posten |
| Vorschlag, Vorschlag machen | `views/Proposal.svelte`, `views/Propose.svelte` | Übernehmen / Nicht übernehmen; an den Gastgeber schicken |
| Aushänge | `views/Board.svelte` | Aushang anbringen, Antwort schreiben |
| Archiv | `views/Archive.svelte` | Die Herkunft jeder Datei sehen; den ganzen Raum mitnehmen |
| Eingang | `views/Inbox.svelte` | Sehen, was mich betrifft |
| Meine Geräte | `views/Devices.svelte` | Gerät hinzufügen, eines entfernen |
| Platz nehmen | `views/Join.svelte` | Eine Einladung oder einen Kopplungscode einfügen |

Jede Seite hat eine Haupthandlung, und Knöpfe nennen die Folge: nicht „Mergen“, sondern „Übernehmen, in den Raum schreiben“.

## Übung

Node 22 nötig. In `app/`:

```sh
npm ci
npm run dev
```

`http://localhost:5173` öffnen; ohne gesetztes `VITE_BACKEND` nutzt der Browser das Backend `fake`. Adressen sehen aus wie `#/wutong/house`; ersetzt man `wutong` durch `kant`, `family`, `startup`, `band` oder `lab`, kommen die anderen Stände.

**Ergebnis**: Ohne jeden Server öffnet sich jede Seite. Sucht man in einer beliebigen Datei in `views/` nach `api(` und `write(`, ergeben sich Befehlsnamen, die alle einen gleichnamigen Befehl in `client/src/lib.rs` haben.

## Zusammenfassung

**In einem Wort**: eine Öffnung.

**In einem Satz**: Die Oberfläche sagt nur „was“, nie „wie“.

**In einem Absatz**: Die Oberfläche ändert sich jeden Tag; die Regeln dürfen sich nicht mit ihr ändern (Voraussetzung). Deshalb gibt es zwischen Oberfläche und Engine eine einzige Öffnung `backend.call(Befehl, Argumente)`, hinter der Testdaten, lokales HTTP oder die Engine im selben Prozess stehen können, alle drei wortgleich; die Hülle reicht Befehle nur weiter (Entwurf). So lassen sich Seiten mit Testdaten abstimmen und dann mit einem echten Raum verbinden; ein Fehler in der Oberfläche bricht nur, wie etwas aussieht, nie die Gesetze (Folge).

**Neue Begriffe**: Oberfläche · Backend · `api` / `write` / `backend.call` · Umschlag · Tauri · `invoke` · Hülle · `fake` / `http` / `tauri`
