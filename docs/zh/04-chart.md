# 第 4 章　座位表

上一章：[一条留言的一生](03-a-post.md) · 下一章：[钥匙与指纹](05-keys.md)

这是第二部的第一章。第二部讲 `core/`：2 554 行 Rust，不依赖任何第三方库，不读文件，不碰网络，只回答"这样做合不合法则"。relay 和每台设备上的引擎用的是同一份 `core/`，所以服务器和客户端对法则的理解不会有两个版本。

整个包厢的权力，都写在一个几十行的文本文件里。谁能改它，谁就是东家。所以读这个文件的程序，如果看不懂其中一行，该怎么办？

`core/` 的回答是：拒绝，不猜。

## 五份写坏的座位表

座位表是包厢里的 `.teahouse/members.toml`。梧桐里三号院的开头是这样的：

```toml
version = 1

[teahouse]
name = "梧桐里三号院"
signboard = "车位、垃圾、楼道灯，咱们自己管。"

[[member]]
id = "chenli"
name = "陈立"
role = "host"
key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIQ+fVB/NtWS4vKtRKxWqjZeVSk+pJW+chz1lC5OWtD/"
```

每个 `[[member]]` 是一个座位：编号、名字、座位（host 东家、steward 伙计、guest 客人）、设备钥匙。

我以东家陈立的身份，把五份写坏的座位表推给一台测试用的 relay。东家什么都能改，可这五次都被拒了：

| 改了什么 | relay 的回答 |
|---|---|
| 一个字符串用单引号 `'guest'` | line 22: only basic "..." strings are supported |
| 把伙计也写成 host | exactly one host is required, found 2 |
| 给王阿姨加一个字段 `phone = "138"` | unknown field member[2].phone |
| 加一行 `tags = ["a"]` | line 2: unsupported value "[\"a\"]" |
| 写进第 16 个座位 | 16 members; a room has at most 15 seats |

第一行和第四行，换一个普通的 TOML 解析器都能读：单引号字符串、数组都是合法的 TOML。茶馆的解析器偏不读。

## 规则

座位表必须满足七条：

1. 1 到 15 个座位。
2. 恰好一个东家。
3. 最多一个伙计。
4. 其余都是客人。
5. 编号不重复，钥匙不重复。
6. `kind = "machine"` 标出机器成员（AI、自动打包、脚本），只是标记，不限制座位；`agent` 只能写在机器成员上。
7. 每人 1 到 5 台设备：第一台写在 `key`，其余写成 `[[device]]` 表，这时 `version = 2`。

编号只能用小写字母、数字、`-` 和 `_`，1 到 32 个字符，以字母或数字开头。编号会出现在提案分支的名字里（`refs/proposals/wang/…`）和留言的文件名里，所以必须"无聊"。

文件格式只认 TOML 的一个很小的子集：注释、`key = value`、`[表]`、`[[表数组]]`、双引号字符串、整数、布尔值。数组、内联表、点号键、单引号字符串、多行字符串、浮点数、日期，一律拒绝，并报出行号。

## 代码精读

<!-- 摘自 core/src/toml.rs -->
```rust
//! A strict parser for the small TOML subset used by `members.toml`.
//!
//! Supported: comments, `key = value` pairs, `[table]`, `[[array-of-tables]]`,
//! basic strings (`"..."` with escapes), integers and booleans.
//! Everything else (inline tables, arrays, dotted keys, literal or multi-line
//! strings, floats, dates) is rejected with a line-numbered error rather than
//! silently misread. Rejecting is the safe default for a file that decides who
//! may write to a teahouse.
```

**这段在做什么**：这是文件开头的说明，把"认什么、不认什么"列成两张清单。

**为什么这样写**：为什么不直接用一个成熟的 TOML 库？因为 `core/` 不用第三方库（第 3 章），更因为两个解析器对同一个文件读出两种意思，是一类真实的安全漏洞：relay 读出来是客人，某个客户端读出来是东家。子集越小，两份代码读出不同意思的地方就越少。309 行写一个只认子集的解析器，比审查一个认全部语法的库便宜。

座位表本身的检查：

<!-- 摘自 core/src/members.rs -->
```rust
        let n = self.members.len();
        if n == 0 {
            return e("a room needs at least one member (the host)");
        }
        if n > MAX_MEMBERS {
            return e(format!(
                "{n} members; a room has at most {MAX_MEMBERS} seats"
            ));
        }
        let hosts = self.members.iter().filter(|m| m.role == Role::Host).count();
        if hosts != 1 {
            return e(format!("exactly one host is required, found {hosts}"));
        }
```

**这段在做什么**：数座位，数东家。上表第二行、第五行的拒绝就出自这里。

**为什么这样写**：这些检查不在 relay 里，而在 `core/` 的 `validate()` 里。relay 收到推送时调它，relay 自己代写座位（兑换邀请、配对设备、改名、继承）时也调它，客户端写座位表之前还是调它。法则只写一遍，三处共用。

继承也是座位表上的一次变换：

<!-- 摘自 core/src/members.rs -->
```rust
    pub fn succeed(&self) -> Result<Members, MembersError> {
        let Some(steward) = self.steward() else {
            return e("this room has no steward, so there is no heir");
        };
        let steward_id = steward.id.clone();
        let mut next = self.clone();
        for m in &mut next.members {
            if m.id == steward_id {
                m.role = Role::Host;
            } else if m.role == Role::Host {
                m.role = Role::Guest;
            }
        }
        next.validate()?;
        Ok(next)
    }
```

**这段在做什么**：伙计变东家，原来的东家变客人，其余不动；再检查一遍新的座位表。没有伙计，就没有继承人。

**为什么这样写**：原来的东家没有被删掉，而是留在客人的位子上。这样继承以后，他的身份、他写过的东西、他被谁请进来的，都还在历史里；他回来了，还能坐下。

## 练习

在仓库根目录运行：

```sh
cargo test -p teahouse-core
```

**结果**：最后一行是 `test result: ok. 27 passed`。其中的测试 `rejects_what_it_does_not_understand`（在 `core/src/toml.rs` 里）列着十几行 TOML，比如 `a = 'lit'`、`a = [1, 2]`、`a.b = 1`，在普通的 TOML 里都合法，在这里每一行都必须被拒绝；往列表里再加一行冷门的写法，测试照样通过。

## 小结

**一个词**：不猜。

**一句话**：决定谁能写的文件，看不懂就拒绝。

**一段话**：包厢的全部权力写在一个文本文件里，而 relay 和每台设备都要读它（前提）。所以这个文件只用 TOML 的一个小子集，由 `core/` 里一个 309 行、不依赖任何库的解析器来读；座位规则写成一个 `validate()`，所有改座位表的路径都经过它（设计）。于是不会有两个程序对同一张座位表读出两种意思；任何人想靠一行冷门语法给自己升座位，得到的只是一行带行号的错误（意味着）。

**本章新词**：`core/` · `members.toml` · TOML 子集 · `[[member]]` · 编号 member id · `kind = "machine"` · `[[device]]` · `validate()` · `succeed()`
