# 第 7 章　门卫和领位员

上一章：[谁能碰哪个文件](06-rules.md) · 下一章：[验货](08-hook.md)

这是第三部的第一章。第三部讲 `relay/`：7 421 行 Rust，只依赖 `core/`。它不常驻，不监听端口，每次有人连接，sshd 运行它一次（第 3 章）。

一把茶屋从没见过的钥匙来敲门，会发生什么？

## 想清楚：五次敲门

我在测试 relay 上让王阿姨（梧桐里三号院的客人）和一把陌生钥匙各敲了几次门：

| 谁 | 要什么 | 领位员的回答 |
|---|---|---|
| 王阿姨 | 什么都不说（`ssh -T`） | 你的包厢：wutong 梧桐里三号院 客人 (guest) |
| 王阿姨 | 克隆 `nosuch`，不存在的包厢 | 包厢不存在，或者你在这里没有座位 |
| 王阿姨 | 克隆 `lab`，存在、但她没有座位 | 包厢不存在，或者你在这里没有座位 |
| 王阿姨 | 要一个 `bash` | 这里只提供 git 读写 |
| 陌生钥匙 | 任何事 | 只能兑换邀请 |

第二、三行的回答一字不差。这是故意的：一把钥匙问"有没有一间叫 lab 的包厢"，不该从回答里知道答案。审计日志里记着真正的原因，一行是 `no such house`，一行是 `not a member`，只有掌柜看得到。

## 两种接法

sshd 怎么知道一把钥匙该交给谁？有两种接法：

| | A：`AuthorizedKeysCommand`（默认） | B：`authorized_keys` 文件 |
|---|---|---|
| sshd 怎么查 | 每次连接都问 relay：`teahouse-relay authorized-keys --key <钥匙>` | 读一个文件 |
| 座位表变了 | 下一次连接就生效 | `post-receive` 钩子重写文件里 relay 管的那一段 |
| 陌生钥匙 | 得到一行 `redeem-shell`，能兑换邀请 | 文件里没有它，连门都进不来，**不能兑换邀请** |
| 要求 | relay 程序一路往上只有 root 能写 | 无 |

安装脚本和 Docker 都用 A。B 只在用不了 A 的时候用，例如在自己电脑上用普通用户起一个 sshd 做测试。

relay 回给 sshd 的那一行，对有座位的钥匙和陌生钥匙只差一个词：

```text
restrict,command="teahouse-relay --root <root> shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse
restrict,command="teahouse-relay --root <root> redeem-shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse-stranger
```

两行都是真打印出来的，中间截短了。

## 看一眼代码

**领位员不告诉你包厢存不存在：**

<!-- 摘自 relay/src/shell.rs -->
```rust
    let house = match root.house(&id) {
        Ok(h) => h,
        Err(_) => {
            audit::log(
                root,
                Entry::new("shell.denied")
                    .house(&id)
                    .key(&key.short())
                    .field("reason", "no such house"),
            );
            bail!("{NOT_FOUND}");
        }
    };
    let members = house.members()?;
    let Some(member) = members.by_key(&key) else {
        audit::log(
            root,
            Entry::new("shell.denied")
                .house(&id)
                .key(&key.short())
                .field("reason", "not a member"),
        );
        bail!("{NOT_FOUND}");
    };
```

**这段在做什么**：两种失败各记一行审计日志，理由不同；回给敲门的人的是同一句 `NOT_FOUND`。

**为什么这样写**：一间包厢叫什么、存不存在，本身就是信息。一个家族开了一间叫 `inheritance` 的包厢商量遗产，这件事不该让外人知道。把两种失败说成一句话，只多写了两次 `NOT_FOUND`，就堵上了一条打听的路。

**陌生钥匙只能说一个词：**

<!-- 摘自 relay/src/shell.rs -->
```rust
fn command(root: &Root, key: &PublicKey, words: Vec<String>, restricted: bool) -> Result<()> {
    let mut o = Opts { words };
    let verb = o.positional("command")?;
    if restricted && verb != "redeem" && verb != "invite-info" {
```

**这段在做什么**：`restricted` 就是 `redeem-shell`。在这个入口里，第一个词只能是 `redeem`（兑换）或 `invite-info`（看一眼邀请里替你写好的名字）。

**为什么这样写**：`redeem-shell` 和 `shell` 是同一段代码，只多了一个开关。陌生钥匙走的是整个茶屋对互联网敞开的唯一一扇门，所以这扇门后面能做的事越少越好。两件事都受同一个限速（第 9 章）。

**门卫本身也收紧了：** 第 2 章那段 sshd 配置后面还有几行。

<!-- 摘自 deploy/sshd/teahouse.conf -->
```text
    # Defence in depth; every key line also carries `restrict`.
    DisableForwarding yes
    PermitTTY no
    PermitUserRC no
    X11Forwarding no
    AllowAgentForwarding no
    AllowTcpForwarding no
    AcceptEnv GIT_PROTOCOL
```

**这段在做什么**：不许端口转发，不给终端，不运行用户自己的启动脚本，只接受 git 需要的一个环境变量。

**为什么这样写**：每一行钥匙前面已经有 `restrict`，这里又写一遍，叫纵深防御：两道里有一道写错了，另一道还挡着。`scripts/sshd-test.sh` 专门测过：把这些设置全部拿掉，只靠 `restrict`，转发照样被拒。

## 试一试

在一台装了茶屋的服务器上，用一个有座位的设备钥匙：

```sh
ssh -T teahouse@203.0.113.7
ssh teahouse@203.0.113.7
```

做对了的样子：第一条打印你坐在哪几间包厢里、坐什么位子。第二条（不带 `-T`）先打印一行 `PTY allocation request failed on channel 0`：这是因为 relay 从不给终端，这一行无害；后面的内容和第一条一样。然后在服务器上看 `/var/lib/teahouse/log/audit.log` 的最后两行，都是 `shell.info`。

开发者可以不用 sshd：`teahouse-relay --root <目录> local-ssh` 读一个文件夹里的公钥，代替 sshd 运行同一个强制命令，`scripts/demo.sh` 就是这样跑的。它不检查任何身份，**只能在自己电脑上用**。

## 小结

**一个词**：领位。

**一句话**：sshd 只验钥匙；领位员只看座位，看完就把自己换成 git。

**一段话**：sshd 能证明"这个人握着这把钥匙"，却不知道茶馆的座位（前提）。所以 sshd 每次都问 relay 要一行带强制命令的授权，有座位的钥匙进 `shell`，陌生钥匙进只能兑换邀请的 `redeem-shell`；领位员对"不存在"和"没座位"给同一个回答，然后把自己替换成 `git upload-pack` 或 `git receive-pack`（设计）。于是座位一变，下一次连接就按新的来；对互联网敞开的只有一个只认一个词的入口（意味着）。

**本章新词**：`AuthorizedKeysCommand` · `authorized_keys` · `restrict` · `shell` · `redeem-shell` · `SSH_ORIGINAL_COMMAND` · `local-ssh` · 纵深防御 defence in depth
