# Teahouse

*Architecture No. 1 in Rust, Op. 1*

<p align="center">
  <img src="docs/screenshots/en/1-seats.jpg" alt="Seats: Wutong Lane No. 3, a neighbourhood room (example data)" width="49%">
  <img src="docs/screenshots/en/2-notices.jpg" alt="Notice board with replies (example data)" width="49%">
</p>
<p align="center">
  <img src="docs/screenshots/en/3-proposal.jpg" alt="A proposal: see exactly what changes, then adopt it or not (dark mode)" width="98%">
</p>
<p align="center">
  <img src="docs/screenshots/en/4-phone-band.jpg" alt="Phone: the seats of The Old Laces, a band" width="32%">
  <img src="docs/screenshots/en/5-phone-lab.jpg" alt="Phone: a problem in the Droplet Paper Group" width="32%">
</p>

v0.1 · *Anji* (安吉白茶)

**English** · [中文](README.zh.md) · [Deutsch](README.de.md)

## Preface

Wutong Lane No. 3 is a courtyard with forty-two households, fifty-seven cars and forty-two parking spaces. For the parking, the residents started a group chat. Three months later it held tens of thousands of messages and could not answer three questions: how far along is the parking? Of that plan for staggered parking, which version is the latest? Who decides?

The chat did nothing wrong. A chat is a timeline; new messages push old ones away, and nothing stays put. Getting something done needs three other things: a list of problems everyone can see, a place where results are kept, and rules agreed in advance.

Teahouse provides all three. A group opens a **room** in Teahouse, with at most fifteen seats, and sits down to get one thing done. Every entry in the room must say which problem it faces and is signed by the device that wrote it. Who may write directly and who may only propose is decided by the seat and enforced by the server.

Every member's device holds the room's complete history. The server can be switched off; the room remains.

### Seats

The **host** may change anything, including the seating chart: who sits in the room, and in which seat.

The **steward** writes problems, results and notices directly, and adopts or declines other people's proposals. The steward is also the heir: if the host's server is gone, the steward reopens the room from their own copy.

A **guest** reads everything and may post. To add or change anything else, a guest submits a proposal, which the host or the steward adopts or declines. Both outcomes stay in the history.

A seat may be held by a person or by a machine (an AI, a script that builds the apps). A machine is marked "Bot" wherever it appears; what it may do is decided by its seat, as for a person.

### Principles

- **Nothing is rewritten.** The history only grows. Every change is a new entry; nobody, the host included, can alter or erase an earlier one.
- **Authority comes from the seating chart.** The server judges every write by the chart as it stood **before** that write, so no write can promote its own author.
- **Identity stays on the device.** Each device generates its own key, and the key never leaves it. There are no accounts and no passwords.

## Status

Teahouse is in early testing. It runs on Android and Windows, with a server on Linux. Content is not yet encrypted: whoever runs the server can read everything in its rooms, so the server should belong to someone the members trust. Keep a copy of anything important elsewhere.

## Getting started

**To join a room**, install the app, choose *Join a room* and paste the whole invitation you received (`TH-XXXX-XXXX-XXXX-XXXX@address`).

**To open a room**, install a house (the relay) on a Linux server and add `--found`; see [chapter 2](docs/en/02-open.md). The installer prints a founding invitation; whoever redeems it becomes the host.

**To look first**, choose *Look around the Walnut Garden first* in the app. Its stalls are fictional and stay on your device.

## Download

Built automatically from the latest code:

- Android: [teahouse-android-arm64.apk](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-android-arm64.apk)
- Windows: [teahouse-windows-x64-setup.exe](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-windows-x64-setup.exe)
- Server (Linux): [teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz)
- All files: [Releases → nightly](https://github.com/letsEstel/teahouse/releases/tag/nightly)

## The book

This README is the preface of a book. The book has two paths.

| You are | Read | Afterwards you can |
|---|---|---|
| Someone who wants to use Teahouse or open a room | Part one | Tell host, steward and guest apart; open a room yourself, invite people, raise the first problem |
| Someone who wants to read or change the code | Chapter 3, then parts two to five | Find every idea of a chapter in the code, and change it without breaking a law |

Each chapter starts from a question and a concrete scene, then gives the definitions, then reads two or three passages of real code, and ends with an exercise and its result. Every quoted passage names its file; `python3 scripts/check-book.py` checks that each one is still there, word for word.

**Part one: Taking a seat**

1. [Three kinds of seat](docs/en/01-seats.md): when the host is gone, what happens to the room?
2. [Opening a room](docs/en/02-open.md): the cheapest server and a few commands — is that enough?
3. [The life of a post](docs/en/03-a-post.md): after you tap "Write it into the room", whose hands does the post pass through?

**Part two: The laws (`core/`)**

4. [The seating chart](docs/en/04-chart.md): why does its parser refuse rather than guess?
5. [Keys and fingerprints](docs/en/05-keys.md): with no password, how does the house know you are you?
6. [Who may touch which file](docs/en/06-rules.md): a guest edits someone's post — on which line is it stopped?

**Part three: The gatekeeper (`relay/`)**

7. [Doorman and usher](docs/en/07-gate.md): a key nobody knows knocks at the door — what happens?
8. [Inspecting the goods](docs/en/08-hook.md): why can a push not be judged by the chart it brings along?
9. [Invitations and pairing](docs/en/09-invite.md): how long would it take to guess an invitation code?
10. [Ledger and store](docs/en/10-store.md): why do pictures stay out of git?
11. [Succession](docs/en/11-succession.md): the server is gone — how does the steward carry on?

**Part four: The engine (`client/`)**

12. [The local copy](docs/en/12-copy.md): offline, why can you still read the whole history?
13. [Local first](docs/en/13-write.md): while a post cannot be sent, where is it?
14. [Syncing](docs/en/14-sync.md): why is the same server taken for an impostor from another computer?
15. [Inbox and taking it all with you](docs/en/15-inbox.md): with no push service, where do notifications come from?
16. [Machine members](docs/en/16-machines.md): when an AI takes a seat, what is different from a person?

**Part five: The interface (`app/`)**

17. [The interface knows no git](docs/en/17-app.md): why does it speak to the engine through one opening only?
18. [Shape and colour](docs/en/18-design.md): why are the three seats a square, a triangle and a circle?
19. [Three languages and the examples](docs/en/19-i18n.md): when a translation is missing, who notices?
20. [Releases](docs/en/20-release.md): why would a new signing key force everyone to take their seat again?

[Coda](docs/en/21-coda.md) · Appendices: [Laws](docs/en/a-laws.md) · [Commands](docs/en/b-commands.md) · [Audit events](docs/en/c-audit.md) · [Glossary](docs/en/d-glossary.md) · [Known issues](docs/en/e-known.md) · [Design record](docs/en/f-records.md)

## License

Teahouse is released under the [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Anyone may use, modify and redistribute it. Whoever offers a modified version to others as a service, including by running a house, must make the modified source code available to its users.
