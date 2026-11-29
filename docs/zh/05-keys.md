# 第 5 章　钥匙与指纹

上一章：[座位表](04-chart.md) · 下一章：[谁能碰哪个文件](06-rules.md)

茶馆没有账号，也没有密码。那么茶屋怎么知道，推送这条留言的是王阿姨，而不是一个捡到她邀请码的人？

## 想清楚：王阿姨的手机里多了一个文件

王阿姨第一次打开茶馆 App，App 在手机里生成了两个文件：

| 文件 | 是什么 | 谁能看到 |
|---|---|---|
| `device` | 私钥：一个 ed25519 私钥，几百字节 | 只有这台手机。权限 0600，只有 App 自己能读 |
| `device.pub` | 公钥：一行 `ssh-ed25519 AAAA… teahouse-device`，89 个字节 | 谁都可以看。兑换邀请时交给茶屋，写进座位表 |

这对钥匙有一个性质：用私钥签过名的东西，任何人拿公钥都能验证"这确实是那把私钥签的"，却没法从公钥推出私钥。

同一把钥匙在茶馆里做三件事：

1. **进门**：sshd 出一道题，她的手机用私钥答（第 3 章）。
2. **签字**：她的每一个提交都用私钥签名，签名存在提交里，跟着历史走到每个人的设备上。
3. **对号**：座位表里写的是她的公钥。"王阿姨"这三个字只是显示用的名字，真正代表她的是这把公钥。

所以捡到邀请码的人，只能抢先用它坐进一个空座位；王阿姨已经坐下以后，邀请码就作废了，那个人也冒充不了她，因为他没有她手机里的那个 `device` 文件。

## 只收一种钥匙

ssh 支持好几种钥匙：RSA、ECDSA、ed25519……茶馆只收 ed25519。

| | ed25519 |
|---|---|
| 公钥 | 32 字节 |
| 可选的参数 | 没有。RSA 要选长度，ECDSA 要选曲线；ed25519 没有可以选错的地方 |
| 签名 | 同一段内容、同一把钥匙，签出来永远一样，不依赖签名时的随机数 |

只收一种，座位表里每把钥匙都长得一样，"两个人共用一把钥匙"这种检查（第 4 章规则 5）才简单可靠。

## 看一眼代码

公钥是怎么被收下的：

<!-- 摘自 core/src/key.rs -->
```rust
        let point = r.string().ok_or_else(|| KeyError("truncated key".into()))?;
        if point.len() != 32 {
            return Err(KeyError("ed25519 key must be 32 bytes".into()));
        }
        if !r.buf.is_empty() {
            return Err(KeyError("trailing bytes in key".into()));
        }
        Ok(PublicKey {
            blob_b64: base64_encode(&blob),
        })
```

**这段在做什么**：把 base64 解开，按 ssh 的格式逐段读：算法名必须是 `ssh-ed25519`，钥匙本体必须正好 32 字节，后面不许再有多余的字节。然后**重新**编码一遍再存下来。

**为什么这样写**：最后一步看起来多余：既然读进来的就是 base64，为什么不原样存？因为 base64 有不止一种写法能解出同样的字节。原样存，同一把钥匙换一种写法，就可能在座位表里算成两个人。重新编码以后，同一把钥匙只有一种写法。

指纹是怎么算的：

<!-- 摘自 core/src/key.rs -->
```rust
    pub fn fingerprint(&self) -> String {
        let blob = base64_decode(&self.blob_b64).expect("checked when parsed");
        let mut h = crate::sha256::Sha256::new();
        h.update(&blob);
        format!(
            "SHA256:{}",
            base64_encode(&h.finish()).trim_end_matches('=')
        )
    }
```

**这段在做什么**：把钥匙的字节做一次 SHA-256，写成 `SHA256:` 加 43 个字符。这就是钥匙的**指纹**：一把钥匙一个指纹，人可以拿来对照。

**为什么这样写**：格式和 OpenSSH 的 `ssh-keygen -lf` 一模一样。`core/` 的测试里有一把钥匙，代码算出来是 `SHA256:lx++ohV9/CHGh8+UuFCkhf2AfD+Idhh+D2W/lmuw2N8`；我用真的 `ssh-keygen -lf` 算同一把钥匙，打印的也是这一串。这样在"我的设备"里移除一台设备时，可以拿指纹和别的工具对照，不用相信茶馆自己说的。

这里用到的 SHA-256 是 `core/src/sha256.rs` 里 179 行自己写的，没用第三方库。它在茶馆里还做两件事：给附件起名字（`blob: sha256:…`，第 10 章），以及只存邀请码的哈希、不存邀请码本身（第 9 章）。

审计日志和 `teahouse-relay members` 里显示的 `ed25519:…vAlA9/AoLdti` 是另一回事：那只是钥匙的最后 12 个字符，方便人在日志里认出是谁，**不能**拿来做安全上的对照。代码注释里写明了这一点。

钥匙在设备上是怎么生成的（这一段在引擎 `client/` 里）：

<!-- 摘自 client/src/identity.rs -->
```rust
        std::fs::create_dir_all(root)?;
        let key =
            PrivateKey::random(&mut ssh_key::rand_core::OsRng, Algorithm::Ed25519).map_err(io)?;
        let pem = key.to_openssh(LineEnding::LF).map_err(io)?;
        write_private(&path, pem.as_bytes())?;
```

**这段在做什么**：用操作系统的随机数生成一把 ed25519 私钥，按 OpenSSH 的格式写进 `device`。

**为什么这样写**：私钥用 OpenSSH 自己的格式存，所以必要时 `ssh` 和 `git` 都能直接用它：用普通的 git 也能当茶馆的成员（附录 B）。

## 试一试

有一台装了 OpenSSH 的电脑：

```sh
ssh-keygen -t ed25519 -N '' -f /tmp/me
ssh-keygen -lf /tmp/me.pub
```

第一条生成一对钥匙，第二条打印公钥的指纹。

做对了的样子：`/tmp/me.pub` 是一行，以 `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5` 开头。这一串在每把 ed25519 公钥里都一样，因为它只是算法名 `ssh-ed25519` 编码后的样子；后面的部分才是这把钥匙自己的。指纹以 `SHA256:` 开头，后面是 43 个字符。

## 小结

**一个词**：钥匙。

**一句话**：你是谁，就是你手里有哪把私钥。

**一段话**：账号和密码意味着服务器要保存一份密码库，那是一台服务器上最容易被偷的东西（前提）。所以每台设备自己生成一把 ed25519 钥匙，私钥不出设备，公钥写进座位表；同一把钥匙用来进门、签字、对号；`core/` 只收一种钥匙，存成唯一的写法（设计）。于是茶屋上没有可以偷的密码，冒充一个人必须拿到他的设备；代价是设备丢了、App 卸载了，钥匙也就没了，所以要先配对第二台设备（意味着）。

**本章新词**：私钥 private key · 公钥 public key · 签名 signature · ed25519 · base64 · 指纹 fingerprint · SHA-256 · 设备钥匙 device key
