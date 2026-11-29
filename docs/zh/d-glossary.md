# 附录 D　术语表

[序](../../README.zh.md) · 附录：[A 法则](a-laws.md) · [B 命令](b-commands.md) · [C 审计事件](c-audit.md) · D 术语表 · [E 已知问题](e-known.md) · [F 设计记录](f-records.md)

前九行按说明书第一节的名字表（2026-11-08 定），和界面一致。最后一列是代码和文件里的写法。

| 中 | English | Deutsch | 代码里 |
|---|---|---|---|
| 茶馆（整个软件） | Teahouse | Teehaus | `teahouse-*` |
| 包厢 | room | Raum | **`house`**（`houses/<编号>.git`、`--house`） |
| 茶屋 | house | Haus | relay |
| 掌柜 | keeper | Betreiber | 运行 relay 的人 |
| 东家 | host | Gastgeber | `role = "host"` |
| 伙计 | steward | Gehilfe | `role = "steward"` |
| 客人 | guest | Gast | `role = "guest"` |
| 核桃园 / 茶摊子 | Walnut Garden / stall | Walnussgarten / Stand | `app/src/data/` |
| 云翔 | Yunxiang | Yunxiang | 还没做：包厢之间的链接 |
| 法则 | law | Gesetz | 附录 A |
| 座位表 | seating chart | Sitzplan | `.teahouse/members.toml` |
| 座位 | seat | Platz | `[[member]]` |
| 编号 | member id | Kennung | `id` |
| 问题 | problem | Problem | `problems/<编号>-*.md`、`Problem:` |
| 成果 | result | Ergebnis | `works/` |
| 留言 | post | Beitrag | `talk/` |
| 公告 | notice | Aushang | `board/` |
| 提案 | proposal | Vorschlag | `refs/proposals/<编号>/<名字>` |
| 采纳 / 不采纳 | adopt / decline | annehmen / ablehnen | `adopt` / `decline` |
| 邀请 / 开张邀请 | invitation / founding invitation | Einladung / Gründungseinladung | `TH-…@地址` |
| 配对码 | pairing code | Kopplungscode | `pair` |
| 设备钥匙 | device key | Geräteschlüssel | `device`、`[[device]]` |
| 机器成员 | machine member | Maschine | `kind = "machine"`（旧 `ai`） |
| 继承 | succession | Nachfolge | relay 的 `adopt`、`Succession-From:` |
| 档案 | archive | Archiv | `archive` |
| 主机钥匙 | host key | Host-Schlüssel | `known_hosts` |
| 引擎 | engine | Engine | `client/`、`teahouse-client` |
| 附件库 | attachment store | Anhangspeicher | `blobs/` |

## 三个容易混的词

1. **house**：英文界面里是茶屋，代码里是包厢。
2. **host**：座位表里是东家，ssh 里是主机。本书说主机时一律写"主机钥匙 host key"。
3. **adopt**：引擎里是采纳提案，relay 里是继承包厢。

德文没有母语者审过。旧的 DESIGN.md 把东家的德文写成 Wirt；说明书和界面写的是 Gastgeber，以界面为准。

## 模块的外号

几个模块有外号。目录和文件名照旧，外号只写在模块开头的注释、文档和这本书里，界面上不出现。

| 外号 | 模块 | 章 |
|---|---|---|
| 西夏碑 | 翻译：`app/src/i18n/`，键检查 `app/scripts/i18n-check.mjs` | 19 |
| 大云晓钟 | 通知：`client/src/inbox.rs` | 15 |
| 马踏飞燕 | 网络：同步、断网、重连（`client/src/sync.rs`、`transport.rs`，`app/src/api/autosync.ts`） | 14 |
| 云翔 | 包厢之间的链接，很多茶屋连成一条街（还没做） | — |
| 核桃园 | 示例：`app/src/data/`，App 里的示例模式 | 19 |
| 小北街 | 核桃园里的第七个茶摊子：`app/src/data/xiaobei.ts` | 19 |
