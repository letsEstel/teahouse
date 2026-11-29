# 第 2 章　开一间包厢

上一章：[三种座位](01-seats.md) · 下一章：[一条留言的一生](03-a-post.md)

开一间包厢，要有一台服务器。一台最便宜的服务器，几条命令就够吗？

够。这一章从租服务器写到提出第一个问题，一共四条命令、三次粘贴。

## 想清楚：陈立的一个下午

陈立要为梧桐里三号院开一间包厢。他要分清楚两件事：

- **茶屋**是一台运行着 relay 的服务器。一间茶屋里可以开很多间包厢。运行茶屋的人叫**掌柜**。
- **包厢**是一群人办一件事的地方。东家是包厢里拿主意的人，不一定是掌柜；掌柜也不因为开着茶屋，就管得了包厢里的事。

陈立既当掌柜，又当东家。他的下午是这样过的：

| 步骤 | 在哪里 | 做什么 | 得到什么 |
|---|---|---|---|
| 1 | 网上 | 租一台 Linux 服务器 | 一个公网地址，例如 `203.0.113.7` |
| 2 | 自己电脑 | 把 relay 传上去，运行安装脚本 | 一行开张邀请 |
| 3 | 茶馆 App | 选"加入一间包厢"，贴进开张邀请 | 他成了东家 |
| 4 | 茶馆 App | "邀请人入座"，把邀请发到院里的群 | 周小满、王阿姨……依次入座 |
| 5 | 茶馆 App | "提出问题"：小区停车位不好找 | 问题 0001，所有人都看得到 |

从第 3 步起，他再也没碰过服务器。

## 第 1 步：服务器

要求：Debian 12 或 Ubuntu 22.04 以上，有公网地址，能用 root 或 `sudo` 账号 ssh 登录。最便宜的一档就够：1 核、2 GB 内存、20 GB 硬盘，Hetzner、Netcup 这类服务商每月几欧元。

只想自己先试试，不用服务器，见本章"试一试"。

## 第 2 步：安装

在自己电脑上下载 [teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz)，然后：

```sh
scp teahouse-relay-linux-x86_64.tar.gz root@203.0.113.7:
ssh root@203.0.113.7
tar xzf teahouse-relay-linux-x86_64.tar.gz && cd teahouse-relay
sh deploy/install.sh --binary ./teahouse-relay --found wutong --name "梧桐里三号院"
```

`wutong` 是包厢的编号，只能用小写字母、数字和 `-`，会出现在地址里。`--name` 是给人看的名字，可以写中文。

安装脚本分七步，每一步打印一行。最后是这样：

```text
茶馆 Relay 装好了 · The relay is ready.
  地址 · address:  teahouse@203.0.113.7
  检查 · check:    sudo -u teahouse /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse check
  日志 · audit:    /var/lib/teahouse/log/audit.log

开张邀请 · Founding invitation（一次性，7 天内有效 · one-time, valid 7 days）
  把下面这一整行发给要当东家的人，让他在客户端里粘贴：
  Send this whole line to the person who will be the host; they paste it into the client:

    TH-6G1B-T5QX-TJQ2-EB19@203.0.113.7
```

最后一行就是开张邀请。`TH-` 后面是一次性的邀请码，`@` 后面是茶屋的地址。这一行是我在一台测试用的 relay 上实际生成的；你的会不一样。

只要这张邀请还没人兑换，包厢就还不存在。发错了人，或者过了七天，再生成一张：

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse found wutong --name "梧桐里三号院" --address 203.0.113.7
```

### 安装脚本动了服务器上的什么

| 动了 | 没动 |
|---|---|
| 装上 OpenSSH、git、ssh-keygen（缺哪个装哪个） | 别的用户 |
| 把 relay 放进 `/usr/lib/teahouse/`，从上到下只有 root 能写 | `Match User teahouse` 以外的 sshd 设置 |
| 建一个没有特权的系统用户 `teahouse`，数据都在 `/var/lib/teahouse` | sshd 已经在用的端口以外的端口 |
| 给 sshd 加一段配置，只对 `teahouse` 这个用户生效，然后重载 sshd | |
| 开启每天一次的完整性检查 | |

再运行一次是安全的。升级时换上新的 `teahouse-relay`，把同一条命令再跑一遍。

服务器上的 ssh 已经被别的用途占了，或者你更习惯 Docker：

```sh
docker build -f deploy/docker/Dockerfile -t teahouse-relay .
docker run -d --name teahouse -p 22:22 -v teahouse:/var/lib/teahouse --restart unless-stopped teahouse-relay
```

22 端口已被占用时改成 `-p 2222:22`，地址就变成 `teahouse@203.0.113.7:2222`。全部数据都在 `teahouse` 这个卷里。

## 第 3 步：成为东家

在茶馆 App 里点"加入一间包厢"，把开张邀请整行贴进去（整段聊天消息贴进去也行，App 自己认得出邀请码），写上名字，点"入座"。

这一刻发生了三件事：

1. App 第一次打开时，已经在这台设备上生成了一把**设备钥匙**。它从不离开这台设备，也不需要你看见它。
2. 兑换邀请时，App 把这把钥匙的公开那一半交给茶屋。
3. 茶屋创建包厢 `wutong`，把这把钥匙写进座位表的东家位子。

没有账号，没有密码。"你是谁"就是"你手里有哪把钥匙"。第 5 章讲为什么这样做。

座位表里每个人有一个编号。编号取名字里的英文字母和数字：`Wang Li` 变成 `wang-li`；名字里没有英文字母，就依次编成 `m1`、`m2`……我实际兑换时写的名字是"陈立"，得到的编号就是 `m1`。编号以后不变，名字随时可以改。

## 第 4 步：邀请人入座

东家在 App 里点"邀请人入座"，选"坐什么位子"（客人，或者伙计：一间包厢最多一个伙计）和有效期（1 到 30 天，默认 7 天），名字可以替对方先写一个。点"生成邀请"，再点"复制邀请"，得到这样一段话：

```text
邀请你坐进包厢「梧桐里三号院」。打开茶馆，选"加入一间包厢"，把这段话整段贴进去：TH-…@203.0.113.7
```

发到院里的群，或者单独发给某个人。对方贴进 App、写上名字、点"入座"，就坐进来了。

- 一个邀请只能用一次。
- 名字归本人：东家替对方写的名字只是预填，对方入座时可以改。
- 邀请码一共 80 位随机数。茶屋对兑换限速：所有人加起来每分钟最多试 30 次，同一把钥匙每小时最多失败 5 次。按每分钟 30 次算，猜中一张邀请平均要 3.8 × 10¹⁶ 年。

## 第 5 步：第一个问题

东家（或伙计）在"问题"里点"提出问题"，写标题和正文，点"提出问题，写进包厢"。

正文写清楚三件事最好用：现状、目标、约束。梧桐里的 0001 是这样写的：

> **现状** 院内共 42 个车位，登记住户车辆 57 辆。晚高峰（19:00 以后）车位全满，其中约 8 个被外来车辆长期占用。
> **目标** 年底前让每户至少有一个可预期的停车位置；外来车辆占位降到 2 个以下。
> **约束** 不新增地面硬化；物业不额外收费；方案需要业委会表决通过。

从此，包厢里的每一笔都要面向一个问题：这份方案是为 0001 写的，这条留言是在 0001 下面说的。客人想提新问题，点"提议一个问题"，交给东家采纳。

## 看一眼代码

安装脚本给 sshd 加的那段配置，就是下面这个文件。sshd 是服务器上负责接 ssh 连接、核对钥匙的程序，第 3 章从头讲。

<!-- 摘自 deploy/sshd/teahouse.conf -->
```text
Match User teahouse
    AuthenticationMethods publickey
    PubkeyAuthentication yes
    PasswordAuthentication no
    KbdInteractiveAuthentication no
    PubkeyAcceptedAlgorithms ssh-ed25519
    AuthorizedKeysFile none
    AuthorizedKeysCommand /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse authorized-keys --key %k
```

**这段在做什么**：第一行把后面所有设置圈在 `teahouse` 这一个用户身上。然后：只认钥匙，不认密码；钥匙只收 ed25519 这一种；去哪里查一把钥匙认不认识，不查文件，而是每次问 relay。

**为什么这样写**：掌柜自己登录服务器用的 root 账号，设置一个字都不变，装茶馆不会把掌柜锁在门外。钥匙"每次问 relay"，所以座位表一变，下一次连接就按新的座位表来；没有一份会过时的钥匙清单。

安装脚本里还有一处检查，值得一看：

<!-- 摘自 deploy/install.sh -->
```sh
  [ "$1" = 0 ] || die "$d 不属于 root · not owned by root (sshd will refuse it)"
  case "$2" in *[2367]?|*?[2367]) die "$d 可被他人写入（权限 $2）· writable by group/others (sshd will refuse it)" ;; esac
```

**这段在做什么**：从 relay 程序所在的目录一路往上，逐级检查：属于 root 吗？别人能写吗？有一级不合格，安装就停下。

**为什么这样写**：sshd 每次有人连接都要运行 relay。要是别人能替换这个程序，他就能决定谁进门。所以 sshd 自己就拒绝运行"路上有别人能写的目录"的程序，只在日志里留一行，然后拒绝所有钥匙。安装脚本在动 sshd 之前先查一遍，把一个半夜才会发现的故障，变成安装时的一行错误。

## 试一试

**在自己电脑上（Linux 或 WSL）**，从仓库根目录运行：

```sh
scripts/dev-stack.sh
```

它在本机起一个 relay，种好六间示例包厢，再打开界面。手机连不到你电脑上的 WSL；要和手机或别人一起用，还是要上面那台服务器。

**在真的服务器上**，装好以后运行：

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse list
sudo -u teahouse teahouse-relay --root /var/lib/teahouse check
```

做对了的样子：兑换开张邀请以后，`list` 列出 `wutong`；`check` 打印一行 `ok`、包厢编号、座位数和东家的编号。再用第二台设备兑换一张客人邀请，在上面能看到你提出的问题 0001。

## 日常

| 做什么 | 怎么做 |
|---|---|
| 看开着哪些包厢 | `sudo -u teahouse teahouse-relay list` |
| 健康检查 | `sudo -u teahouse teahouse-relay check`（每天也会自动跑一次） |
| 谁做了什么 | `/var/lib/teahouse/log/audit.log`，一行一件事 |
| 登录被拒、转发尝试 | `journalctl -u ssh` |
| 备份 | 整个 `/var/lib/teahouse`。每个成员手里也都有完整副本 |
| 升级 | 换上新的 `teahouse-relay`，再运行一次 `install.sh` |
| 再开一间包厢 | 上面的 `found` 命令，换一个编号 |

## 每个成员要先知道的五件事

1. **在有第二台设备之前，不要卸载茶馆 App。** 设备钥匙存在 App 的数据里，卸载会把它一起删掉，这台设备从此不再是你。更新时直接覆盖安装。
2. **手机和电脑可以坐同一个座位。** 在已经入座的设备上打开"我的设备"，点"添加一台设备"，得到一个配对码；10 分钟内在新设备上选"加入一间包厢"贴进去。你坐的每一间包厢都会一起加进去。每人最多 5 台设备。
3. **丢了一台设备**，在另一台设备的"我的设备"里把它移除。它从此进不了你坐的任何一间包厢，用它签的新提交也不再被收下。所有设备都丢了，请东家重新邀请你。
4. **被移出座位以后**，屏幕上显示"已离座"。本机的副本还在，可以看，也可以整间带走，但不能再写。
5. **数据是你们的。** 在"档案"里点"带走整间包厢"，导出全部历史和附件。

## 现在还不行的

- 内容不加密。掌柜能读到茶屋里每一间包厢的全部内容，所以茶屋要交给成员信任的人。
- 兑换邀请时，设备第一次见到茶屋，记下它的"门牌"（主机钥匙）。这一次是盲信的：要是恰好在这一刻有人冒充茶屋，设备会记下假的门牌。第 14 章讲细节和改进的方向。
- 托管（别人替你开茶屋，你只订包厢）还没有。

## 小结

**一个词**：开张。

**一句话**：一条安装命令开出茶屋，一行开张邀请生出包厢和它的东家。

**一段话**：普通人不会也不该去管服务器（前提）。所以服务器上的事压缩成一条可以反复运行的安装命令；之后的一切，入座、邀请、提问题，都在 App 里用粘贴完成，身份是设备自动生成的钥匙（设计）。于是开一间包厢的门槛只剩下租一台服务器；而掌柜和东家可以是两个人，开茶屋的人不因此管得了包厢（意味着）。

**本章新词**：茶屋 house（relay）· 掌柜 keeper · 开张邀请 founding invitation · 邀请 invitation · 设备钥匙 device key · 编号 member id · sshd · ed25519
