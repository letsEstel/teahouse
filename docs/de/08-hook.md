# Kapitel 8　Die Warenprüfung

Zurück: [Pförtner und Platzanweiser](07-gate.md) · Weiter: [Einladungen und Kopplung](09-invite.md)

Der Sitzplan liegt im Raum, neben den Beiträgen und Plänen, und auch er kommt per Push. Nach welchem Sitzplan ist also ein Push zu beurteilen, der den Sitzplan ändert: nach dem davor oder nach dem, den er mitbringt?

## Drei Versuche der Gehilfin Zhou Xiaoman

**Erstens**: Sie setzt im Sitzplan ihren eigenen Platz auf Gastgeber und pusht. Nach dem mitgebrachten Sitzplan ist sie schon Gastgeberin, die Gastgeberin darf alles ändern, und der Push ist rechtmäßig.

Nur eine Art zu urteilen lässt einen Push nicht für sich selbst bürgen: **nach dem Sitzplan vor dem Push**. Vor dem Push ist sie Gehilfin, eine Gehilfin darf den Sitzplan nicht anfassen: abgelehnt.

**Zweitens**: Sie pusht stattdessen zwei Commits: Der erste macht sie zur Gastgeberin, der zweite macht es rückgängig. Vor und nach dem Push ist der Sitzplan gleich.

Beide Commits werden je zweimal abgelehnt: `Problem: meta` ist nur für den Gastgeber, und eine Gehilfin darf `.teahouse/members.toml` nicht anfassen. Der Prüfer schaut nicht auf den Unterschied zwischen vorher und nachher, sondern **auf jeden Commit**. Die Geschichte wächst nur: Einmal hereingelassen, bliebe ein gefälschter Sitzplan für immer in der Geschichte des Raums, und wer diesen Commit auscheckt, sähe Zhou Xiaoman als Gastgeberin.

**Drittens**: Sie pusht ein normales Ergebnis, zusammen mit einem Tag `refs/tags/bad`. Der Tag wird abgelehnt, und das normale Ergebnis kam ebenfalls nicht hinein: `main` steht auf dem Relay noch bei `7d10256`, bei ihr schon bei `3e7691c`. Ein Fehler irgendwo in einem Push macht **den ganzen Push** nichtig.

Alle drei wurden wirklich auf einem Test-Relay gepusht.

## Die Reihenfolge der Prüfung

Kommt ein Push beim Hook an, wird in dieser Reihenfolge geprüft. Scheitert etwas, ist der ganze Push nichtig:

| | Prüft | Wo |
|---|---|---|
| 1 | Der Push kam durch die Shell des Relays (die Variablen sind da) | Anfang von `pre_receive`, Kapitel 3 |
| 2 | Wer pusht, steht auf dem Sitzplan **vor** dem Push | Ebenda, `members_at(&git, MAIN_REF)` |
| 3 | Höchstens 64 Zweig-Aktualisierungen | `pre_receive` |
| 4 | Jeder Zweig: rechtmäßiger Name, deiner (erstes Sieb aus Kapitel 6); `main` geht nur vorwärts | `check_update` |
| 5 | Höchstens 5.000 neue Commits pro Zweig | `check_update` |
| 6 | Commits, die das Relay noch nicht hat: jeder vom Geräteschlüssel seines Autors signiert, ein Schlüssel, der **jetzt** auf dem Sitzplan steht | `check_signatures` |
| 7 | Jeder Commit: `Problem:`, Pfade, Beiträge, Anhänge, Sitzplan (zweites und drittes Sieb aus Kapitel 6) | `check_commit` |
| 8 | Der Platz der pushenden Person wurde inzwischen nicht entfernt | Ende von `pre_receive` |

git selbst begrenzt außerdem die Paketgröße (200 MiB) und prüft jedes empfangene Objekt.

Geht alles durch, bewegt git die Zweige und führt `post-receive` aus: eine Zeile `push.applied`; `seats.changed`, wenn sich der Sitzplan geändert hat; und bei Verkabelung B aus Kapitel 7 wird die Schlüsseldatei neu geschrieben.

## Genau gelesen

**`main` geht nur vorwärts:**

<!-- aus relay/src/hook.rs -->
```rust
        RefKind::Main => {
            if !cx.git.is_ancestor(&u.old, &u.new)? {
                return Ok(vec![format!(
                    "{}: history can only grow; this push would rewrite it (force push refused) / 历史只能追加，不能改写",
                    u.refname
                )]);
            }
```

**Was sie tut**: Jeder git-Commit merkt sich, welcher Commit vor ihm kam. `is_ancestor` fragt: Ist `main` vor dem Push ein Vorfahre von `main` nach dem Push? Wenn ja, setzt die neue Geschichte die alte fort; wenn nein, will jemand die alte Geschichte ersetzen.

**Warum so**: Das gilt auch für den Gastgeber. Der Gastgeber darf im Raum alles ändern, aber nur, indem er einen Commit **hinzufügt**, nie, indem er frühere löscht. Zusammen mit Reflogs auf dem Server, die nie verfallen (`core.logAllRefUpdates=always`, `gc.reflogExpire=never`), ist jede Bewegung von `main` auf dem Server festgehalten.

**Signaturen zählen nach dem Sitzplan von jetzt:**

<!-- aus relay/src/hook.rs -->
```rust
pub fn write_allowed_signers(git: &Git, rev: &str, path: &Path) -> Result<()> {
    let mut lines = std::collections::BTreeSet::new();
    for x in members_at(git, rev)?.members {
        for k in x.keys() {
            lines.insert(format!(
                "{}@teahouse namespaces=\"git\" {}",
                x.id,
                k.openssh()
            ));
        }
    }
```

**Was sie tut**: Aus dem Sitzplan, der jetzt auf `main` steht, schreibt sie jeden Schlüssel jedes Geräts als Liste der „erlaubten Unterzeichner“: `wang@teahouse` mit Tante Wangs Schlüssel. git prüft mit `ssh-keygen` jede Signatur eines neuen Commits gegen die Liste; dann prüft der Hook noch einmal, dass der Unterzeichner der Autor des Commits `<Kennung>@teahouse` ist.

**Warum so**: Die Liste nutzt nur den Sitzplan im Moment des Pushs; die neuen Commits eines entfernten Geräts zählen also sofort nicht mehr (Gesetz 13). Warum nur „Commits, die das Relay noch nicht hat“? Wird ein Vorschlag übernommen, wurden seine Commits schon geprüft, als sie in den Vorschlagszweig kamen; und die Geschichte wird nicht nach dem heutigen Sitzplan neu beurteilt, sonst würde alles, was eine Person geschrieben hat, in dem Moment unrechtmäßig, in dem sie den Raum verlässt.

**Jeder Zweig besteht zuerst die Namensprüfung:**

<!-- aus relay/src/hook.rs -->
```rust
pub fn check_update(cx: &Context<'_>, u: &Update) -> Result<Vec<String>> {
    let kind = classify_ref(&u.refname);
    let op = op_of(u);
    let role = cx.pusher.role;
    if let RefDecision::Deny(why) = decide_ref(role, &cx.pusher.id, &kind, op) {
        return Ok(vec![format!("{}: {why}", u.refname)]);
    }
```

**Was sie tut**: `check_update` gibt für einen Zweig eine „Problemliste“ zurück; eine leere Liste heißt: kein Problem. `pre_receive` fügt die Listen aller Zweige zusammen; ein Eintrag irgendwo macht den ganzen Push nichtig, und alle Gründe werden der pushenden Person zusammen ausgegeben.

**Warum so**: Höchstens 20 Gründe werden aufgeführt, dann „more problems omitted“. Alle aufzuführen erlaubt, alles in einem Durchgang zu beheben, statt einzeln zu probieren; die Grenze von 20 verhindert, dass ein feindlicher Push das Protokoll flutet.

## Im Fehlerfall geschlossen

Wann immer der Hook unsicher ist, lehnt er ab: eine fehlende Umgebungsvariable, ein unlesbarer Sitzplan, ein unbekannter Zweig, eine fehlerhafte Datei, eine Uhr vor 1970. Das heißt **im Fehlerfall geschlossen** (fail closed).

Das Gegenteil heißt im Fehlerfall offen: Bei einem Fehler so tun, als wäre nichts. Das ist anderswo manchmal richtig (eine kaputte Firewall sollte einem Gebäude nicht den Strom abdrehen), hier nicht: Ein falsches Durchlassen, und ein Gast ist Gastgeber geworden, für immer in der Geschichte.

## Übung

`relay/tests/e2e.rs` treibt den ganzen Weg mit echtem git und deckt jedes Gesetz ab, Angriffe eingeschlossen: Selbstbeförderung, ein geänderter und zurückgeänderter Sitzplan, böse Merges, eine Sitzplanänderung eines Gastes über die Gehilfin, Force-Pushes, Löschen von `main`, ein schlechter Zweig neben einem guten, 16 Plätze, zwei Gastgeber, Doppelgänger-Pfade, entfernte Mitglieder, Pushes an der Shell vorbei, gleichzeitige Pushes.

```sh
cargo test -p teahouse-relay --test e2e
```

**Ergebnis**: Alles besteht. In `e2e.rs` pusht `steward_cannot_sneak_a_change_in_and_out_again` zwei Commits, der erste ändert den Sitzplan, der zweite ändert ihn zurück, und erwartet eine Ablehnung. Ohne die beiden Zeilen des zweiten Commits besteht er weiterhin, denn der Grund der Ablehnung lag von Anfang an im ersten: Das ist „auf jeden Commit schauen“.

## Zusammenfassung

**In einem Wort**: vorher.

**In einem Satz**: Ein Push wird nach dem Sitzplan vor ihm beurteilt, Commit für Commit, und ein Fehler macht ihn ganz nichtig.

**In einem Absatz**: Auch der Sitzplan liegt im Raum und kommt per Push (Voraussetzung). Deshalb vertraut der Hook nur dem Sitzplan, der schon auf `main` steht; Signaturen zählen nur mit Schlüsseln, die jetzt auf dem Sitzplan stehen; `main` geht nur vorwärts; jeder Commit wird einzeln geprüft; im Zweifel ablehnen (Entwurf). So kann kein Push seinen Urheber befördern, nicht einmal der Gastgeber die Geschichte umschreiben, ein entferntes Gerät zählt sofort nicht mehr, und was jemand vor seinem Weggang schrieb, bleibt gültig (Folge).

**Neue Begriffe**: `pre-receive` · `post-receive` · Vorfahre · Force-Push · Reflog · erlaubte Unterzeichner · alles oder nichts · im Fehlerfall geschlossen · vollständige Vermittlung
