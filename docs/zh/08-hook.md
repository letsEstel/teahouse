# 第 8 章　验货

上一章：[门卫和领位员](07-gate.md) · 下一章：[邀请与配对](09-invite.md)

座位表本身就在包厢里，和留言、方案放在一起，也是被推送上来的。那么，一次改了座位表的推送，该按哪一张座位表来判：它推上来之前的那张，还是它自己带来的那张？

## 想清楚：伙计周小满的三次尝试

**第一次**：把座位表里自己改成东家，推送。按推送带来的座位表判，她已经是东家了，东家什么都能改，这次推送就是合法的。

只有一种判法不会这样自己证明自己：**按推送之前的座位表判**。推送之前她是伙计，伙计不能碰座位表，拒绝。

**第二次**：她换个办法，推两个提交：第一个把自己改成东家，第二个改回原样。推送前后，座位表一字未变。

结果两个提交各被拒两次：`Problem: meta` 只有东家能用，伙计碰不到 `.teahouse/members.toml`。验货员不看推送前后的差别，**一个提交一个提交地看**。历史只增不减：放进来一次，包厢的历史里就永远留着一张伪造的座位表，任何人检出那个提交，都会看到周小满是东家。

**第三次**：她推一个正常的成果，顺手带上一个标签 `refs/tags/bad`。标签被拒，那个正常的成果也没有进包厢：relay 上的 `main` 还停在 `7d10256`，她本地已经是 `3e7691c`。一次推送里有一处不合格，**整次作废**。

这三次都是我在测试 relay 上真推的。

## 验货的顺序

一次推送到了钩子手里，按这个顺序检查。有一处不过，整次推送作废：

| | 查什么 | 在哪里 |
|---|---|---|
| 1 | 推送是经过 relay 的 shell 来的（环境变量在） | `pre_receive` 开头，第 3 章 |
| 2 | 推送的人在**推送之前**的座位表上 | 同上，`members_at(&git, MAIN_REF)` |
| 3 | 最多 64 个分支更新 | `pre_receive` |
| 4 | 每个分支：名字合法，归你（第 6 章第一道筛子）；`main` 只能往前走 | `check_update` |
| 5 | 每个分支最多 5 000 个新提交 | `check_update` |
| 6 | relay 还没有的提交：每个都由作者本人的设备钥匙签名，钥匙**此刻**在座位表上 | `check_signatures` |
| 7 | 每个提交：`Problem:`、路径、留言、附件、座位表是否合法（第 6 章第二、三道筛子） | `check_commit` |
| 8 | 检查期间，推送的人的座位没有被撤掉 | `pre_receive` 结尾 |

git 自己还会限制包的大小（200 MiB），并对收到的每个对象做完整性检查。

全部通过以后，git 移动分支，然后运行 `post-receive`：记一行 `push.applied`；座位表变了，记 `seats.changed`；用的是第 7 章的接法 B，就重写钥匙文件。

## 看一眼代码

**`main` 只能往前走：**

<!-- 摘自 relay/src/hook.rs -->
```rust
        RefKind::Main => {
            if !cx.git.is_ancestor(&u.old, &u.new)? {
                return Ok(vec![format!(
                    "{}: history can only grow; this push would rewrite it (force push refused) / 历史只能追加，不能改写",
                    u.refname
                )]);
            }
```

**这段在做什么**：git 的每个提交都记着它的上一个提交是谁。`is_ancestor` 问：推送之前的 `main`，是不是推送之后的 `main` 的祖先？是，说明新的历史接在旧的后面；不是，说明有人想把旧的历史换掉。

**为什么这样写**：这一条对东家也一样。东家能改包厢里的一切内容，但只能**往后加**一个提交去改，不能抹掉以前的提交。加上服务器上的 reflog 永不过期（`core.logAllRefUpdates=always`、`gc.reflogExpire=never`），`main` 每一次移动，服务器上都有记录。

**签名按此刻的座位表认：**

<!-- 摘自 relay/src/hook.rs -->
```rust
pub fn write_allowed_signers(git: &Git, rev: &str, path: &Path) -> Result<()> {
    let mut lines = std::collections::BTreeSet::new();
    for x in members_at(git, rev)?.members {
        for k in x.keys() {
            lines.insert(format!(
                "{}@teahouse namespaces=\"git\" {}",
                x.id,
                k.openssh()
            ));
        }
    }
```

**这段在做什么**：从 `main` 上现有的座位表里，把每个人每台设备的钥匙写成一份"允许的签名者"清单：`wang@teahouse` 对应王阿姨的钥匙。git 拿这份清单和 `ssh-keygen` 去验每个新提交的签名，然后钩子再对一遍：签名的人必须就是提交作者 `<编号>@teahouse`。

**为什么这样写**：清单只用推送这一刻的座位表，所以一台设备被移除，它签的新提交立刻不算数（法则 13）。为什么只验"relay 还没有的提交"？因为一份提案被采纳时，提案里的提交早在推到提案分支时就验过了；历史也不按今天的座位表重新审一遍，否则一个人离开包厢，他以前写的一切就都成了不合法的。

**每个分支先过名字这一关：**

<!-- 摘自 relay/src/hook.rs -->
```rust
pub fn check_update(cx: &Context<'_>, u: &Update) -> Result<Vec<String>> {
    let kind = classify_ref(&u.refname);
    let op = op_of(u);
    let role = cx.pusher.role;
    if let RefDecision::Deny(why) = decide_ref(role, &cx.pusher.id, &kind, op) {
        return Ok(vec![format!("{}: {why}", u.refname)]);
    }
```

**这段在做什么**：`check_update` 对一个分支返回一张"问题清单"，空清单就是没问题。`pre_receive` 把所有分支的清单拼起来；只要有一条，整次推送作废，并把所有理由一起打印给推送的人。

**为什么这样写**：一次最多列 20 条理由，后面写"more problems omitted"。全部列出，推送的人改一次就能改对，不用一条一条试；限制在 20 条，一次恶意的推送也刷不爆日志。

## 失败即关闭

钩子里所有"拿不准"的情况都是拒绝：缺环境变量、座位表读不出来、不认识的分支、格式不对的文件、钟比 1970 年还早。这叫**失败即关闭**（fail closed）。

反过来的写法叫失败即放行：出错了就当没事。它在别处有时是对的（防火墙坏了不该让整栋楼断电），在这里不对：判错了一次放行，一个客人就成了东家，而且永远写进了历史。

## 试一试

`relay/tests/e2e.rs` 用真的 git 驱动整条路，覆盖法则里的每一条，包括攻击：自我提升、改了又改回去的座位表、恶意合并、通过伙计采纳客人对座位表的修改、强推、删除 `main`、在一个好分支旁边夹带一个坏分支、16 个座位、两个东家、冒充路径、被移除的成员、绕过 shell 的推送、并发推送。

```sh
cargo test -p teahouse-relay --test e2e
```

做对了的样子：全部通过。然后在 `e2e.rs` 里读 `steward_cannot_sneak_a_change_in_and_out_again`：它推两个提交，第一个改座位表，第二个改回去，期望被拒。把第二个提交那两行删掉，再跑一次，它仍然通过，因为拒绝的理由本来就在第一个提交上。说清楚为什么，就读懂了"一个提交一个提交地看"。

## 小结

**一个词**：之前。

**一句话**：一次推送按它之前的座位表判，一个提交一个提交地判，有一处不过就整次作废。

**一段话**：座位表也在包厢里，也是被推送上来的（前提）。所以钩子只信 `main` 上已有的座位表；签名只认此刻座位表上的钥匙；`main` 只能往前走；每个提交单独检查；拿不准就拒绝（设计）。于是没有任何一次推送能提升推送者自己，连东家也改写不了历史；被移除的设备立刻失效，而离开的人以前写下的东西依然有效（意味着）。

**本章新词**：`pre-receive` · `post-receive` · 祖先 ancestor · 强推 force push · reflog · 允许的签名者 allowed signers · 全有或全无 all or nothing · 失败即关闭 fail closed · 完全仲裁 complete mediation
