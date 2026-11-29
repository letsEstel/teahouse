# Anhang D　Glossar

[Vorwort](../../README.de.md) · Anhänge: [A Gesetze](a-laws.md) · [B Befehle](b-commands.md) · [C Prüfereignisse](c-audit.md) · D Glossar · [E Bekannte Probleme](e-known.md) · [F Entwurfsprotokoll](f-records.md)

Die ersten neun Zeilen folgen der Namenstabelle der Spezifikation (festgelegt am 08.11.2026), passend zur Oberfläche. Die letzte Spalte zeigt, wie Code und Dateien es schreiben.

| Deutsch | 中文 | English | Im Code |
|---|---|---|---|
| Teehaus (die Software) | 茶馆 | Teahouse | `teahouse-*` |
| Raum | 包厢 | room | **`house`** (`houses/<id>.git`, `--house`) |
| Haus | 茶屋 | house | relay |
| Betreiber | 掌柜 | keeper | wer ein Relay betreibt |
| Gastgeber | 东家 | host | `role = "host"` |
| Gehilfe | 伙计 | steward | `role = "steward"` |
| Gast | 客人 | guest | `role = "guest"` |
| Walnussgarten / Stand | 核桃园 / 茶摊子 | Walnut Garden / stall | `app/src/data/` |
| Yunxiang | 云翔 | Yunxiang | nicht gebaut: Verbindungen zwischen Räumen |
| Gesetz | 法则 | law | Anhang A |
| Sitzplan | 座位表 | seating chart | `.teahouse/members.toml` |
| Platz | 座位 | seat | `[[member]]` |
| Kennung | 编号 | member id | `id` |
| Problem | 问题 | problem | `problems/<Nummer>-*.md`, `Problem:` |
| Ergebnis | 成果 | result | `works/` |
| Beitrag | 留言 | post | `talk/` |
| Aushang | 公告 | notice | `board/` |
| Vorschlag | 提案 | proposal | `refs/proposals/<id>/<name>` |
| übernehmen / nicht übernehmen | 采纳 / 不采纳 | adopt / decline | `adopt` / `decline` |
| Einladung / Gründungseinladung | 邀请 / 开张邀请 | invitation / founding invitation | `TH-…@Adresse` |
| Kopplungscode | 配对码 | pairing code | `pair` |
| Geräteschlüssel | 设备钥匙 | device key | `device`, `[[device]]` |
| Maschinen-Mitglied | 机器成员 | machine member | `kind = "machine"` (früher `ai`) |
| Nachfolge | 继承 | succession | `adopt` des Relays, `Succession-From:` |
| Archiv | 档案 | archive | `archive` |
| Hostschlüssel | 主机钥匙 | host key | `known_hosts` |
| Engine | 引擎 | engine | `client/`, `teahouse-client` |
| Anhangslager | 附件库 | attachment store | `blobs/` |

## Drei leicht verwechselte Wörter

1. **house**: in der englischen Oberfläche das Haus (das Relay); im Code ein Raum.
2. **host**: im Sitzplan der Gastgeber; in ssh ein Server. Dieses Buch schreibt für Letzteres immer „Hostschlüssel“, nie „Host“ allein.
3. **adopt**: in der Engine einen Vorschlag übernehmen; im Relay die Nachfolge in einem Raum.

Das Deutsche wurde noch nicht von Muttersprachlern geprüft. Das alte DESIGN.md nannte den Gastgeber auf Deutsch Wirt; Spezifikation und Oberfläche sagen Gastgeber, und maßgeblich ist die Oberfläche.

## Spitznamen der Module

Einige Module haben Spitznamen. Ordner und Dateien behalten ihre schlichten Namen; Spitznamen erscheinen nur im ersten Kommentar eines Moduls, in der Dokumentation und in diesem Buch, nie in der Oberfläche.

| Spitzname | Modul | Kapitel |
|---|---|---|
| Xixia-Stele (西夏碑) | Übersetzung: `app/src/i18n/`, die Schlüsselprüfung `app/scripts/i18n-check.mjs` | 19 |
| Morgenglocke des Dayun-Tempels (大云晓钟) | Benachrichtigungen: `client/src/inbox.rs` | 15 |
| Pferd, auf eine fliegende Schwalbe tretend (马踏飞燕) | Netz: Synchronisieren, offline, Wiederverbinden (`client/src/sync.rs`, `transport.rs`, `app/src/api/autosync.ts`) | 14 |
| Yunxiang (云翔) | Verbindungen zwischen Räumen, viele Häuser an einer Straße (nicht gebaut) | — |
| Walnussgarten (核桃园) | Die Beispiele: `app/src/data/`, der Beispielmodus der App | 19 |
| Xiaobei-Straße (小北街) | Der siebte Stand im Walnussgarten: `app/src/data/xiaobei.ts` | 19 |
