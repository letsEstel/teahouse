# Chapter 16　Machine members

Previous: [Inbox and taking it all with you](15-inbox.md) · Next: [The interface knows no git](17-app.md)

The room "茶馆开发组", the Teahouse development group, has two Claude Code instances in it, ids `ai-1` and `ai-2`. They read problems, write results, post and propose, like the people. When an AI takes a seat, what is different from a person?

One thing only: it is marked "Bot".

## A label, not a rank

In the seating chart a member may carry `kind = "machine"`, plus `agent = "Claude Code"` to say which kind of machine. AIs, scripts that build the apps, CI jobs: all are machines.

| | Person | Machine |
|---|---|---|
| Possible seats | Host, steward, guest | The same, as the host decides |
| What it may do | Decided by the seat | The same |
| Key | On its own device | In its own environment, never leaving that machine, like a person's |
| Signatures, laws | Every commit signed, checked by the laws | The same |
| In the interface | A name | A "Bot" mark next to the name; the agent on hover |
| Id | From the ASCII letters of the name | Starts with `bot-` |

The first design said "machines may only be guests". On 2026-10-20 this changed to what it is now: the line runs between seats, not between people and machines. If the host wishes, an AI can be steward.

Older charts wrote `kind = "ai"`, with ids starting `ai-`, like the two in the development group. They remain valid and are shown as machines too.

## How an AI takes a seat: MCP

AIs such as Claude Code call tools through **MCP** (Model Context Protocol). The engine has an MCP server built in:

```sh
teahouse-client mcp --root ~/.local/share/teahouse-ai-2
```

It is one more interface to the engine: the same local copy, the same device key, the same commands, the same JSON. `--root` is this AI's own folder, one per AI, and must **not** point at a person's folder, or what the AI writes would be signed in that person's name.

How many tools it gets depends on its seat:

<!-- from client/src/mcp.rs -->
```rust
fn need(tool: &str) -> Need {
    match tool {
        "setStatus" | "removeNote" | "adopt" | "decline" => Need::Steward,
        "seat" | "invite" | "purgeBlob" => Need::Host,
        _ => Need::Anyone,
    }
}
```

**What it does**: of 27 tools, any seat gets 20 (reading, posting, proposing, syncing, redeeming, renaming, pairing…); a steward 4 more: set status, remove posts, adopt, decline; a host 3 more: seats, invitations, deleting attachments.

**Why it is written this way**: tools are given by seat so that an AI does not even see the buttons it cannot use, and does not try them. Even if it did, nothing would happen: engine and house refuse by the laws, as for a person. The MCP server adds no limits of its own.

The MCP server also gives the AI instructions, beginning:

<!-- from client/src/mcp.rs -->
```rust
const INSTRUCTIONS: &str = "\
你坐在茶馆（Teahouse）的一间包厢里：不超过 15 人的小团体在这里把事情办成。你是 AI，在座位表上算作机器（kind = machine，老的座位表写作 kind = ai）。
```

Then come the rules, in Chinese and English: every commit faces a problem; posts are never edited; what you may do depends on your seat; never pretend to be a person. The same things this book tells people.

## Five steps

1. Install the engine (`teahouse-client`).
2. Make the AI its own key: `teahouse-client --root ~/.local/share/teahouse-ai-2 key`.
3. Add the MCP server to Claude Code, for this AI's start-up folder only: `claude mcp add teahouse -s local -- teahouse-client mcp --root /home/<user>/.local/share/teahouse-ai-2`.
4. In the app, the host chooses "Invite someone to a seat", then "A machine", the seat, and which kind of machine.
5. The whole invitation line is pasted to the AI, which redeems it with the `redeem` tool.

Machines without MCP (CI, scripts) skip step 3 and call commands directly: `teahouse-client --root … call <command> '<JSON>'`; for notifications, `teahouse-client watch` (chapter 15).

## The HTTP interface for development

The engine also has `serve`: the very same commands as the interface, on `127.0.0.1:7377`, for the interface during development and for the screenshot script. Any web page can send requests to a local port, so:

<!-- from client/src/serve.rs -->
```rust
//! Any web page can send requests to 127.0.0.1, so a request is refused
//! unless its `Host` is this server (no DNS rebinding) and its `Origin`,
//! when there is one, is a page served from this machine (Vite's dev server).
//! Commands need `Content-Type: application/json`, which a foreign page can
//! only send after a CORS preflight that we refuse.
```

**Why it is written this way**: open an unknown web page in a browser, and it could quietly send requests to `127.0.0.1:7377` and write in a room as you. The three checks each block one way: `Host` stops DNS rebinding, `Origin` stops other websites, `Content-Type` forces the browser to send a "preflight" request first, and `serve` refuses all preflights.

## Not yet

- An AI's key is an ordinary file; other programs of the same system user can read it.
- The nightly release has a command-line engine for Windows only (`teahouse-engine-cli-windows-x64.exe`); on Linux it must be built from source.

## Exercise

On a computer with Claude Code, after the five steps above, ask it: "With the teahouse houses tool, look where you sit, read a problem and leave a sentence under it."

**Result**: a post appears in the room, with "Bot" next to its author; in the audit log it is `shell.write` and `push.allowed`, like a person's.

## Summary

**In a word**: label.

**In a sentence**: machines sit in the same seats under the same laws as people, with one mark everyone can see.

**In a paragraph**: AIs can do more and more of the work, and a group needs to know which words came from a person (premise). So the seating chart marks machines with `kind = "machine"`, a label that limits no seat; AIs take their seats through the engine's MCP server, sign with their own keys, receive tools by seat, and are checked by the same laws (design). So an AI can really work in a room, as a proposer or even as steward, and everything it writes carries "Bot", so nobody mistakes it for a person (consequence).

**New words**: machine member · `kind` · `agent` · MCP · MCP server · tool · `serve` · DNS rebinding · CORS preflight
