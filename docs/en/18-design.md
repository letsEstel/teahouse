# Chapter 18　Shape and colour

Previous: [The interface knows no git](17-app.md) · Next: [Three languages and the examples](19-i18n.md)

On the seats page, the host is a red square, the steward a yellow triangle, a guest a blue circle. Why both shape and colour? Would colour alone not do?

## One colour, one meaning

In the first version of the interface, red meant the host, the number of pending items, deletions in a diff, and occupied spaces on the parking map all at once. People could not tell them apart: is a red dot "the host" or "something is wrong"?

Since then the interface keeps one rule: **colour belongs to people.** Red, yellow and blue only tell host, steward and guest apart. Everything else — a problem's status, the count of things to do, additions and deletions in a diff — is expressed by lightness and shape. So whenever colour appears on screen, it is saying "who".

Shape is a second safeguard:

| Seat | Shape | Colour |
|---|---|---|
| Host | Square | Red |
| Steward | Triangle, with a thin ink outline | Yellow |
| Guest | Circle | Blue |
| Free seat | Ink-outlined circle | None |

Shape alone tells the three seats apart; so does colour alone. People who cannot tell red from green, a screenshot printed in black and white, a screen whose colours change in dark mode: none of them confuses the seats.

## How everything else is drawn

| Thing | Drawn as | Why not colour |
|---|---|---|
| Problem status | A bar: empty is unclaimed, half full in progress, full done | Colour is taken by people |
| Things to do | Paper-coloured digits on ink | Red is the host |
| Diffs | Additions marked by a solid ink line, deletions struck through in light ink | Blue is guests, red the host |
| Machine members | An ink-outlined box next to the name, reading "Bot" | A machine is not a kind of seat |
| File permissions | Pencil: may change directly; slanted arrow: a change becomes a proposal; lock: read only | What happens if I tap, at a glance |
| Loading | Square, triangle and circle outlines filled in turn | Ink only; if loading takes under 300 ms it never appears |

## Close reading

<!-- from app/src/lib/Shape.svelte -->
```svelte
  {#if role === 'host'}
    <rect x="1" y="1" width="18" height="18" fill="var(--red)" />
  {:else if role === 'steward'}
    <!-- 黄色本身在米白底上对比度不足：加一圈细墨线（任何尺寸都是 1px），颜色不变 -->
    <polygon points="10,1.6 19,18.6 1,18.6" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1" stroke-linejoin="miter" vector-effect="non-scaling-stroke" />
  {:else if role === 'guest'}
    <circle cx="10" cy="10" r="9" fill="var(--blue)" />
```

**What it does**: the whole interface draws seats with this one component. The host a square, the steward a triangle, a guest a circle.

**Why it is written this way**: yellow is too pale on the paper-coloured background. Changing the yellow would make it look less yellow; adding a 1-pixel ink outline keeps the colour and makes the triangle clear at any size. `vector-effect="non-scaling-stroke"` keeps the outline from growing thicker as the shape is enlarged.

The colours are defined at the top of `app/src/styles/base.css`:

<!-- from app/src/styles/base.css -->
```css
 *   --red / --yellow / --blue   只用于人：东家 / 伙计 / 客人。
```

("for people only: host / steward / guest".) The whole interface takes its colours only through these variables. Dark mode swaps only the paper and ink series; each of the three colours has a dark-mode value, with the **meaning** unchanged. Secondary text reaches a contrast of at least 4.5:1 against the background (WCAG AA); each value is noted next to its variable.

## A few more rules

- **One main action per page.** Buttons state the consequence, not the action's name: "Adopt into the room", not "Merge". A sentence beside it says what will happen.
- **No technical words in the interface.** No git, commit, branch or key; only room, problem, result, proposal, seat.
- **Motion only for changes of state.** Page fades 360 ms, taking a seat and adopting 520 ms, once each. When the system asks for reduced motion, everything stops.
- **Never a blank screen.** At any moment the screen says what is going on: reading, read, or not readable and why.
- **Type.** Chinese in Noto Sans SC, Latin and figures in Jost, both packaged with the app, no network needed.

## Not yet

Font sizes and spacing have no common variables yet; most are fixed inside the components.

## Exercise

Open the interface in a browser (chapter 17) and add `?theme=dark` to the address, then look at the seats page again.

**Result**: the three seats keep their shapes; the colours change to their dark-mode values, and red is still the host, yellow the steward, blue the guests. A screenshot of the page turned black and white still shows the host at a glance.

## Summary

**In a word**: one colour, one meaning.

**In a sentence**: colour says only "who"; everything else is said with lightness and shape.

**In a paragraph**: a screen has to say many things at once: who, in what state, what changed, what can I do (premise). So red, yellow and blue are kept for the three seats, paired with square, triangle and circle; status, reminders and diffs use only the lightness and shape of ink; each page has one main action whose button states its consequence (design). So colour means a person, and neither colour blindness, a black-and-white screenshot nor dark mode makes anyone misread a seat (consequence).

**New words**: semantic colour · lightness · contrast · WCAG AA · dark mode · primary action · consequence note
