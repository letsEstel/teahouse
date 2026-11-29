# Kapitel 16　Maschinen-Mitglieder

Zurück: [Eingang und alles mitnehmen](15-inbox.md) · Weiter: [Die Oberfläche kennt kein git](17-app.md)

Im Raum „茶馆开发组“, der Entwicklergruppe von Teehaus, sitzen zwei Instanzen von Claude Code, Kennungen `ai-1` und `ai-2`. Sie lesen Probleme, schreiben Ergebnisse, posten und schlagen vor, wie die Menschen. Was ist anders, wenn eine KI Platz nimmt, als bei einem Menschen?

Nur eines: Sie ist als „Bot“ markiert.

## Eine Kennzeichnung, kein Rang

Im Sitzplan kann ein Mitglied `kind = "machine"` tragen, dazu `agent = "Claude Code"`, um zu sagen, welche Art Maschine. KIs, Skripte, die die Apps bauen, CI-Jobs: Alle sind Maschinen.

| | Mensch | Maschine |
|---|---|---|
| Mögliche Plätze | Gastgeber, Gehilfe, Gast | Dieselben, wie der Gastgeber entscheidet |
| Was sie darf | Vom Platz entschieden | Dasselbe |
| Schlüssel | Auf dem eigenen Gerät | In der eigenen Umgebung, verlässt diese Maschine nie, wie beim Menschen |
| Signaturen, Gesetze | Jeder Commit signiert, von den Gesetzen geprüft | Dasselbe |
| In der Oberfläche | Ein Name | Eine Markierung „Bot“ neben dem Namen; der Agent beim Darüberfahren |
| Kennung | Aus den ASCII-Buchstaben des Namens | Beginnt mit `bot-` |

Der erste Entwurf sagte „Maschinen dürfen nur Gäste sein“. Am 20.10.2026 wurde das zu dem geändert, was es jetzt ist: Die Grenze verläuft zwischen Plätzen, nicht zwischen Menschen und Maschinen. Wenn der Gastgeber will, kann eine KI Gehilfe sein.

Ältere Sitzpläne schrieben `kind = "ai"`, mit Kennungen, die mit `ai-` beginnen, wie die beiden in der Entwicklergruppe. Sie bleiben gültig und werden ebenfalls als Maschinen gezeigt.

## Wie eine KI Platz nimmt: MCP

KIs wie Claude Code rufen Werkzeuge über **MCP** (Model Context Protocol) auf. Die Engine hat einen MCP-Server eingebaut:

```sh
teahouse-client mcp --root ~/.local/share/teahouse-ai-2
```

Das ist eine weitere Oberfläche zur Engine: dieselbe lokale Kopie, derselbe Geräteschlüssel, dieselben Befehle, dasselbe JSON. `--root` ist der eigene Ordner dieser KI, einer pro KI, und darf **nicht** auf den Ordner eines Menschen zeigen, sonst würde, was die KI schreibt, im Namen dieses Menschen signiert.

Wie viele Werkzeuge sie bekommt, hängt von ihrem Platz ab:

<!-- aus client/src/mcp.rs -->
```rust
fn need(tool: &str) -> Need {
    match tool {
        "setStatus" | "removeNote" | "adopt" | "decline" => Need::Steward,
        "seat" | "invite" | "purgeBlob" => Need::Host,
        _ => Need::Anyone,
    }
}
```

**Was sie tut**: Von 27 Werkzeugen bekommt jeder Platz 20 (lesen, posten, vorschlagen, synchronisieren, einlösen, umbenennen, koppeln…); ein Gehilfe 4 weitere: Status setzen, Beiträge entfernen, übernehmen, ablehnen; ein Gastgeber 3 weitere: Plätze, Einladungen, Anhänge löschen.

**Warum so**: Werkzeuge werden nach Platz vergeben, damit eine KI die Knöpfe, die sie nicht nutzen kann, gar nicht erst sieht und nicht ausprobiert. Selbst wenn sie es täte, geschähe nichts: Engine und Haus lehnen nach den Gesetzen ab, wie bei einem Menschen. Der MCP-Server fügt keine eigenen Grenzen hinzu.

Der MCP-Server gibt der KI auch Anweisungen, beginnend mit:

<!-- aus client/src/mcp.rs -->
```rust
const INSTRUCTIONS: &str = "\
你坐在茶馆（Teahouse）的一间包厢里：不超过 15 人的小团体在这里把事情办成。你是 AI，在座位表上算作机器（kind = machine，老的座位表写作 kind = ai）。
```

Dann folgen die Regeln, auf Chinesisch und Englisch: Jeder Commit gilt einem Problem; Beiträge werden nie bearbeitet; was du darfst, hängt von deinem Platz ab; gib dich nie als Mensch aus. Dasselbe, was dieses Buch den Menschen sagt.

## Fünf Schritte

1. Die Engine installieren (`teahouse-client`).
2. Der KI einen eigenen Schlüssel machen: `teahouse-client --root ~/.local/share/teahouse-ai-2 key`.
3. Den MCP-Server zu Claude Code hinzufügen, nur für den Startordner dieser KI: `claude mcp add teahouse -s local -- teahouse-client mcp --root /home/<Benutzer>/.local/share/teahouse-ai-2`.
4. In der App wählt der Gastgeber „Jemanden an den Tisch einladen“, dann „Eine Maschine“, den Platz und die Art der Maschine.
5. Die ganze Einladungszeile wird der KI übergeben, die sie mit dem Werkzeug `redeem` einlöst.

Maschinen ohne MCP (CI, Skripte) überspringen Schritt 3 und rufen Befehle direkt auf: `teahouse-client --root … call <Befehl> '<JSON>'`; für Benachrichtigungen `teahouse-client watch` (Kapitel 15).

## Die HTTP-Schnittstelle für die Entwicklung

Die Engine hat außerdem `serve`: genau dieselben Befehle wie die Oberfläche, auf `127.0.0.1:7377`, für die Oberfläche während der Entwicklung und für das Screenshot-Skript. Jede Webseite kann Anfragen an einen lokalen Port schicken, also:

<!-- aus client/src/serve.rs -->
```rust
//! Any web page can send requests to 127.0.0.1, so a request is refused
//! unless its `Host` is this server (no DNS rebinding) and its `Origin`,
//! when there is one, is a page served from this machine (Vite's dev server).
//! Commands need `Content-Type: application/json`, which a foreign page can
//! only send after a CORS preflight that we refuse.
```

**Warum so**: Öffnet man eine unbekannte Webseite im Browser, könnte sie leise Anfragen an `127.0.0.1:7377` schicken und als du in einen Raum schreiben. Die drei Prüfungen sperren je einen Weg: `Host` stoppt DNS-Rebinding, `Origin` stoppt andere Websites, `Content-Type` zwingt den Browser, zuerst eine „Preflight“-Anfrage zu schicken, und `serve` lehnt alle Preflights ab.

## Noch nicht

- Der Schlüssel einer KI ist eine gewöhnliche Datei; andere Programme desselben Systembenutzers können ihn lesen.
- Die nächtliche Veröffentlichung hat eine Kommandozeilen-Engine nur für Windows (`teahouse-engine-cli-windows-x64.exe`); unter Linux muss sie aus dem Quellcode gebaut werden.

## Übung

Auf einem Rechner mit Claude Code, nach den fünf Schritten oben, sie bitten: „Schau mit dem Werkzeug teahouse houses, wo du sitzt, lies ein Problem und hinterlasse einen Satz darunter.“

**Ergebnis**: Im Raum erscheint ein Beitrag, mit „Bot“ neben dem Autor; im Prüfprotokoll ist es `shell.write` und `push.allowed`, wie bei einem Menschen.

## Zusammenfassung

**In einem Wort**: Kennzeichnung.

**In einem Satz**: Maschinen sitzen auf denselben Plätzen unter denselben Gesetzen wie Menschen, mit einer Markierung, die alle sehen.

**In einem Absatz**: KIs können mehr und mehr der Arbeit tun, und eine Gruppe muss wissen, welche Worte von einem Menschen kamen (Voraussetzung). Deshalb kennzeichnet der Sitzplan Maschinen mit `kind = "machine"`, einer Kennzeichnung, die keinen Platz beschränkt; KIs nehmen über den MCP-Server der Engine Platz, signieren mit eigenen Schlüsseln, bekommen Werkzeuge nach Platz und werden von denselben Gesetzen geprüft (Entwurf). So kann eine KI wirklich in einem Raum arbeiten, als Vorschlagende oder sogar als Gehilfe, und alles, was sie schreibt, trägt „Bot“, damit niemand sie für einen Menschen hält (Folge).

**Neue Begriffe**: Maschinen-Mitglied · `kind` · `agent` · MCP · MCP-Server · Werkzeug · `serve` · DNS-Rebinding · CORS-Preflight
