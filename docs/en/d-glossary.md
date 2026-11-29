# Appendix D　Glossary

[Preface](../../README.md) · Appendices: [A Laws](a-laws.md) · [B Commands](b-commands.md) · [C Audit events](c-audit.md) · D Glossary · [E Known issues](e-known.md) · [F Design record](f-records.md)

The first nine rows follow the name table of the specification (settled on 2026-11-08), matching the interface. The last column is how code and files spell it.

| English | 中文 | Deutsch | In code |
|---|---|---|---|
| Teahouse (the software) | 茶馆 | Teehaus | `teahouse-*` |
| room | 包厢 | Raum | **`house`** (`houses/<id>.git`, `--house`) |
| house | 茶屋 | Haus | relay |
| keeper | 掌柜 | Betreiber | whoever runs a relay |
| host | 东家 | Gastgeber | `role = "host"` |
| steward | 伙计 | Gehilfe | `role = "steward"` |
| guest | 客人 | Gast | `role = "guest"` |
| Walnut Garden / stall | 核桃园 / 茶摊子 | Walnussgarten / Stand | `app/src/data/` |
| Yunxiang | 云翔 | Yunxiang | not built: links between rooms |
| law | 法则 | Gesetz | appendix A |
| seating chart | 座位表 | Sitzplan | `.teahouse/members.toml` |
| seat | 座位 | Platz | `[[member]]` |
| member id | 编号 | Kennung | `id` |
| problem | 问题 | Problem | `problems/<number>-*.md`, `Problem:` |
| result | 成果 | Ergebnis | `works/` |
| post | 留言 | Beitrag | `talk/` |
| notice | 公告 | Aushang | `board/` |
| proposal | 提案 | Vorschlag | `refs/proposals/<id>/<name>` |
| adopt / decline | 采纳 / 不采纳 | annehmen / ablehnen | `adopt` / `decline` |
| invitation / founding invitation | 邀请 / 开张邀请 | Einladung / Gründungseinladung | `TH-…@address` |
| pairing code | 配对码 | Kopplungscode | `pair` |
| device key | 设备钥匙 | Geräteschlüssel | `device`, `[[device]]` |
| machine member | 机器成员 | Maschine | `kind = "machine"` (formerly `ai`) |
| succession | 继承 | Nachfolge | the relay's `adopt`, `Succession-From:` |
| archive | 档案 | Archiv | `archive` |
| host key | 主机钥匙 | Host-Schlüssel | `known_hosts` |
| engine | 引擎 | Engine | `client/`, `teahouse-client` |
| attachment store | 附件库 | Anhangspeicher | `blobs/` |

## Three words easily confused

1. **house**: in the English interface the house (the relay); in the code, a room.
2. **host**: in the seating chart the host; in ssh, a server. This book always writes "host key" for the latter, never "host" alone.
3. **adopt**: in the engine, adopting a proposal; in the relay, succession to a room.

The German has not been reviewed by a native speaker. The old DESIGN.md gave the host's German name as Wirt; the specification and the interface say Gastgeber, and the interface is authoritative.

## Module nicknames

A few modules have nicknames. Folders and files keep their plain names; nicknames appear only in a module's first comment, in documentation and in this book, never in the interface.

| Nickname | Module | Chapter |
|---|---|---|
| Xixia Stele (西夏碑) | Translation: `app/src/i18n/`, the key check `app/scripts/i18n-check.mjs` | 19 |
| Dayun Dawn Bell (大云晓钟) | Notifications: `client/src/inbox.rs` | 15 |
| Horse Treading on a Flying Swallow (马踏飞燕) | Networking: sync, offline, reconnecting (`client/src/sync.rs`, `transport.rs`, `app/src/api/autosync.ts`) | 14 |
| Yunxiang (云翔) | Links between rooms, many houses along one street (not built) | — |
| Walnut Garden (核桃园) | The examples: `app/src/data/`, the app's example mode | 19 |
| Xiaobei Street (小北街) | The seventh stall in the Walnut Garden: `app/src/data/xiaobei.ts` | 19 |
