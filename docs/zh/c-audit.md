# 附录 C　审计事件

[序](../../README.zh.md) · 附录：[A 法则](a-laws.md) · [B 命令](b-commands.md) · C 审计事件 · [D 术语表](d-glossary.md) · [E 已知问题](e-known.md) · [F 设计记录](f-records.md)

`/var/lib/teahouse/log/audit.log` 只追加，一行一个 JSON 对象（第 10 章）。每行都有 `ts`（UTC 时间）、`event` 和 `pid`，其余字段看事件。下表按 `relay/src/` 里实际写出的事件列出。

| 事件 | 什么时候 | 字段 |
|---|---|---|
| `shell.info` | 有人不带命令登录（`ssh -T`） | `key`、`houses` |
| `shell.read` | 克隆、拉取，放给 `git upload-pack` | `house`、`member`、`key`、`role` |
| `shell.write` | 推送，放给 `git receive-pack`，接着由钩子判 | `house`、`member`、`key`、`role` |
| `shell.denied` | 要的包厢不存在，或者这把钥匙在那里没有座位 | `house`、`key`、`reason` |
| `shell.refused` | 不是 git 请求：`bash`、`scp`、奇怪的路径……**要留意这一种** | `key`、`command`、`reason` |
| `push.allowed` | 钩子放行了每一个分支 | `house`、`member`、`key`、`role`、`refs` |
| `push.denied` | 钩子拒绝了整次推送，或者推送的人在这期间被撤了座位 | `house`、`member`、`key`、`role`、`refs`、`reasons` 或 `reason` |
| `push.applied` | `post-receive`：分支真的动了 | `house`、`refs` |
| `seats.changed` | 一次推送改了 `main` 上的座位表 | `house` |
| `keys.synced` | 重写了 `authorized_keys` 文件（接法 B） | `file`、`keys` |
| `house.opened` | 开张 | `house`、`member`（东家）、`commit` |
| `house.adopted` | 继承 | `house`、`member`（新东家）、`from`、`previous_host`、`commit` |
| `relay.init` | `init` | `binary` |
| `invite.created` | 东家生成了邀请 | `house`、`member`、`invite`（前四位）、`role`、`days` |
| `invite.redeemed` | 一张邀请让一把钥匙入座 | `house`、`member`（新的）、`key`、`invite` |
| `invite.failed` | 兑换失败：码不对、过期、满座、限速…… | `key`、`reason` |
| `invite.revoked` | 东家撤销了邀请 | `house`、`member`、`invite` |
| `pair.created` | 有座位的钥匙生成了配对码 | `key`、`pair`（前四位）、`minutes` |
| `pair.redeemed` | 配对码加了一台设备，每间包厢一行 | `house`、`member`、`key`（新设备）、`pair` |
| `device.removed` | 成员移除了自己的一台设备 | `house`、`member`、`key`（被移除的）、`device` |
| `member.renamed` | 改名 | `house`、`member`（改名的人）、`target`、`old` |
| `blob.put` | 上传了附件 | `house`、`member`、`blob`、`size` |
| `blob.purged` | 东家删除了附件 | `house`、`member`、`blob`、`existed` |

## 不在审计日志里的

sshd 在 relay 运行之前就挡掉的请求，只出现在 sshd 自己的日志里（`journalctl -u ssh`）：

| 尝试 | sshd 日志 |
|---|---|
| 一把哪里都没有座位的钥匙（只在 `authorized_keys` 文件接法下；接法 A 下它会进 `redeem-shell`，做别的就是 `shell.refused`） | `Failed publickey for teahouse from … ssh2: ED25519 SHA256:…` |
| `-L` / `-W` 端口转发 | `refused local port forward: originator …, target …` |
| `-R` 远程转发 | `LogLevel VERBOSE` 下什么也没有；客户端看到 `remote port forwarding failed` |

想在每次登录成功或失败时都看到钥匙指纹，把 sshd 的 `LogLevel` 设成 `VERBOSE`。
