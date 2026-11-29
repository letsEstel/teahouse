# 附录 B　命令

[序](../../README.zh.md) · 附录：[A 法则](a-laws.md) · B 命令 · [C 审计事件](c-audit.md) · [D 术语表](d-glossary.md) · [E 已知问题](e-known.md) · [F 设计记录](f-records.md)

以代码为准：relay 的命令见 `teahouse-relay` 不带参数时打印的用法（`relay/src/main.rs`），引擎的命令见 `client/src/lib.rs` 的 `call`，返回的 JSON 字段见 `client/src/model.rs` 和 `app/src/api/types.ts`。

## relay：掌柜在服务器上用

都以 `sudo -u teahouse teahouse-relay --root /var/lib/teahouse` 开头。

| 命令 | 做什么 |
|---|---|
| `init [--binary PATH] [--authorized-keys FILE]` | 建立或修复数据目录和钩子；换了程序位置以后再跑一次 |
| `found <编号> --name 名字 [--signboard 招牌] [--days 1-30] [--address 主机[:端口]] [--kind machine [--agent A]]` | 生成开张邀请，谁兑换谁是东家（第 2 章） |
| `open <编号> --name 名字 --host-id 编号 --host-name 名字 --host-key 公钥\|@文件 [--signboard 招牌]` | 已经有东家的公钥时，直接开张 |
| `adopt <编号> --from 目录 --key 公钥\|@文件 [--rev REV]` | 继承：用伙计的副本重开（第 11 章） |
| `list` | 列出全部包厢 |
| `members <编号>` | 一间包厢的座位 |
| `check [<编号>]` | 检查仓库、座位表和配置（每天自动跑一次） |
| `authorized-keys [--key BASE64]` | 给 sshd 打印授权行（第 7 章接法 A） |
| `sync-keys --file 文件` | 重写 `authorized_keys` 文件里 relay 管的那一段（接法 B） |
| `version` | 版本 |

sshd 和 git 调用的：`shell <钥匙>`、`redeem-shell <钥匙>`、`hook pre-receive|post-receive`。只在开发时用的：`local-ssh <用户@主机> <命令>`，不检查任何身份。

## relay：成员通过 ssh 用

引擎替你调用这些命令；用普通 ssh 也可以：`ssh -T teahouse@<茶屋> <命令>`。参数里单引号表示引用（`--name '王阿姨'`），别的什么都不展开。

| 命令 | 谁 | 做什么 |
|---|---|---|
| （不带命令） | 有座位的钥匙 | 打印你坐在哪几间包厢 |
| `blob-has <编号> <sha256>` | 有座位 | 有没有这个附件 |
| `blob-put <编号> <sha256> <大小>` | 有座位 | 上传附件，边收边核对哈希；每个最大 100 MiB，每间包厢默认共 2 GiB |
| `blob-get <编号> <sha256>` | 有座位 | 下载附件 |
| `blob-purge <编号> <sha256>` | 东家 | 彻底删除附件 |
| `invite <编号> [--role guest\|steward] [--name 名字] [--days 1-30] [--kind machine [--agent A]]` | 东家 | 生成邀请码 |
| `uninvite <编号> <前四位>` | 东家 | 撤销邀请 |
| `redeem <码> [--name 名字] [--agent A]` | 任何钥匙，包括陌生的 | 兑换邀请码或配对码 |
| `invite-info <码>` | 任何钥匙 | 看邀请里替你写好的名字；不消耗邀请，猜错计入限速 |
| `rename <编号> --name 名字 [--member 成员]` | 本人；改别人的：东家 | 改名，编号不变 |
| `pair [--name 设备名] [--minutes 1-60]` | 有座位 | 生成配对码 |
| `unpair <编号> <设备名或 SHA256:指纹>` | 本人 | 移除自己的另一台设备 |

## 引擎

`teahouse-client [--root 目录] call <命令> '<JSON>'`；界面用 `invoke`，开发时用 `POST http://127.0.0.1:7377/v1/<命令>`，三者一字不差（第 17 章）。

| 类 | 命令 |
|---|---|
| 读（只读本地，不联网） | `houses` `house` `problem` `archive` `file` `blob` `inbox` `drafts` `devices` `export` |
| 同步 | `sync` `join` |
| 写：内容 | `note` `openProblem` `updateProblem` `addWork` `updateWork` `postNotice` `updateNotice` `propose` `withdraw` |
| 写：管理（伙计） | `setStatus` `removeNote` `adopt` `decline` |
| 写：管理（东家） | `seat` `invite` `purgeBlob` |
| 座位和设备 | `redeem` `inviteInfo` `rename` `pair` `unpair` |
| 其他 | `markSeen` `discardDraft` `acceptHistory` `keepHistory`（茶屋上的历史被改过时，第 14 章） |

客人调用内容类的写命令，自动变成提案，返回 `becameProposal: true`；管理类命令从不转换，别人调用一律 `forbidden`。

错误的 `code` 是这几种之一：`not_found` `not_a_member` `forbidden` `invalid` `conflict` `offline` `relay_refused` `too_large` `history_changed` `internal`。

引擎的其他子命令：`key`（打印本机公钥）、`serve`（开发用 HTTP）、`mcp`（第 16 章）、`watch`（第 15 章）、`dev-seed`（第 19 章）。

## 不装安装脚本，手动部署

```sh
# 1. 程序归 root 所有（sshd 对 AuthorizedKeysCommand 的要求）
cargo build --release
sudo install -d -m 0755 /usr/lib/teahouse && sudo install -o root -g root -m 0755 target/release/teahouse-relay /usr/lib/teahouse/ && sudo ln -sf /usr/lib/teahouse/teahouse-relay /usr/local/bin/

# 2. 没有特权的系统用户和数据目录
sudo useradd --system --home-dir /var/lib/teahouse --create-home --shell /bin/sh teahouse
sudo -u teahouse teahouse-relay --root /var/lib/teahouse init --binary /usr/lib/teahouse/teahouse-relay

# 3. sshd：每次连接实时查座位表
sudo install -m 0644 deploy/sshd/teahouse.conf /etc/ssh/sshd_config.d/teahouse.conf
sudo sshd -t && sudo systemctl reload ssh

# 4. 每日检查
sudo install -m 0644 deploy/systemd/teahouse-check.{service,timer} /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now teahouse-check.timer
```

relay 用 `ssh-keygen` 验签名，服务器上要有它（OpenSSH 客户端自带）。

## 用普通 git 当成员

```sh
git clone teahouse@relay.example.org:wutong && cd wutong
git config user.email <编号>@teahouse
git config gpg.format ssh && git config user.signingkey ~/.ssh/id_ed25519
git config commit.gpgsign true
```

每个提交都要签名，提交说明里要有一行 `Problem:`。用 `ssh -T`：relay 从不给终端，不带 `-T` 会先打印一行无害的 `PTY allocation request failed`。

## 测试

| 命令 | 测什么 |
|---|---|
| `cargo test` | 单元测试；`relay/tests/e2e.rs` 用真的 git 测每一条法则和攻击 |
| `./scripts/demo.sh` | 走一遍：开张、入座、提案、被拒、继承 |
| `./scripts/sshd-test.sh [A\|B]` | 在真的 OpenSSH 后面测两种接法、转发、审计、引擎，不需要 root，约 15 秒 |
| `./scripts/deploy-test.sh` | 在全新的 Ubuntu 上真跑 `install.sh` 和 Docker |
| `python3 scripts/check-book.py` | 本书摘录的代码还在原处 |
| `cd app && npm run check` | 翻译键齐全，类型检查 |
