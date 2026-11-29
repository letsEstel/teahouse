# 茶馆

*Architecture No. 1 in Rust, Op. 1*

<p align="center">
  <img src="docs/screenshots/zh/1-seats.jpg" alt="座位：梧桐里三号院，一间邻里包厢（示例数据）" width="49%">
  <img src="docs/screenshots/zh/2-notices.jpg" alt="公告板和回应（示例数据）" width="49%">
</p>
<p align="center">
  <img src="docs/screenshots/zh/3-proposal.jpg" alt="提案：看清改动，再决定是否采纳（夜间模式）" width="98%">
</p>
<p align="center">
  <img src="docs/screenshots/zh/4-phone-band.jpg" alt="手机：旧鞋带乐队的座位" width="32%">
  <img src="docs/screenshots/zh/5-phone-lab.jpg" alt="手机：液滴论文小组的一个问题" width="32%">
</p>

v0.1 · *Anji*（安吉白茶）

[English](README.md) · **中文** · [Deutsch](README.de.md)

## 序

梧桐里三号院有四十二户人家，五十七辆车，四十二个车位。为了车位，院里建了一个群。三个月后，群里有了几万条消息，却答不出三个问题：车位的事办到哪一步了？那份错峰停车的方案，哪一版是最新的？谁说了算？

群没有做错什么。聊天记录是一条时间线，新消息把旧消息推走，什么都留不住。办事需要的是另外三样东西：一份所有人都看得见的问题清单，一处存放成果的地方，一套事先说好的规矩。

茶馆提供这三样。一群人在茶馆里开一间**包厢**，最多十五个座位，坐下来把事情办成。包厢里的每一笔都要写明它面向哪个问题，并由写下它的那台设备签名。谁能直接写、谁只能提议，由座位决定，由服务器强制执行。

每个成员的设备上都有整间包厢的完整历史。服务器可以被关掉，包厢还在。

### 座位

**东家**可以改动一切，包括座位表：谁坐在这间包厢里，坐哪个位子。

**伙计**直接写问题、成果和公告，采纳或不采纳别人的提案。伙计也是继承人：东家的服务器没了，伙计用自己手里的副本把包厢重新开起来。

**客人**读全部内容，可以留言。要添加或修改别的东西，客人交一份提案，由东家或伙计采纳或不采纳。两种结果都留在历史里。

座位可以由人坐，也可以由机器坐（AI、自动打包的脚本都算）。机器在出现的每一处都标着"机器"；它能做什么，和人一样，由座位决定。

### 原则

- **不改写。** 历史只增不减。每一次改动都是新的一笔；任何人，包括东家，都不能修改或抹去以前的记录。
- **权力来自座位表。** 服务器按每次写入**之前**的座位表来判断这次写入，所以任何一次写入都不能提升写入者自己。
- **身份留在设备上。** 每台设备生成自己的钥匙，钥匙从不离开这台设备。没有账号，也没有密码。

## 现状

茶馆处于早期测试阶段，能在安卓和 Windows 上运行，服务器运行在 Linux 上。内容目前没有加密：运行服务器的人能读到包厢里的一切，所以服务器应当属于成员们信任的人。重要的东西请在别处另留一份。

## 开始

**加入一间包厢**：安装 App，选"加入一间包厢"，把收到的整段邀请（`TH-XXXX-XXXX-XXXX-XXXX@地址`）贴进去。

**开一间包厢**：在 Linux 服务器上装好茶屋（relay），安装时加上 `--found`，见[第 2 章](docs/zh/02-open.md)。安装程序会打印一行开张邀请，谁兑换它，谁就是东家。

**先看看**：在 App 里选"先去核桃园看看"。核桃园里的茶摊子都是虚构的，只留在你的设备上。

## 下载

根据最新代码自动构建：

- 安卓：[teahouse-android-arm64.apk](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-android-arm64.apk)
- Windows：[teahouse-windows-x64-setup.exe](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-windows-x64-setup.exe)
- 服务器（Linux）：[teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz)
- 全部文件：[Releases → nightly](https://github.com/letsEstel/teahouse/releases/tag/nightly)

## 这本书

这份 README 是一本书的序。书分两条路走。

| 你是 | 读哪里 | 读完能做到 |
|---|---|---|
| 想用茶馆、开一间包厢的人 | 第一部 | 说清东家、伙计、客人的区别；自己开一间包厢，邀请人，提出第一个问题 |
| 想读代码、改代码的人 | 第一部第 3 章，然后第二至五部 | 在代码里找到每一章讲的东西，改动它而不破坏法则 |

每一章从一个问题开始，先讲一个具体的场景，再给定义，然后读两三段真实的代码，最后是一个可以动手做的练习和做对的标准。书里摘录的代码都标着出处，`python3 scripts/check-book.py` 会逐段核对它们还在原处。

**第一部 坐进包厢**

1. [三种座位](docs/zh/01-seats.md)：东家不在了，包厢怎么办？
2. [开一间包厢](docs/zh/02-open.md)：一台最便宜的服务器，几条命令就够吗？
3. [一条留言的一生](docs/zh/03-a-post.md)：点下"写进包厢"以后，这条留言经过了哪几只手？

**第二部 法则（`core/`）**

4. [座位表](docs/zh/04-chart.md)：座位表的解析器为什么宁可拒绝，也不去猜？
5. [钥匙与指纹](docs/zh/05-keys.md)：没有密码，茶屋怎么知道你是你？
6. [谁能碰哪个文件](docs/zh/06-rules.md)：客人改了别人的留言，是在哪一行被拦下的？

**第三部 守门人（`relay/`）**

7. [门卫和领位员](docs/zh/07-gate.md)：一把不认识的钥匙来敲门，会发生什么？
8. [验货](docs/zh/08-hook.md)：一次推送为什么不能按它自己带来的座位表来判？
9. [邀请与配对](docs/zh/09-invite.md)：一个邀请码，要猜多久才能猜中？
10. [账本与仓库](docs/zh/10-store.md)：图片为什么不进 git？
11. [继承](docs/zh/11-succession.md)：服务器没了，伙计怎么把包厢接着开下去？

**第四部 引擎（`client/`）**

12. [本地副本](docs/zh/12-copy.md)：断了网，为什么还能读全部历史？
13. [先写本地](docs/zh/13-write.md)：留言送不出去的时候，它在哪里？
14. [同步](docs/zh/14-sync.md)：为什么同一台服务器，换一台电脑就被当成冒牌货？
15. [收件箱与带走](docs/zh/15-inbox.md)：没有推送服务，通知从哪里来？
16. [机器成员](docs/zh/16-machines.md)：AI 坐进包厢，和人有什么不同？

**第五部 界面（`app/`）**

17. [界面不知道 git](docs/zh/17-app.md)：界面为什么只用一条命令跟引擎说话？
18. [形状和颜色](docs/zh/18-design.md)：三种座位为什么是方、三角和圆？
19. [三种语言和示例](docs/zh/19-i18n.md)：一个翻译漏了，谁会发现？
20. [发布](docs/zh/20-release.md)：为什么换一把签名钥匙，等于逼所有人重新入座？

[结语](docs/zh/21-coda.md) · 附录：[法则全表](docs/zh/a-laws.md) · [命令](docs/zh/b-commands.md) · [审计事件](docs/zh/c-audit.md) · [术语表](docs/zh/d-glossary.md) · [已知问题](docs/zh/e-known.md) · [设计记录](docs/zh/f-records.md)

## 许可

茶馆以 [GNU Affero General Public License v3.0](LICENSE)（AGPL-3.0-only）发布。任何人都可以使用、修改、再发布。把修改过的版本作为服务提供给别人的，包括运行一台茶屋，必须把修改后的源代码提供给它的使用者。
