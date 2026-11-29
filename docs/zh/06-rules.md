# 第 6 章　谁能碰哪个文件

上一章：[钥匙与指纹](05-keys.md) · 下一章：[门卫和领位员](07-gate.md)

王阿姨想把自己昨天的一条留言改一个错字。茶屋拒绝了："留言写下后不能修改，请另发一条"。这句话是在哪一行代码里说出来的？前面还经过了几道检查？

## 三道筛子

一次推送带来的东西，从粗到细过三道筛子：

| 筛子 | 问什么 | 筛掉的例子（都是真推过的） |
|---|---|---|
| 1. 分支 | 这次要改的是哪个分支？你能改它吗？ | 客人推到 `refs/proposals/zhou/plan`：只能写自己的提案分支 · 推一个标签 `refs/tags/v1`：包厢只有 main 和提案分支 |
| 2. 路径 | 每个提交改了哪些文件？以你的座位能改吗？ | 东家推了 `.TeaHouse/members.toml`：路径冒充 .teahouse/ · 客人改了 `works/0001/…`：请发起提案 |
| 3. 内容 | 文件本身合格吗？ | 一条 33 000 字节的留言：留言和公告最多 32 KiB |

包厢里只有两种分支：`main`，就是包厢的正本；和每个成员自己名下的提案分支 `refs/proposals/<编号>/<名字>`。客人的一切修改，除了自己的新留言，都推到自己名下的提案分支。

第一道筛子只看分支的名字，不看内容，所以最便宜，放在最前面。第二、三道要逐个提交、逐个文件地看。规则本身写在 `core/src/rules.rs`，全是不读文件、不碰网络的小函数；把它们套到一次真实推送上的，是 relay 的钩子 `relay/src/hook.rs`（第 8 章）。

## 代码精读

**第一道筛子**：提案分支归谁。

<!-- 摘自 core/src/rules.rs -->
```rust
        RefKind::Proposal { owner, .. } => {
            // Your own namespace is yours; the host and the steward may also
            // clear others' proposals after deciding on them (the steward
            // adopts and declines too: 法则第 5 条, 2026-11-07).
            if *owner == member_id || (op == Op::Delete && role != Role::Guest) {
                Allow
            } else {
```

**这段在做什么**：自己名下的提案分支，可以建、可以改、可以删。别人名下的，只有东家和伙计能删，而且只能删：他们采纳或不采纳以后，要把分支清掉。

**为什么这样写**：提案分支是客人唯一能"反复改"的地方。它的主人可以强推覆盖，因为提案还没进正本，覆盖它不算改写历史。东家和伙计能删却不能改：决定一份提案，不等于能替别人改写它。

**第二道筛子**：客人对 `talk/` 下面的一个文件做了什么。

<!-- 摘自 relay/src/hook.rs -->
```rust
    let post = parse_talk_path(path);
    match (status, &post) {
        ('A', Some(p)) if p.author == me => None,
        ('A', Some(p)) => Some(format!(
            "{path} is signed by {}, not by you; name your post …-{me}.md / 只能以自己的名义留言（文件名结尾应是 -{me}.md）",
            p.author
        )),
        ('M', Some(_)) => Some(format!(
            "{path} was already posted; posts are never edited, add a new post instead / 留言写下后不能修改，请另发一条"
        )),
        ('D', Some(_)) => Some(format!(
            "{path}: guests cannot remove posts; ask the steward or host / 客人不能删除留言，请找伙计或东家"
        )),
```

**这段在做什么**：`status` 是 git 说的这个文件的变化：A 是新增，M 是修改，D 是删除。`parse_talk_path` 从路径里读出这条留言的作者，例如 `talk/0001/20261129T000558Z-wang.md` 的作者是 `wang`。新增自己的留言放行（`None` 表示没有问题），其余各给一句理由。开头那个问题的答案就是 `('M', Some(_))` 这一行。

**为什么这样写**：作者写在文件名里，而不是文件内容里。这样不用打开文件就能判断是谁的留言，而文件名在 git 里每次都要比较，绕不过去。签名又保证了文件名里的作者就是推送的人（第 8 章）。两样合起来，留言既不能冒名，也不能事后修改。

**第三道筛子之一**：长得像座位表的路径。

<!-- 摘自 core/src/rules.rs -->
```rust
pub fn is_reserved_lookalike(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or("");
    if first == ".teahouse" {
        return false;
    }
    let normalised = first.trim_end_matches(['.', ' ']).to_ascii_lowercase();
    normalised == ".teahouse" || normalised.starts_with(".teahouse:") || normalised == "teahou~1"
}
```

**这段在做什么**：在 git 里，`.TeaHouse/` 和 `.teahouse/` 是两个不同的文件夹。可是在 Windows 和 macOS 上，文件名默认不分大小写，`.teahouse.`、`.teahouse ` 末尾的点和空格也会被吃掉，`TEAHOU~1` 是 Windows 给长文件名起的短名。这些路径一旦检出到成员的电脑上，就可能盖掉真正的座位表。

**为什么这样写**：这条对所有人生效，东家也不例外。东家能改座位表，但要从正门改；这种路径不管谁写，都只会让不同电脑上的同一间包厢看起来不一样。

## 第三道筛子的其余几条

| 东西 | 规矩 |
|---|---|
| 留言、公告 | UTF-8 纯文本，最多 32 KiB（约一万个汉字），除了制表符和换行，不许有控制字符 |
| 留言的时间戳 | 真实的 UTC 时间，最多比 relay 的钟快 10 分钟 |
| 每个提交 | 恰好一行 `Problem:`：一个四位编号（那个问题的文件必须存在）、`board`、`proposal` 或 `meta` |
| `Problem: meta` | 只有东家的提交能带着它进 `main` |
| 问题文件 | `main` 上一个编号只能有一个 `problems/<编号>-*.md` |
| 二进制文件 | 超过 1 MiB 的不许进 git，附件另放（第 10 章） |

最后一条 `Problem:` 是整个包厢的骨架：任何一笔都要说出自己面向哪个问题。说不出来的提交，连东家的也被拒绝（第 1 章演示的第 8 步）。

## 练习

打开 `core/src/rules.rs`，找到 `may_write_on_main`（第 1 章读过）下面的测试：

<!-- 摘自 core/src/rules.rs -->
```rust
        assert!(!may_write_on_main(Role::Steward, ".teahouse/members.toml"));
        assert!(!may_write_on_main(Role::Steward, "README.md"));
        assert!(!may_write_on_main(Role::Steward, "works"));
        assert!(!may_write_on_main(Role::Steward, "worksX/a"));
```

伙计能不能写 `board/2026-12-01.md`？照这个样子加一行 `assert!(may_write_on_main(Role::Steward, "board/2026-12-01.md"));`，再运行 `cargo test -p teahouse-core`。

**结果**：测试通过：`board/` 在伙计的白名单里。上面的 `worksX/a` 不行，是因为它不在 `works/` 里面：`starts_with("works/")` 要求 `works` 后面紧跟一个斜杠；`path.len() > d.len()` 防的是另一种情况，即 `works/` 这个文件夹本身。

## 小结

**一个词**：三道筛子。

**一句话**：先看分支，再看路径，最后看内容；每一笔都要说出面向哪个问题。

**一段话**：一个包厢里同时有正本和每人的草稿，有能改一切的人，也有只能留言的人（前提）。所以规则分三层：分支只有 `main` 和每人名下的提案分支；路径按座位放行，客人在 `main` 上只能新增自己的留言；内容有大小、格式和时间的限制，每个提交都要带一行 `Problem:`（设计）。于是"改一个错字"这样小的事，也要另写一条留言；换来的是：包厢里每一句话写下以后，就永远是它写下时的样子（意味着）。

**本章新词**：分支 ref · `main` · 提案分支 `refs/proposals/<id>/<name>` · `Problem:` trailer · `meta` · `board` · A / M / D · 大小写不敏感的文件系统
