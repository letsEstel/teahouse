# 第 10 章　账本与仓库

上一章：[邀请与配对](09-invite.md) · 下一章：[继承](11-succession.md)

周小满往问题 0001 下面传了一张车位分布图。照片里不小心拍进了一辆车的车牌，她想删掉。如果照片在 git 里，删得掉吗？

## 想清楚：删掉的文件还在

我做了一个小实验：在一个 git 仓库里提交一个 5 MB 的文件，下一个提交再把它删掉。然后克隆这个仓库。

克隆下来的工作目录里只有 `a.md`，照片不见了；可 `.git` 有 5.0 MB。照片还在历史里，每一个克隆它的人手里都有一份。

包厢的历史只增不减（第 8 章），每个成员的设备上都有完整的副本（第 12 章）。照片一旦进了 git，就再也删不掉了。

所以茶馆把附件放在 git **外面**：

| | 放在哪里 | 能删吗 |
|---|---|---|
| 附件本身 | 茶屋上的附件库 `blobs/<包厢>/<SHA-256>`，按内容的哈希起名 | 东家能彻底删掉 |
| 附件的引用 | git 里一个很小的文本文件 `*.ref.md`：哈希、大小、类型 | 留在历史里；删掉以后标上 `purged` |

东家在界面里删掉那张照片，附件库里的文件就没了。这件事只有东家能做，所以周小满要请陈立来删。历史里留下的只是"这里曾经有一个附件，已删除"。

几个数字：每个附件最多 100 MiB；每间包厢的附件加起来默认最多 2 GiB；git 里超过 1 MiB 的二进制文件一律拒收，免得有人绕过附件库。

## 茶屋的硬盘上有什么

```text
/var/lib/teahouse/
  relay.conf            程序在哪里；用不用 authorized_keys 文件
  houses/<编号>.git     每间包厢一个裸仓库
  hooks/                pre-receive、post-receive，所有包厢共用
  log/audit.log         审计日志，只追加，一行一个 JSON
  blobs/<编号>/<哈希>   每间包厢的附件
  invites/<编号>/       还没用掉的邀请，只存哈希
  relay_signing_key     relay 自己的 ed25519 钥匙，用来给代笔的提交签名
  tmp/                  临时文件
```

新开一间包厢，先在 `tmp/` 里准备好，再用一次 `rename` 挪进 `houses/`。在 Linux 上，同一个磁盘里的 `rename` 要么完成，要么没发生，所以一间包厢要么不存在，要么是完整的，不会有"开了一半"的状态。

## 看一眼代码

**附件按内容验收：**

<!-- 摘自 relay/src/blobs.rs -->
```rust
        let got = h.finish_hex();
        if got != hash {
            bail!("the upload hashes to {got}, not {hash} / 附件内容和哈希不符");
        }
        if let Some(f) = out {
            f.sync_all()?;
            fs::rename(&tmp, &dest)?;
        }
```

**这段在做什么**：上传的人先说"我要传一个哈希是 X、大小是 N 的文件"。relay 边收边算哈希，收完一对：不是 X，就拒收。对上了，先把文件写进磁盘（`sync_all`），再从临时名字改成正式名字。

**为什么这样写**：文件名就是内容的哈希，所以一个文件的名字不可能和内容对不上：附件库不需要相信上传的人。同一张图传两次，名字一样，只存一份。先写临时文件再 `rename`，断电时附件库里只会有完整的文件，或者什么都没有。

**审计日志一行一次写：**

<!-- 摘自 relay/src/audit.rs -->
```rust
//! Append-only audit log: one JSON object per line.
//!
//! Each line is written with a single `write` on an `O_APPEND` descriptor, so
//! concurrent pushes cannot interleave inside a line. Failing to log never
//! blocks a decision that was already made, but it is reported on stderr.
```

**这段在做什么**：每件事一行 JSON，用"追加"模式打开文件，每行只用一次 `write` 写进去。

**为什么这样写**：两个人同时推送，就有两个 relay 进程同时写日志。追加模式下，内核保证每次 `write` 都写在文件末尾，一行不会被另一行从中间切开。后一句也值得注意：日志写失败不会改变已经做出的判决。日志是账本，不是门。

**relay 不自己理解 git：**

<!-- 摘自 relay/src/git.rs -->
```rust
//! The relay never re-implements git. Every question about objects, history
//! or trailers is answered by git itself, so the relay agrees with git about
//! what a commit *is*. Output is parsed in `-z` (NUL-separated) form wherever
//! git offers it, so unusual file names cannot confuse the parser.
```

**这段在做什么**："这个提交改了哪些文件""它的尾部有没有 `Problem:`"这类问题，relay 都去问 git 程序，自己不解析 git 的对象格式。

**为什么这样写**：和第 4 章同一个道理。relay 自己解析提交，就可能和 git 对同一个提交得出不同的理解；问 git，两者就不会不同。`-z` 让 git 用空字节分隔输出：文件名里可以有换行、空格、引号，却不可能有空字节。

## 审计日志里有什么

| 事件 | 什么时候 |
|---|---|
| `shell.info` | 有人 `ssh -T` 看自己坐在哪里 |
| `shell.read` / `shell.write` | 领位员放人进来读 / 写 |
| `shell.denied` | 不存在的包厢，或者没有座位 |
| `shell.refused` | 不是 git 的请求，例如 `bash`。**要留意这一种** |
| `push.allowed` / `push.denied` | 验货通过 / 拒收，带着理由 |
| `push.applied` | `main` 真的动了 |
| `seats.changed` | 座位表变了 |
| `invite.*`、`pair.*`、`device.removed` | 邀请和设备 |
| `blob.put`、`blob.purged` | 上传、删除附件 |

有些事 relay 看不到，只在 sshd 自己的日志里（`journalctl -u ssh`）：端口转发的尝试，以及用 `authorized_keys` 文件接法时陌生钥匙的登录失败。

## 试一试

在一个装了 git 的电脑上，重做本章开头的实验：

```sh
git init -q t && cd t && git config user.email a@b && git config user.name a
echo hi > a.md && git add . && git commit -qm a
head -c 5000000 /dev/urandom > photo.jpg && git add . && git commit -qm photo
git rm -q photo.jpg && git commit -qm "delete photo"
cd .. && git clone -q --no-local t t2 && du -sh t2/.git
```

做对了的样子：`du` 打印的大约是 5.0M，而 `t2` 里只有 `a.md`。你刚刚亲眼看到：git 的"删除"只是在历史末尾加一笔，以前的每一笔都还在。

## 小结

**一个词**：两本账。

**一句话**：文字进 git，永远留着；附件进附件库，可以删。

**一段话**：git 的历史只增不减，而每个成员都有一份完整的历史（前提）。所以附件放在 git 外面，按内容的哈希起名，git 里只放一行引用；审计日志只追加、一行一次写；新包厢先建在临时目录再一次挪到位；凡是关于 git 的问题都问 git 本身（设计）。于是拍错的照片能删掉，删掉也留下"删过"的记录；断电不会留下半个包厢或半个附件；relay 和 git 对一个提交永远是同一种理解（意味着）。

**本章新词**：附件库 blob store · `*.ref.md` · `purged` · 配额 quota · 裸仓库 bare repository · `rename` 原子性 · `O_APPEND` · `-z`
