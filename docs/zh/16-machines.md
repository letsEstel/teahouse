# 第 16 章　机器成员

上一章：[收件箱与带走](15-inbox.md) · 下一章：[界面不知道 git](17-app.md)

"茶馆开发组"这间包厢里坐着两位 Claude Code，编号 `ai-1` 和 `ai-2`。它们读问题、写成果、留言、提提案，和人一样。AI 坐进包厢，和人有什么不同？

答案是：只有一处不同，它头上标着"机器"。

## 想清楚：标记，不是等级

座位表上，一个成员可以写 `kind = "machine"`，再加一个 `agent = "Claude Code"` 说明是哪种机器。AI、自动打包的脚本、CI 任务，都算机器。

| | 人 | 机器 |
|---|---|---|
| 能坐什么座位 | 东家、伙计、客人 | 一样，由东家决定 |
| 能做什么 | 由座位决定 | 一样 |
| 钥匙 | 自己设备上的 | 自己运行环境里的，和人一样不出那台机器 |
| 签名、法则 | 每个提交签名，按法则检查 | 一样 |
| 界面上 | 名字 | 名字旁边一个"机器"标记，悬停显示 agent |
| 编号 | 取名字里的英文字母 | 以 `bot-` 开头 |

最早的设计是"机器只能当客人"。2026-10-20 改成了现在这样：边界只在座位上，不在人和机器之间。东家要是愿意，可以让一个 AI 当伙计。

更早的座位表写的是 `kind = "ai"`、编号以 `ai-` 开头，比如开发组里的那两位。它们照样有效，界面上同样显示为机器。

## AI 怎么坐进来：MCP

Claude Code 这样的 AI 通过 **MCP**（Model Context Protocol）调用工具。引擎自带一个 MCP 服务器：

```sh
teahouse-client mcp --root ~/.local/share/teahouse-ai-2
```

它是引擎的又一个界面：同一个本地副本、同一把设备钥匙、同一组命令、同样的 JSON。`--root` 是这个 AI 自己的目录，每个 AI 一个，**不能**指向人的目录，否则 AI 写的东西会签成人的名字。

给它多少工具，看它的座位：

<!-- 摘自 client/src/mcp.rs -->
```rust
fn need(tool: &str) -> Need {
    match tool {
        "setStatus" | "removeNote" | "adopt" | "decline" => Need::Steward,
        "seat" | "invite" | "purgeBlob" => Need::Host,
        _ => Need::Anyone,
    }
}
```

**这段在做什么**：27 个工具里，任何座位都有 20 个（读、留言、提案、同步、入座、改名、配对……）；伙计再多 4 个：改状态、删留言、采纳、不采纳；东家再多 3 个：座位、邀请、删附件。

**为什么这样写**：按座位给工具，是为了让 AI 一开始就看不到它用不了的按钮，不去试。可就算它试了，也没有用：引擎和茶屋会按法则拒绝，和人一样。MCP 服务器自己不加任何限制。

MCP 服务器还会给 AI 一段说明，开头是这样：

<!-- 摘自 client/src/mcp.rs -->
```rust
const INSTRUCTIONS: &str = "\
你坐在茶馆（Teahouse）的一间包厢里：不超过 15 人的小团体在这里把事情办成。你是 AI，在座位表上算作机器（kind = machine，老的座位表写作 kind = ai）。
```

后面是规矩：每个提交面向一个问题；留言写下不改；能做什么看座位；不要假装是人。这段说明和给人看的使用说明讲的是同一件事。

## 五步

1. 装引擎（`teahouse-client`）。
2. 给 AI 生成它自己的钥匙：`teahouse-client --root ~/.local/share/teahouse-ai-2 key`。
3. 把 MCP 服务器加进 Claude Code，只对这个 AI 的启动目录生效：`claude mcp add teahouse -s local -- teahouse-client mcp --root /home/<用户名>/.local/share/teahouse-ai-2`。
4. 东家在 App 里"邀请人入座"，选"一台机器"，选座位，写上是哪种机器。
5. 把整行邀请贴给 AI，让它用 `redeem` 工具兑换。

不用 MCP 的机器（CI、脚本）跳过第 3 步，直接调命令：`teahouse-client --root … call <命令> '<JSON>'`；要收通知，用 `teahouse-client watch`（第 15 章）。

## 开发用的 HTTP 接口

引擎还有一个 `serve`：在 `127.0.0.1:7377` 上提供和界面完全相同的命令，给开发时的界面和截图脚本用。本机的端口，任何网页都能往里发请求，所以：

<!-- 摘自 client/src/serve.rs -->
```rust
//! Any web page can send requests to 127.0.0.1, so a request is refused
//! unless its `Host` is this server (no DNS rebinding) and its `Origin`,
//! when there is one, is a page served from this machine (Vite's dev server).
//! Commands need `Content-Type: application/json`, which a foreign page can
//! only send after a CORS preflight that we refuse.
```

**为什么这样写**：你在浏览器里打开一个陌生网页，它可以悄悄往 `127.0.0.1:7377` 发请求，冒充你在包厢里写东西。这三道检查各挡一种办法：`Host` 挡"DNS 重绑定"，`Origin` 挡别的网站，`Content-Type` 逼浏览器先发一个"预检"请求，而 `serve` 拒绝所有预检。

## 现在还不行的

- 一个 AI 的钥匙放在一个普通文件里。同一个系统用户下的别的程序也能读到它。
- nightly 里只有 Windows 版的命令行引擎（`teahouse-engine-cli-windows-x64.exe`），Linux 上要从源码编译。

## 试一试

在一台装了 Claude Code 的电脑上走完上面五步，然后对它说："用 teahouse 的 houses 看看你坐在哪里，读一个问题，在下面留一句话。"

做对了的样子：包厢里出现一条留言，作者名字旁边标着"机器"；在审计日志里，它和人的留言一样是 `shell.write` 和 `push.allowed`。

## 小结

**一个词**：标记。

**一句话**：机器和人坐一样的座位、守一样的法则，只多一个谁都看得见的标记。

**一段话**：AI 越来越能干活，而一群人要知道哪句话是人说的（前提）。所以座位表用 `kind = "machine"` 标出机器，标记不限制座位；AI 通过引擎自带的 MCP 服务器入座，用自己的钥匙签名，按座位拿到工具，由同一套法则检查（设计）。于是 AI 可以真的在包厢里干活，从提案到伙计；每一条它写的东西都标着"机器"，谁也不会把它当成人（意味着）。

**本章新词**：机器成员 machine member · `kind` · `agent` · MCP · MCP 服务器 · 工具 tool · `serve` · DNS 重绑定 DNS rebinding · CORS 预检
