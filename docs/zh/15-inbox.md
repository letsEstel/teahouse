# 第 15 章　收件箱与带走

上一章：[同步](14-sync.md) · 下一章：[机器成员](16-machines.md)

茶馆没有推送服务器：没有一台机器替你盯着包厢，有事就往你手机上发一条通知。那么，周小满在留言里写了"@王阿姨 你家车牌是多少"，王阿姨是怎么知道的？

## 通知是算出来的

王阿姨的手机同步一次，拉下了新的提交。引擎把新拉下来的每一步看一遍，问：这一步和我有关吗？有关，就是一条通知。

| 和我有关的一步 | 例子 |
|---|---|
| 别人在留言里点了我的名 | `@王阿姨`、`@wang` |
| 别人决定了我的提案 | 东家采纳了她的错峰方案 |
| 别人动了我提出或负责的问题 | 周小满在 0001 下加了一份成果 |
| 有了新公告 | 业委会开会的通知 |
| 东家、伙计：有人交了提案在等 | 一份新提案 |
| 茶屋上的历史被改了 | 第 14 章 |

自己做的事，永远不通知自己。一步只出一条通知，取最具体的那一种。

通知的名字就是那个提交的哈希。同一步无论算多少次、在哪台设备上算，都是同一条通知。每台设备在自己的副本里记一个小文件 `teahouse-inbox.json`：收件箱从哪个提交开始算（以前的不算新消息），哪些已经看过。

所以收件箱完全来自包厢自己的历史。没有第三方知道谁给谁发了什么，断网时它也照样在那里，只是要等下一次同步才有新的。

## 点名不是看到 @ 就算

`wang@example.com` 里有一个 @，但这不是在点王阿姨的名。引擎和界面用同一条规则：

<!-- 摘自 client/src/inbox.rs -->
```rust
/// The members a text names, by the interface's rule (app/src/lib/mentions.ts,
/// `splitMentions`), so that mail addresses and domains are not mentions:
/// no letter, digit or `._%+-` right before the `@`; and a name ending in a
/// letter or digit must not run on into a letter, digit, `_` or `.x` (a
/// Chinese name may: `@陈立辛苦了`).
```

**这段在做什么**：@ 前面紧挨着字母、数字或 `._%+-` 的，是邮箱，不算。英文名字后面紧跟着字母、数字、`_` 或 `.x` 的，是更长的词或域名，不算。中文名字后面可以直接接话：`@陈立辛苦了` 点的是陈立。

**为什么这样写**：界面在留言里把点名标出来，引擎决定谁收到通知。两边用不同的规则，就会出现"界面标了、却没人收到"或者反过来。所以注释里写明了界面那一边的文件和函数，两边逐字对齐。这条规则是最近一次修改（#125）才定下的。

## 带走整间包厢

在"档案"里点"带走整间包厢"，引擎导出一个文件夹：

<!-- 摘自 client/src/export.rs -->
```rust
//! <to>/<house>-<YYYYMMDD>/
//!   <house>.bundle    every commit of main and of open proposals (git bundle v2)
//!   blobs/<sha256>    every attachment this device has
//!   files/…           main as plain files, attachments next to their references
//!   README.txt        what all this is
```

**这段在做什么**：`.bundle` 是 git 自带的打包格式，一个文件装下全部历史；`blobs/` 是这台设备上有的全部附件；`files/` 是现在的样子，普通文件，任何电脑都能打开；`README.txt` 说明这些是什么。

**为什么这样写**：`files/` 给不会用 git 的人：解压就能看。`.bundle` 给要接着开下去的人：`git clone wutong.bundle`，就得到完整的历史，哈希和原来一样，可以拿去继承（第 11 章）。导出不需要茶屋，也不需要网络，数据从来就在你手里。

## 现在还不行的

通知只出现在 App 里的收件箱。手机和电脑系统的通知栏还不会提醒：App 还没有接系统通知。

## 练习

在一间真的包厢里：

1. 在一条留言里写 `@` 加上另一个成员的名字，写进包厢。
2. 在那个人的设备上同步，打开收件箱。
3. 在"档案"里点"带走整间包厢"，打开导出的文件夹。

**结果**：第 2 步看到一条点名的通知，你自己的设备上没有。第 3 步的文件夹里有 `.bundle`、`blobs/`、`files/` 和 `README.txt`；在装了 git 的电脑上 `git clone <编号>.bundle x && git -C x log --oneline | wc -l`，打印的提交数和档案里显示的一样多。

机器（第 16 章）不用界面也能收通知：`teahouse-client watch --once` 同步一次，把没打印过的通知一行一条打印成 JSON。

## 小结

**一个词**：算出来。

**一句话**：通知从包厢自己的历史里算出来；数据随时能整间带走。

**一段话**：推送服务意味着有一台第三方机器知道谁在什么时候和谁说话，还要一直在线（前提）。所以每台设备同步以后，自己从新拉下来的提交里算出和自己有关的事，通知以提交的哈希命名；点名的规则在界面和引擎里逐字对齐；导出把全部历史、附件和普通文件放进一个文件夹（设计）。于是没有人替你盯着包厢，也没有人知道你收到了什么；代价是通知要等下一次同步才到（意味着）。

**本章新词**：收件箱 inbox · 通知 notification · 点名 mention · `teahouse-inbox.json` · 导出 export · git bundle · `watch`
