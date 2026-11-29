// FakeBackend：把 src/data/ 里的假数据（三种语言）包装成 CLIENT-API 的形状。
// 用户内容按当前界面语言给出（真引擎里内容只有一种语言，界面不翻译它）。
// 写入命令只改内存里的副本，刷新页面就没了；读取永远是"本地"，所以同步状态恒为 synced。
import type * as A from './types'
import { houses as seed, type House as FHouse, type Problem as FProblem, type Work as FWork, type Event as FEvent, type Note as FNote, type Notice as FNotice } from '../data'
import { archive as fakeArchive, type AFile } from '../data/archive'
import { L, t, NOW, i18n, type Text } from '../i18n/index.svelte'

const store: FHouse[] = structuredClone(seed)
// 演示用的状态（截图和预览）：?fake=unsynced | offline | unseated | refuse
//   unsynced：有 2 处修改还没送出；offline：连不上 Relay；unseated：本机钥匙不在座位表上（已离座）；
//   refuse：之后的写入都被 Relay 拒绝；slow：写入要 3 秒才回来（服务器慢），并记下送出了几次（window.__fakeWrites）
//   history：茶屋上的历史被改过（0020）；historykept：成员选了留在旧版本
//   loading：茶馆读不回来（打开时的样子，0024）；loadpage：问题页读不回来；loadfail：问题页读不到
const demo = typeof location === 'undefined' ? '' : new URLSearchParams(location.search).get('fake') ?? ''
const lastSync = new Date(NOW.getTime() - 25 * 60_000).toISOString()
let synced: A.SyncState =
  demo === 'unsynced' ? { state: 'ahead', unpushed: 2, lastSync }
  : demo === 'offline' ? { state: 'offline', unpushed: 1, lastSync, message: 'ssh: connect to host relay.example.org port 22: Network is unreachable' }
  : { state: 'synced', unpushed: 0, lastSync: NOW.toISOString() }
if (demo === 'history' || demo === 'historykept') {
  synced = { ...synced, historyChanged: { dropped: 2, added: 1, files: ['works/0001/w7-photos-of-outside-cars.png.ref.md', 'talk/0001/20261017T221400Z-zhao.md', 'problems/0001-hard-to-find-a-parking-space.md'], kept: demo === 'historykept' } }
}
const unseated = demo === 'unseated'
/** 已离座时，引擎给的 me 是空字符串 */
const meOf = (h: FHouse) => (unseated ? '' : h.me)
const iso = (s: string) => (s.length === 10 ? `${s}T09:00:00Z` : new Date(s).toISOString())
const text = (s: string): Text => ({ zh: s, en: s, de: s })
const ok = <T>(data: T): A.Result<T> => ({ ok: true, data })
const fail = (code: A.ApiError['code'], message: string): A.Result<never> => ({ ok: false, error: { code, message } })
const find = (id: string) => store.find((h) => h.id === id)
/** 假数据里"上传"的文件：stageFile 的键、新附件的 id → 浏览器里的 object URL */
export const fakeStaged = new Map<string, string>()
const fakeInbox: A.Notification[] = [
  { id: 'n1', house: 'wutong', kind: 'mention', by: 'zhao', title: '0001 下的留言', when: '2026-10-18T19:55:00Z', problem: '0001', post: 'talk/0001/x.md' },
  { id: 'n2', house: 'wutong', kind: 'proposal', by: 'sun', title: '补充 2 号楼窗下实测气味记录', when: '2026-10-16T21:00:00Z', problem: '0002', proposal: 'p2' },
  { id: 'n3', house: 'wutong', kind: 'notice', by: 'zhou', title: '10 月 25 日（周六）上午院内大扫除', when: '2026-10-16T10:00:00Z', notice: 'b1' },
]
let fakeAdded = 0
// 一人多设备：假数据里的配对码，和"我的设备"
const PAIR_CODE = 'TH-PA1R-7Q3M-XK9D-2WFE'
const myDevices: A.DeviceInfo[] = [
  { name: '', fingerprint: 'SHA256:q3Vb1m9Lx0fake/this+device', added: '2026-08-01T09:00:00Z', thisDevice: true },
  { name: '手机', fingerprint: 'SHA256:Zt8wQ2kfake/phone+device', added: '2026-10-19T21:30:00Z', thisDevice: false },
]
if (demo === 'onedevice') myDevices.pop()

// ---- 文件路径（成果、提案改动里的 id 就是路径）----
const slug = (s: string) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'x'
const ext = (k: FWork['kind']) => (k === 'image' ? 'png.ref.md' : k === 'file' ? 'pdf.ref.md' : k === 'table' ? 'csv' : k === 'link' ? 'link.md' : 'md')
export const workPath = (p: string, w: FWork) => `works/${p}/${w.id}-${slug(w.title.en)}.${ext(w.kind)}`

// 表格：假数据里用空格或全角空格对齐，转成 CSV
const cells = (row: string) => row.trim().split(/\s{2,}|　+/)
const csv = (rows: string[]) => rows.map((r) => cells(r).map((c) => (/[",]/.test(c) ? `"${c.replace(/"/g, '""')}"` : c)).join(',')).join('\n')

function workText(w: FWork): string | undefined {
  if (w.kind === 'image' || w.kind === 'file') return undefined
  if (w.lines) return w.kind === 'table' ? csv(w.lines.map(L)) : w.lines.map(L).join('\n')
  if (w.preview && 'excerpt' in w.preview) return L(w.preview.excerpt)
  return undefined
}

function toWork(p: FProblem, w: FWork, file?: AFile): A.Work {
  return {
    id: workPath(p.id, w),
    kind: w.kind,
    title: L(w.title),
    by: w.by,
    when: iso(w.when),
    size: file?.size ?? 0,
    text: workText(w),
    note: w.note ? L(w.note) : undefined,
    url: w.url,
    blob: w.kind === 'image' ? { hash: `sha256:fake-${w.id}`, type: 'image/png', cached: true }
      : w.kind === 'file' ? { hash: `sha256:fake-${w.id}`, type: 'application/pdf', cached: false } : undefined,
  }
}

// ---- 动作 ----
// 合同 1.4：title 是提交说明的第一行，也就是界面上直接显示的那句话。
// 假数据按当前界面语言生成这句话（真引擎里是作者写下或引擎生成的原话）。
function toEvent(e: FEvent, problem?: string): A.Event {
  const ref = e.ref ? L(e.ref) : ''
  const base = { by: e.by, when: iso(e.when), problem }
  switch (e.act) {
    case 'addWork': return { ...base, act: 'add-work', title: t('ev.addWork', { ref }) }
    case 'update': return { ...base, act: 'update-work', title: t('ev.update', { ref }) }
    case 'merge': return { ...base, act: 'adopt', title: t('ev.merge', { ref }) }
    case 'propose': return { ...base, act: 'propose', title: t('ev.propose', { ref }) }
    case 'open': return { ...base, act: 'open-problem', title: t('ev.open') }
    case 'openProblem': return { ...base, act: 'open-problem', title: t('ev.openProblem', { ref }) }
    case 'markActive': return { ...base, act: 'set-status', status: 'active', title: t('ev.markActive') }
    case 'markSolved': return { ...base, act: 'set-status', status: 'solved', title: t('ev.markSolved') }
  }
}

// 留言：数组顺序就是进入茶馆的先后。进入时间不早于前一条（离线写的那条晚到了）
function toNotes(ns: FNote[], dir: string): A.Note[] {
  let last = ''
  return ns.map((n) => {
    const written = iso(n.when)
    const when = written < last ? new Date(new Date(last).getTime() + 60_000).toISOString() : written
    last = when
    const atts = n.attachments?.map((a) => ({ id: a.id, kind: a.kind, title: a.title, by: n.by, when: written, size: 0, blob: { hash: `sha256:fake-${a.id}`, type: a.kind === 'image' ? 'image/png' : 'application/octet-stream', cached: true } }))
    return { id: `${dir}/${written.replace(/[-:]/g, '').slice(0, 15)}Z-${n.by}.md`, by: n.by, text: L(n.text), when, writtenAt: written, ...(atts?.length ? { attachments: atts } : {}) }
  })
}
const toNotice = (n: FNotice): A.Notice => ({ id: n.id, by: n.by, title: L(n.title), text: L(n.text), when: iso(n.when), replies: toNotes(n.replies, `talk/board/${n.id}`) })

function summary(h: FHouse, p: FProblem): A.ProblemSummary {
  return {
    id: p.id, title: L(p.title), summary: L(p.summary), status: p.status, by: p.by, owner: p.owner,
    opened: iso(p.opened), updated: iso(p.updated),
    workCount: p.works.length || (p.workCount ?? 0),
    pendingProposals: h.proposals.filter((x) => x.problem === p.id).length,
  }
}

function toHouse(h: FHouse): A.House {
  return {
    id: h.id, name: L(h.name), signboard: L(h.sign), founded: iso(h.founded), capacity: 15,
    me: meOf(h),
    members: h.members.map((m) => ({ id: m.id, name: L(m.name), role: m.role, joined: iso(m.joined), kind: m.kind, agent: m.agent })),
    problems: h.problems.map((p) => summary(h, p)),
    recent: h.recent.map((e) => toEvent(e, e.problem)),
    proposals: h.proposals.map((x) => ({
      id: x.id, title: L(x.title), by: x.by, problem: x.problem, when: iso(x.when),
      reason: x.reason ? L(x.reason) : undefined,
      files: x.files.map((f) => ({
        path: `works/${x.problem}/${slug(f.title.en)}.${f.kind === 'table' ? 'csv' : 'md'}`,
        title: L(f.title), kind: f.kind, change: 'modify' as const,
        lines: f.lines.map((l) => ({ kind: l.kind, text: L(l.text) })),
      })),
      notes: toNotes(x.notes ?? [], `talk/proposals/${x.by}/${x.id}`),
    })),
    decided: h.decided.map((d, i) => ({ id: `d${i}`, title: L(d.title), by: d.by, result: d.result === 'merged' ? 'adopted' : 'declined', when: iso(d.when) })),
    board: h.board.map(toNotice),
    sync: synced,
  }
}

function toProblem(h: FHouse, p: FProblem): A.Problem {
  const files = fakeArchive(h)
  return {
    ...summary(h, p),
    body: p.body.map((b) => ({ heading: L(b.heading), text: L(b.text) })),
    works: p.works.map((w) => toWork(p, w, files.find((f) => f.work === w))),
    events: [...p.events].reverse().map((e) => toEvent(e, p.id)),
    notes: toNotes(p.notes ?? [], `talk/${p.id}`),
  }
}

// ---- 档案：节点、原始文件文本、来历 ----
const fileId = (h: FHouse, f: AFile) => (f.work ? workPath(f.problem, f.work) : f.path)

// label 只放用户写的内容（合同第 3 节）；"问题说明""成员表"这类固定用语由界面翻译
function nodeOf(h: FHouse, f: AFile): A.ArchiveNode {
  const name = (id: string) => L(h.members.find((m) => m.id === id)!.name)
  const stamp = (s: string) => new Date(s).toISOString().slice(0, 16).replace('T', ' ')
  const label =
    f.kind === 'problem' ? `${f.problem} · ${L(f.problemRef!.title)}`
    : f.kind === 'notice' ? L(f.notice!.title)
    : f.kind === 'note' ? `${name(f.note!.by)} · ${stamp(f.note!.when)}`
    : f.kind === 'members' ? undefined
    : L(f.work!.title)
  return { id: fileId(h, f), label, kind: f.kind, problem: f.problem, size: f.size }
}

function tree(h: FHouse, view: 'dirs' | 'problems'): A.ArchiveNode {
  const files = fakeArchive(h)
  const pl = (id: string) => `${id} · ${L(h.problems.find((p) => p.id === id)!.title)}`
  const leaves = (pred: (f: AFile) => boolean, _inProblem = false) => files.filter(pred).map((f) => nodeOf(h, f))
  const dir = (id: string, label: string, children: A.ArchiveNode[], code?: A.ArchiveNode['dir']): A.ArchiveNode => (code ? { id, dir: code, kind: 'dir', children } : { id, label, kind: 'dir', children })
  const meta = dir('.teahouse', t('archive.meta'), leaves((f) => f.kind === 'members'), 'meta')
  if (view === 'dirs') {
    return dir('root', h.id, [
      dir('problems', t('archive.problems'), leaves((f) => f.kind === 'problem'), 'problems'),
      dir('works', t('archive.works'), h.problems.filter((p) => p.works.length).map((p) => dir(`works/${p.id}`, pl(p.id), leaves((f) => !!f.work && f.problem === p.id))), 'works'),
      dir('board', t('archive.board'), leaves((f) => f.kind === 'notice'), 'board'),
      dir('talk', t('archive.talk'), [
        ...h.problems.filter((p) => p.notes?.length).map((p) => dir(`talk/${p.id}`, pl(p.id), leaves((f) => f.kind === 'note' && f.problem === p.id))),
        ...h.board.filter((n) => n.replies.length).map((n) => dir(`talk/board/${n.id}`, t('archive.noticePrefix', { title: L(n.title) }), leaves((f) => f.kind === 'note' && f.notice?.id === n.id))),
      ], 'talk'),
      meta,
    ])
  }
  return dir('root', h.id, [
    ...h.problems.map((p) => dir(`p/${p.id}`, pl(p.id), leaves((f) => f.problem === p.id, true))),
    dir('pboard', t('archive.board'), h.board.flatMap((n) => [
      ...leaves((f) => f.kind === 'notice' && f.notice!.id === n.id),
      ...leaves((f) => f.kind === 'note' && f.notice?.id === n.id, true),
    ]), 'board'),
    meta,
  ])
}

/** 文件原文，格式照 CLIENT-API 第 1 节 */
function rawText(h: FHouse, f: AFile): string | undefined {
  if (f.kind === 'problem') {
    const p = f.problemRef!
    return [
      '---', `title: ${L(p.title)}`, `status: ${p.status}`, '---',
      L(p.summary),
      ...p.body.flatMap((b) => ['', `## ${L(b.heading)}`, L(b.text)]),
    ].join('\n')
  }
  if (f.kind === 'notice') return ['---', `title: ${L(f.notice!.title)}`, '---', L(f.notice!.text)].join('\n')
  if (f.kind === 'note') return L(f.note!.text)
  if (f.kind === 'members') {
    return h.members.map((m) => [`[[member]]`, `id = "${m.id}"`, `name = "${L(m.name)}"`, `role = "${m.role}"`, `joined = ${m.joined}`].join('\n')).join('\n\n')
  }
  const w = f.work!
  if (w.kind === 'table') return w.lines ? csv(w.lines.map(L)) : undefined
  // 图片不进 git，只有一份引用文件（CLIENT-API 1.6）
  if (w.kind === 'image') return ['---', `title: ${L(w.title)}`, `blob: sha256:fake-${w.id}`, `size: ${f.size}`, 'type: image/png', '---', ...(w.note ? [L(w.note)] : [])].join('\n')
  // 附件：引用文件里记着真正的大小（2.3 MB），git 里只有这几行
  if (w.kind === 'file') return ['---', `title: ${L(w.title)}`, `blob: sha256:fake-${w.id}`, 'size: 2457600', 'type: application/pdf', '---'].join('\n')
  const body = workText(w)
  const fm = ['---', `title: ${L(w.title)}`, ...(w.kind === 'plan' ? ['kind: plan'] : []), ...(w.note ? [`note: ${L(w.note)}`] : []), '---']
  return [...fm, body ?? ''].join('\n')
}

function history(h: FHouse, f: AFile): A.HistoryEntry[] {
  const name = (id: string) => L(h.members.find((m) => m.id === id)!.name)
  // title 是提交说明的原话（合同 1.4），假数据按当前语言生成
  return f.history.map((e) => {
    const [act, title]: [A.Act, string] =
      e.act === 'add' ? [f.kind === 'note' ? 'note' : f.kind === 'notice' ? 'notice' : f.kind === 'problem' ? 'open-problem' : 'add-work', f.kind === 'problem' ? t('ev.open') : t('archive.act.add')]
      : e.act === 'update' ? ['update-work', t('archive.act.update')]
      : e.act === 'merge' ? ['adopt', t('archive.act.merge')]
      : e.act === 'open' ? ['open-problem', t('ev.open')]
      : e.act === 'seat' ? ['seat', t('archive.act.seat', { name: name(e.who!) })]
      : ['set-status', t(e.act === 'markSolved' ? 'ev.markSolved' : 'ev.markActive')]
    const status: A.Status | undefined = e.act === 'markSolved' ? 'solved' : e.act === 'markActive' ? 'active' : undefined
    return { by: e.by, when: iso(e.when), act, problem: e.problem, title, status, diff: e.diff?.map((d) => ({ kind: d.kind, text: L(d.text) })) }
  })
}

// ---- 命令 ----
type Handlers = { [C in A.Command]: (args: A.Args<C>) => A.Result<A.Returns<C>> }

const written = (becameProposal = false): A.Result<A.WriteResult> => ok({ commit: 'local', sync: synced, becameProposal })

const handlers: Handlers = {
  houses: () => ok(store.map((h) => ({
    id: h.id, name: L(h.name), me: meOf(h), myRole: h.members.find((m) => m.id === h.me)!.role,
    seats: h.members.length, pendingProposals: h.proposals.length, unread: fakeInbox.filter((n) => n.house === h.id).length, sync: synced,
  }))),
  house: ({ house }) => {
    const h = find(house)
    return h ? ok(toHouse(h)) : fail('not_found', `no house ${house}`)
  },
  problem: ({ house, problem }) => {
    const h = find(house)
    const p = h?.problems.find((x) => x.id === problem)
    return h && p ? ok(toProblem(h, p)) : fail('not_found', `no problem ${problem}`)
  },
  archive: ({ house, view }) => {
    const h = find(house)
    return h ? ok(tree(h, view)) : fail('not_found', `no house ${house}`)
  },
  file: ({ house, id }) => {
    const h = find(house)
    const f = h && fakeArchive(h).find((x) => fileId(h, x) === id)
    if (!h || !f) return fail('not_found', `no file ${id}`)
    return ok({ node: nodeOf(h, f), text: rawText(h, f), history: history(h, f) })
  },
  // 假数据里只有车位图是"图片"，界面认得这个特殊地址
  blob: ({ id }) => (fakeStaged.has(id) ? ok(fakeStaged.get(id)!) : id.includes('/w1-') ? ok('fake:parking') : id.includes('/w11-') ? ok('data:application/pdf;base64,JVBERi0xLjQKJSVFT0YK') : fail('not_found', 'no blob in M0')),
  export: ({ house }) => ok(`/storage/emulated/0/Download/Teahouse/${house}-20261018`),
  sync: () => {
    // 演示：同步一次就送出了积压的修改（离线时仍然离线）
    if (synced.state !== 'offline') synced = { state: 'synced', unpushed: 0, lastSync: NOW.toISOString() }
    return ok(synced)
  },
  join: () => fail('offline', 'M0 has no relay'),

  removeNote: ({ house, id }) => {
    const h = find(house)
    if (!h) return fail('not_found', house)
    const me = h.members.find((m) => m.id === h.me)
    if (!me || me.role === 'guest') return fail('forbidden', 'only the host and the steward can remove notes')
    const lists = [...h.problems.map((p) => [p.notes ?? [], `talk/${p.id}`] as const), ...h.board.map((n) => [n.replies, `talk/board/${n.id}`] as const), ...h.proposals.map((x) => [x.notes ?? [], `talk/proposals/${x.by}/${x.id}`] as const)]
    for (const [list, dir] of lists) {
      const i = toNotes(list, dir).findIndex((n) => n.id === id)
      if (i >= 0) { list.splice(i, 1); return written() }
    }
    return fail('not_found', id)
  },
  note: ({ house, problem, notice, proposal, text: s, attachments = [] }) => {
    const h = find(house)
    if (!h) return fail('not_found', house)
    if (!s.trim() && !attachments.length) return fail('invalid', 'empty note')
    // 附件（引擎 #117）：放在和留言同名的目录里；正文里的 (<fromPath>) 换成附件的地址
    const x = proposal ? h.proposals.find((q) => q.id === proposal) : undefined
    const dir = proposal ? `talk/proposals/${x?.by}/${proposal}` : notice ? `talk/board/${notice}` : `talk/${problem}`
    const base = `${dir}/${NOW.toISOString().replace(/[-:]/g, '').slice(0, 15)}Z-${h.me}`
    let body = s
    const atts = attachments.map((a) => {
      const name = a.name ?? a.fromPath.split('/').pop() ?? 'file'
      const id = `${base}/${name}.ref.md`
      const url = fakeStaged.get(a.fromPath)
      if (url) fakeStaged.set(id, url)
      body = body.split(`(${a.fromPath})`).join(`(${id})`)
      return { id, kind: (/\.(png|jpe?g|gif|webp|heic)$/i.test(name) ? 'image' : 'file') as 'image' | 'file', title: name.replace(/\.[^.]+$/, '') }
    })
    const n: FNote = { by: h.me, when: NOW.toISOString(), text: text(body), ...(atts.length ? { attachments: atts } : {}) }
    if (proposal) {
      const x = h.proposals.find((q) => q.id === proposal)
      if (!x) return fail('not_found', proposal)
      ;(x.notes ??= []).push(n)
    } else if (notice) h.board.find((x) => x.id === notice)?.replies.push(n)
    else {
      const p = h.problems.find((x) => x.id === problem)
      if (!p) return fail('not_found', `${problem}`)
      ;(p.notes ??= []).push(n)
    }
    return written()
  },
  postNotice: ({ house, title, text: s }) => {
    const h = find(house)
    if (!h) return fail('not_found', house)
    const me = h.members.find((m) => m.id === h.me)!
    if (me.role === 'guest') return written(true)
    h.board.unshift({ id: `b${h.board.length + 1}`, by: h.me, when: NOW.toISOString(), title: text(title), text: text(s), replies: [] })
    return written()
  },
  propose: ({ house }) => (find(house) ? ok({ commit: 'local', sync: synced, id: 'p-new' }) : fail('not_found', house)),
  // 采纳、不采纳、撤回：M0 只在界面上表示，不改假数据（演示时可以"撤回决定"）
  withdraw: () => written(),
  adopt: () => written(),
  decline: () => written(),
  openProblem: () => written(),
  setStatus: ({ house, problem, status, owner }) => {
    const p = find(house)?.problems.find((x) => x.id === problem)
    if (!p) return fail('not_found', `${problem}`)
    p.status = status
    if (owner !== undefined) p.owner = owner || undefined
    return written()
  },
  updateNotice: ({ house }) => {
    const h = find(house)
    if (!h) return fail('not_found', house)
    return written(h.members.find((m) => m.id === h.me)!.role === 'guest')
  },
  updateProblem: ({ house, problem, title }) => {
    const h = find(house)
    const p = h?.problems.find((x) => x.id === problem)
    if (!h || !p) return fail('not_found', `${problem}`)
    if (h.members.find((m) => m.id === h.me)!.role === 'guest') return written(true)
    if (title) p.title = text(title)
    return written()
  },
  // 图片：假数据把选中的文件留在内存里（stageFile 放进 fakeStaged），blob 再取回来
  addWork: ({ problem, kind, title, fromPath }) => {
    if (kind !== 'image' || !fromPath) return written()
    const id = `works/${problem}/new-${++fakeAdded}-${title}.png.ref.md`
    const url = fakeStaged.get(fromPath)
    if (url) fakeStaged.set(id, url)
    return ok({ commit: 'local', sync: synced, id })
  },
  updateWork: () => written(),
  seat: () => written(),
  // 邀请：给出的是一整串"邀请码@Relay 地址"，粘贴时界面能一并认出地址（已在 PR 里提出）
  invite: () => ok('TH-7KQ2-M9XF-3RDP-WC5L@relay.teahouse.example'),
  // 入座：假数据里让你作为客人坐进梧桐里
  // 假数据：东家在这张邀请里替对方写了名字
  inviteInfo: ({ code }) => ok(code.toUpperCase() === 'TH-7KQ2-M9XF-3RDP-WC5L' ? { name: L({ zh: '林小满', en: 'Lin Xiaoman', de: 'Lin Xiaoman' }) } : {}),
  // 历史被改时的两个选择（0020）：接受就清掉提示；留在旧版本就标上 kept，提示换一种说法
  acceptHistory: () => { const { historyChanged: _, ...rest } = synced; synced = rest; return ok(synced) },
  keepHistory: () => { if (synced.historyChanged) synced = { ...synced, historyChanged: { ...synced.historyChanged, kept: true } }; return ok(synced) },
  // 收件箱（0026）：梧桐里有几条没看过的新动静，演示用；其他茶摊子没有
  inbox: ({ house }) => ok(fakeInbox.filter((n) => !house || n.house === house)),
  markSeen: ({ house, ids }) => { for (let i = fakeInbox.length - 1; i >= 0; i--) if (fakeInbox[i].house === house && (!ids || ids.includes(fakeInbox[i].id))) fakeInbox.splice(i, 1); return ok(null) },
  rename: ({ house, name, member }) => {
    const h = find(house)
    const m = h?.members.find((x) => x.id === (member ?? h.me))
    if (!h || !m) return fail('not_found', 'no such member')
    if (h.members.some((x) => x !== m && L(x.name).toLowerCase() === name.toLowerCase())) {
      return { ok: false, error: { code: 'relay_refused', message: 'name taken', reasons: ['someone here already has that name / 这个名字已经有人用了'] } }
    }
    m.name = text(name)
    return ok(m.id)
  },
  redeem: ({ code, name = '' }) => {
    if (!/^TH(-[0-9A-Z]{4}){4}$/i.test(code)) return fail('invalid', `not an invitation code: ${code}`)
    // 配对码：这台设备加入"另一台设备"所在的全部茶馆，座位不变
    if (code.toUpperCase() === PAIR_CODE) {
      myDevices.push({ name, fingerprint: 'SHA256:fake-new-device', added: NOW.toISOString(), thisDevice: false })
      const h = find('wutong')!
      return ok({ id: h.id, name: L(h.name), me: meOf(h), myRole: h.members.find((m) => m.id === h.me)!.role, seats: h.members.length, pendingProposals: h.proposals.length, sync: synced })
    }
    const h = find('wutong')!
    if (h.members.length >= 15) return { ok: false, error: { code: 'relay_refused', message: 'no free seat', reasons: ['the room is full (15 seats) / 包厢满座了'] } }
    const id = `new${h.members.length + 1}`
    h.members.push({ id, name: text(name), role: 'guest', joined: NOW.toISOString() })
    h.me = id
    return ok({ id: h.id, name: L(h.name), me: id, myRole: 'guest', seats: h.members.length, pendingProposals: h.proposals.length, sync: synced })
  },
  purgeBlob: () => written(),
  // 一人多设备（docs/zh/09-invite.md）：假数据里你有两台设备，这台是第一台
  pair: () => ok(`${PAIR_CODE}@relay.teahouse.example`),
  devices: () => ok(myDevices.map((d) => ({ ...d }))),
  unpair: ({ device }) => {
    const d = myDevices.find((x) => x.name === device || x.fingerprint === device)
    if (!d) return fail('not_found', `no device ${device}`)
    if (d.thisDevice || myDevices.length === 1) return fail('forbidden', 'cannot remove this device or the last one')
    myDevices.splice(myDevices.indexOf(d), 1)
    return ok(store.map((h) => h.id))
  },
}

const writes: A.Command[] = ['openProblem', 'setStatus', 'updateProblem', 'updateNotice', 'addWork', 'updateWork', 'note', 'removeNote', 'postNotice', 'propose', 'withdraw', 'adopt', 'decline', 'seat', 'rename', 'purgeBlob']
// 演示"被拒绝"：Relay 的理由原样转达（docs/zh/a-laws.md的口吻）
const refused: A.Result<never> = {
  ok: false,
  error: {
    code: 'relay_refused',
    message: 'the relay refused the push',
    reasons: [
      'commit 3f2a91c: signature does not match any key in members.toml / 签名和座位表上的钥匙对不上',
      'talk/0001/20261018T201000Z-chen.md: stamp is more than 10 minutes ahead of the relay clock (rule 12) / 留言的时间比 Relay 的时钟快了 10 分钟以上（第 12 条）',
    ],
  },
}

export const fakeBackend = {
  kind: 'fake' as const,
  async call<C extends A.Command>(cmd: C, args: A.Args<C>): Promise<A.Result<A.Returns<C>>> {
    if (demo === 'refuse' && writes.includes(cmd)) return refused as A.Result<A.Returns<C>>
    if (demo === 'slow' && (writes.includes(cmd) || ['invite', 'redeem', 'pair', 'unpair'].includes(cmd as string))) {
      const w = window as unknown as { __fakeWrites?: string[] }
      ;(w.__fakeWrites ??= []).push(cmd)
      await new Promise((r) => setTimeout(r, 3000))
    }
    if ((demo === 'loading' && cmd === 'houses') || (demo === 'loadpage' && cmd === 'problem')) return new Promise(() => {})
    if (demo === 'loadfail' && cmd === 'problem') return fail('internal', 'engine: connection refused (127.0.0.1:7377)')
    if (synced.historyChanged && writes.includes(cmd)) return fail('history_changed', 'the relay history changed; choose acceptHistory or keepHistory first')
    if (unseated && writes.includes(cmd)) return fail('not_a_member', 'this device has no seat in the teahouse')
    return (handlers[cmd] as (a: A.Args<C>) => A.Result<A.Returns<C>>)(args)
  },
  /** 只给截图和导出脚本用：直接拿到某间茶馆的 API 形状 */
  houseIds: () => store.map((h) => h.id),
}
