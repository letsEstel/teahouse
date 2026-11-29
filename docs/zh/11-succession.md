# 第 11 章　继承

上一章：[账本与仓库](10-store.md) · 下一章：[本地副本](12-copy.md)

第 1 章开头的问题：东家陈立走了，服务器也停了。伙计周小满手里有一份完整的副本。她要怎样把包厢接着开下去？开出来的，还是原来那间包厢吗？

## 想清楚：同一段历史，换一间茶屋

`scripts/demo.sh` 的第 10 步就在做这件事：旧的 relay 不用了，周小满在一台新的 relay 上，用自己的副本重开包厢。

```text
teahouse "wutong" re-opened by zhou — history kept up to cbbbabc4c4 — succession commit a53be0c070
previous host chenli now has a guest seat
梧桐里三号院 (3 / 15)
  guest    chenli           陈立
  host     zhou             周小满
  guest    wang             王阿姨
```

（钥匙那一列这里省掉了。）新 relay 上的 `main`，前面是原样的历史，一直到 `cbbbabc4c4`，每个提交的哈希都没变；后面只多了一个**继承提交** `a53be0c070`，它只改了座位表：周小满成了东家，陈立成了客人，其余不动（第 4 章的 `succeed()`）。

"还是原来那间包厢吗"的答案就在哈希里。git 的每个提交都按内容和上一个提交的哈希起名，改动历史上任何一处，后面所有的名字都会变。新 relay 上 `cbbbabc4c4` 之前的每个哈希都和旧的一样，任何一个成员都能拿自己手里的副本对照：这段历史一个字没改过。

## 谁能继承

只有伙计。命令是掌柜在新服务器上运行的：

```sh
teahouse-relay --root /var/lib/teahouse adopt wutong --from ~/clones/wutong --key @~/.ssh/id_ed25519.pub
```

`--from` 是伙计手里的副本，`--key` 是伙计的公钥。

<!-- 摘自 relay/src/admin.rs -->
```rust
    let members = members_at(&src, &tip)?;
    let Some(me) = members.by_key(&key) else {
        bail!("that key has no seat in this teahouse");
    };
    if me.role != Role::Steward {
        bail!(
            "only the steward (伙计) can re-open a room; {} is {}",
            me.id,
            me.role
        );
    }
```

**这段在做什么**：从副本最新的 `main` 上读出座位表，找到这把钥匙的座位；不是伙计，就停下。

**为什么这样写**：判断依据是副本里的座位表，而不是新服务器上的任何东西：新服务器上本来就什么都没有。伙计这个座位，是东家当初亲手写进座位表的；继承的权利，就是东家那时给的。

继承以后，历史原样导入，并用 `git fsck` 检查一遍：

<!-- 摘自 relay/src/admin.rs -->
```rust
        let refspec = format!("{tip}:refs/heads/main");
        git.run(&["fetch", "--quiet", "--no-tags", &src_dir, &refspec])?;
        git.run(&["fsck", "--no-progress", "--no-dangling"])?;
```

**这段在做什么**：只把副本的 `main` 原样取过来，再让 git 检查每个对象都完整。

**为什么这样写**：取的是提交本身，不是"把文件复制一遍再重新提交"。重新提交会生出一套新的哈希，那就成了一间长得像的新包厢，而不是原来那间。

## 现在还不行的

这一章最要老实说的部分。

1. **继承要手动。** 其他成员的设备不会自己发现"包厢搬家了"。周小满要把新茶屋的地址告诉大家，大家要重新入座。v0.2 打算做"可以验证的继承公告"，让客户端自动跟过去，现在还没有。
2. **继承不需要伙计本人签字。** `adopt` 只核对"给的这把公钥是不是伙计的"，不要求证明运行命令的人握着伙计的私钥。公钥是公开的，所以一个手里有副本的客人，也能在另一台服务器上开出一份"伙计成了东家"的继承。成员的客户端现在不会自动跟过去，所以眼下危害有限；一旦做了第 1 条的自动跟随，这一条就必须先补上：继承公告必须由伙计的设备钥匙签名。
3. **继承提交没有签名。** 作者和提交者都写成伙计，邮箱是 `<编号>@teahouse.invalid`（第 9 章"现在还不行的"）。
4. **换了茶屋，主机钥匙就变了。** 每台设备都会报"主机钥匙变了"，现在没有安全的办法告诉大家这是正常的搬家（第 14 章）。

## 试一试

运行 `./scripts/demo.sh`，读第 10 步。然后保留演示目录再跑一次：

```sh
KEEP=1 ./scripts/demo.sh
```

脚本最后一行会写"目录保留在 …"，那个目录里的 `relay/` 是旧茶屋，`relay2/` 是新茶屋。

做对了的样子：在两个茶屋的 `houses/wutong.git` 里各运行一次 `git log --format=%h main`，新茶屋的输出比旧茶屋多出最上面一行，下面的每一行都一模一样。

## 小结

**一个词**：同一段历史。

**一句话**：伙计用自己的副本，在新茶屋上原样重开包厢，只加一个改座位表的提交。

**一段话**：每个成员都有完整的历史，所以服务器停了，数据不会丢；可是"能分叉"不稀奇，难的是哪一份算数（前提）。茶馆把答案写进座位表：东家指定的伙计是继承人；继承原样导入历史、哈希不变，只追加一个继承提交（设计）。于是一间包厢可以被关停，却不会因此消失；不过"谁说了算"现在还要靠成员们自己认，自动的、需要伙计签字的继承还没做（意味着）。

**本章新词**：继承 succession · 继承人 heir · `adopt` · 继承提交 · `Succession-From:` · `git fsck` · 哈希链 hash chain
