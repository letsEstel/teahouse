# 第 9 章　邀请与配对

上一章：[验货](08-hook.md) · 下一章：[账本与仓库](10-store.md)

一个邀请码是 `TH-` 后面 16 个字符。要猜多久才能猜中？如果茶屋被人偷走了硬盘，偷的人能从里面拿到还没用掉的邀请码吗？

## 想清楚：李建国入座，又加了一台电脑

我在测试 relay 上做了这样一串事：

1. 东家陈立：`invite wutong --name 'Li Jianguo'`。relay 打印 `TH-JD9S-7JPY-E6DJ-MK6T`。
2. 李建国的新钥匙：`redeem TH-JD9S-7JPY-E6DJ-MK6T`。relay 打印 `house wutong` 和 `member li-jianguo`。
3. 同一把钥匙再兑换一次：邀请码无效（输错了、已撤销或已用过）。
4. 李建国：`pair --name 电脑`，得到配对码 `TH-QK80-AT8G-8F65-C529`。
5. 他电脑上的新钥匙：`redeem TH-QK80-…`，同样打印 `house wutong`、`member li-jianguo`。座位表变成 `version = 2`，多了一个 `[[device]]`，名字是"电脑"。
6. 用电脑那把钥匙移除"电脑"：不能移除正在用的这台设备。

邀请码和配对码长得一样，`redeem` 两种都收，relay 自己分得出来。不同的是：

| | 邀请码 | 配对码 |
|---|---|---|
| 谁生成 | 东家 | 已入座的任何一把钥匙，给自己用 |
| 有效期 | 1 到 30 天，默认 7 天 | 1 到 60 分钟，默认 10 分钟 |
| 兑换的结果 | 新的座位 | 已有座位的又一台设备，在这把钥匙坐着的**每一间**包厢里 |
| 次数 | 一次 | 一次 |

## 猜不中，也偷不走

邀请码是 80 位随机数，从操作系统的 `/dev/urandom` 读 10 个字节，用 Crockford Base32 写成 16 个字符（不用 I、L、O、U，免得和 1、0、V 看混）。

猜的人面对三道限制：每把钥匙每小时最多失败 5 次；所有人加起来每分钟最多 30 次；一间茶屋最多同时有 50 张没用掉的邀请。就算 50 张都开着、每分钟都试满 30 次，猜中一张平均也要 7.7 × 10¹⁴ 年。

偷硬盘也没用：茶屋只存邀请码的 SHA-256，不存邀请码本身。

<!-- 摘自 relay/src/invites.rs -->
```rust
pub(crate) fn code_hash(code: &str) -> String {
    teahouse_core::sha256::hex(format!("teahouse-invite:{code}").as_bytes())
```

**这段在做什么**：在邀请码前面加上 `teahouse-invite:`，再取 SHA-256。我实际生成的那张开张邀请 `TH-6G1B-T5QX-TJQ2-EB19`，在 relay 上存成文件 `a134886fcd5e….inv`；我自己算 `teahouse-invite:6G1BT5QXTJQ2EB19` 的 SHA-256，开头正是 `a134886fcd5ef2c0`。文件里只有前四位 `6G1B`、座位、创建和到期时间。

**为什么这样写**：兑换时，relay 把收到的码算一遍哈希，看有没有同名的文件。原文只在生成时打印一次。前缀 `teahouse-invite:` 让这个哈希只在这一处有意义，换个地方（比如附件）同样的输入算出的是另一个值。

## relay 代笔

入座不是一次推送：新人还没有座位，不能推。所以 relay 自己替他写这个提交：

```text
author 陈立 <chenli@teahouse>
committer Teahouse Relay <relay@teahouse>
gpgsig -----BEGIN SSH SIGNATURE-----

Li Jianguo 入座（邀请）

Problem: meta
Act: seat
Invite: JD9S
```

作者是东家：邀请是他发的。提交者是 Teahouse Relay，用 relay 自己的钥匙 `relay_signing_key` 签名。尾部写明这是一次入座、用的是哪张邀请的前四位。配对、改名也是这样代笔，尾部换成 `Device: add 电脑`、`Rename: …`。

代笔的提交和推送走同一套法则：

<!-- 摘自 relay/src/invites.rs -->
```rust
        let cx = Context {
            git: &house.git,
            pusher: members.host(),
            now: now(),
            blobs: &blobs,
            signers: None,
        };
        let problems = hook::check_update(
            &cx,
```

**这段在做什么**：把代笔的提交当成"东家推上来的"，交给第 8 章的 `check_update` 去查。`signers: None` 表示这个提交不按成员签名验，因为它是 relay 自己签的。

**为什么这样写**：relay 代笔的地方有好几处：邀请、配对、移除设备、改名。如果每处都自己写一遍检查，迟早有一处漏掉一条法则。全部交给同一个函数，法则只写一遍。

查完以后，用一次**比较并交换**把提交放上 `main`：只有当 `main` 还停在 relay 读座位表时的那个位置，才移动它。要是这期间有人推送了，就重新读座位表，从头再来，最多五次。

## 现在还不行的

- 成员的客户端还不验证 relay 代笔提交上的签名。
- 开张的那个提交、继承的那个提交，和上面不一样：作者和提交者都写成东家（或继承人），邮箱是 `<编号>@teahouse.invalid`，**没有签名**。法则第 13 条和旧的 RELAY.md 都说它们"由 relay 的钥匙签名"，这和代码不符：我在测试 relay 上开张、继承各做了一次，两个提交都没有签名。这一条要么改代码，要么改法则的措辞，附录 E 里记着。
- 第一次连接时对茶屋的盲信（第 14 章）。邀请码里只有地址，没有茶屋主机钥匙的指纹。

## 试一试

在服务器上，作为东家，在 App 里生成一张邀请，然后：

```sh
sudo ls /var/lib/teahouse/invites/wutong/
sudo cat /var/lib/teahouse/invites/wutong/*.inv
```

做对了的样子：文件名是 64 位十六进制，内容里能找到你邀请码的前四位，却找不到后面十二位。再用 Python 验一遍文件名：

```sh
python3 -c "import hashlib; print(hashlib.sha256(b'teahouse-invite:' + b'把邀请码去掉 TH- 和连字符').hexdigest())"
```

## 小结

**一个词**：代笔。

**一句话**：邀请码只存哈希；入座由 relay 代笔，按推送一样的法则查。

**一段话**：普通人不会、也不该去复制一串公钥（前提）。所以东家发一个 80 位的一次性邀请码，茶屋只存它的哈希，兑换时 relay 以东家的名义写一个入座提交，用自己的钥匙签名，交给和推送相同的检查，再用比较并交换放上 `main`；配对第二台设备是同一套机制（设计）。于是加人、加设备都只是一次粘贴，谁也猜不中、偷不走邀请码；而每一次入座都在历史里留下作者、代笔人和邀请的前四位（意味着）。

**本章新词**：邀请码 invitation code · 配对码 pairing code · Crockford Base32 · 限速 rate limit · 代笔 relay-written commit · `relay_signing_key` · 比较并交换 compare-and-swap · `Act: seat`
