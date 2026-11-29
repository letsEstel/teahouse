# Coda

Previous: [Releases](20-release.md) · Appendix: [Laws](a-laws.md)

Looking back over the twenty chapters, each answers the same question: **when does a sentence count?**

| | For a sentence to count, it must… | Chapter |
|---|---|---|
| 1 | Say which problem it faces | One `Problem:` line per commit (chapter 6) |
| 2 | Say who said it, and be impossible to forge | Device key signatures (chapters 5, 8) |
| 3 | Be said by someone entitled to say it, or go to someone entitled to decide | Seats and proposals (chapters 1, 6) |
| 4 | Be impossible to change quietly once said | A `main` that only moves forward, posts never edited (chapters 3, 8) |
| 5 | Not depend on one server staying alive | A copy for everyone, succession (chapters 11, 12) |
| 6 | Reach the people it concerns | An inbox computed from the history (chapter 15) |

"I think staggered parking could work", said in the group chat, meets none of the six: it faces no problem, is washed away by tens of thousands of messages within three months, and nobody can say whether it counts. The same sentence written into the room, as a commit under problem 0001, meets all six.

The courtyard from the preface can now answer its three questions: how far along is the parking? See the status of problem 0001 and its history. Which version of the plan is the latest? See `works/0001/` and its history. Who decides? See the seating chart.

All of Teahouse's code — the usher behind sshd, the inspector in the hook, the engine on every device — does only one thing: **turn a passing remark into a commit.**
