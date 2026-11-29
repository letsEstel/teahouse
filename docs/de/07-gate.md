# Kapitel 7　Pförtner und Platzanweiser

Zurück: [Wer welche Datei anfassen darf](06-rules.md) · Weiter: [Die Warenprüfung](08-hook.md)

Dies ist das erste Kapitel von Teil drei. Teil drei behandelt `relay/`: 7.421 Zeilen Rust, die nur von `core/` abhängen. Es läuft nicht dauernd und lauscht an keinem Port; sshd startet es für jede Verbindung einmal (Kapitel 3).

Ein Schlüssel, den das Haus nie gesehen hat, klopft an. Was passiert?

## Fünfmal Klopfen

Auf einem Test-Relay haben Tante Wang (Gast der Wutong-Gasse Nr. 3) und ein fremder Schlüssel ein paarmal angeklopft:

| Wer | Verlangt | Antwort des Platzanweisers |
|---|---|---|
| Tante Wang | Nichts (`ssh -T`) | 你的包厢 · Your rooms: wutong 梧桐里三号院 客人 (guest) |
| Tante Wang | Einen Klon von `nosuch`, einem Raum, den es nicht gibt | room not found, or you have no seat in it |
| Tante Wang | Einen Klon von `lab`, den es gibt, aber ohne Platz für sie | room not found, or you have no seat in it |
| Tante Wang | Eine `bash` | only git fetch/clone/push are served here |
| Ein fremder Schlüssel | Irgendetwas | Kann nur eine Einladung einlösen |

Die Antworten in Zeile zwei und drei sind wortgleich. Absichtlich: Ein Schlüssel, der fragt „gibt es einen Raum namens lab?“, soll die Antwort nicht aus der Rückmeldung erfahren. Das Prüfprotokoll hält den wahren Grund fest – in der einen Zeile `no such house`, in der anderen `not a member` –, und nur der Betreiber sieht ihn.

## Zwei Arten der Verkabelung

Woher weiß sshd, an wen es einen Schlüssel übergeben soll? Es gibt zwei Wege:

| | A: `AuthorizedKeysCommand` (Standard) | B: eine `authorized_keys`-Datei |
|---|---|---|
| Wie sshd nachschlägt | Fragt das Relay bei jeder Verbindung: `teahouse-relay authorized-keys --key <Schlüssel>` | Liest eine Datei |
| Wenn sich ein Sitzplan ändert | Gilt ab der nächsten Verbindung | Der Hook `post-receive` schreibt den Block des Relays in der Datei neu |
| Ein fremder Schlüssel | Bekommt eine `redeem-shell`-Zeile und kann Einladungen einlösen | Steht nicht in der Datei, kommt gar nicht herein, **kann keine Einladungen einlösen** |
| Voraussetzung | Das Relay auf dem ganzen Pfad nur für root schreibbar | Keine |

Installationsprogramm und Docker nutzen beide A. B ist für den Fall, dass A unmöglich ist, etwa ein Test-sshd, das ein gewöhnlicher Benutzer auf dem eigenen Rechner startet.

Die Zeile, die das Relay sshd zurückgibt, unterscheidet sich zwischen einem Schlüssel mit Platz und einem fremden um ein einziges Wort:

```text
restrict,command="teahouse-relay --root <root> shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse
restrict,command="teahouse-relay --root <root> redeem-shell AAAAC3Nza…" ssh-ed25519 AAAAC3Nza… teahouse-stranger
```

Beide wurden wirklich ausgegeben, in der Mitte gekürzt.

## Genau gelesen

**Der Platzanweiser verrät nicht, ob es einen Raum gibt:**

<!-- aus relay/src/shell.rs -->
```rust
    let house = match root.house(&id) {
        Ok(h) => h,
        Err(_) => {
            audit::log(
                root,
                Entry::new("shell.denied")
                    .house(&id)
                    .key(&key.short())
                    .field("reason", "no such house"),
            );
            bail!("{NOT_FOUND}");
        }
    };
    let members = house.members()?;
    let Some(member) = members.by_key(&key) else {
        audit::log(
            root,
            Entry::new("shell.denied")
                .house(&id)
                .key(&key.short())
                .field("reason", "not a member"),
        );
        bail!("{NOT_FOUND}");
    };
```

**Was sie tut**: Jede Art Fehlschlag schreibt ihre eigene Protokollzeile mit eigenem Grund; wer anklopft, bekommt dasselbe `NOT_FOUND`.

**Warum so**: Wie ein Raum heißt und ob es ihn gibt, ist selbst eine Information. Eine Familie, die einen Raum namens `inheritance` eröffnet, um über ein Erbe zu sprechen, sollte das nicht nach außen tragen. Für beide Fehlschläge denselben Satz zu sagen kostet zweimal `NOT_FOUND` und schließt einen Weg des Ausspähens.

**Ein fremder Schlüssel darf ein Wort sagen:**

<!-- aus relay/src/shell.rs -->
```rust
fn command(root: &Root, key: &PublicKey, words: Vec<String>, restricted: bool) -> Result<()> {
    let mut o = Opts { words };
    let verb = o.positional("command")?;
    if restricted && verb != "redeem" && verb != "invite-info" {
```

**Was sie tut**: `restricted` ist `redeem-shell`. Durch diesen Eingang darf das erste Wort nur `redeem` oder `invite-info` sein (den in einer Einladung vorgeschlagenen Namen ansehen).

**Warum so**: `redeem-shell` und `shell` sind derselbe Code mit einem Schalter. Ein fremder Schlüssel kommt durch die einzige Tür des Hauses, die für das ganze Internet offen ist; je weniger dahinter möglich ist, desto besser. Beide Wörter teilen dieselbe Begrenzung (Kapitel 9).

**Auch der Pförtner ist verschärft:** Der sshd-Abschnitt aus Kapitel 2 hat noch ein paar Zeilen.

<!-- aus deploy/sshd/teahouse.conf -->
```text
    # Defence in depth; every key line also carries `restrict`.
    DisableForwarding yes
    PermitTTY no
    PermitUserRC no
    X11Forwarding no
    AllowAgentForwarding no
    AllowTcpForwarding no
    AcceptEnv GIT_PROTOCOL
```

**Was sie tut**: keine Portweiterleitung, kein Terminal, keine Startskripte der Benutzer; als einzige Umgebungsvariable die, die git braucht.

**Warum so**: Jede Schlüsselzeile beginnt schon mit `restrict`; es hier noch einmal zu schreiben ist gestaffelte Verteidigung: Ist eine der beiden falsch, hält die andere. `scripts/sshd-test.sh` prüft genau das: Ohne all diese Einstellungen, allein mit `restrict`, wird Weiterleitung trotzdem abgelehnt.

## Übung

Auf einem Server mit einem Haus, mit einem Geräteschlüssel, der einen Platz hat:

```sh
ssh -T teahouse@203.0.113.7
ssh teahouse@203.0.113.7
```

**Ergebnis**: Der erste Befehl zeigt, in welchen Räumen du auf welchem Platz sitzt. Der zweite (ohne `-T`) gibt zuerst `PTY allocation request failed on channel 0` aus: Das Relay gibt nie ein Terminal her, die Zeile ist harmlos; der Rest ist wie beim ersten. Die letzten beiden Zeilen von `/var/lib/teahouse/log/audit.log` auf dem Server sind beide `shell.info`.

Entwickler können sshd weglassen: `teahouse-relay --root <Verzeichnis> local-ssh` liest öffentliche Schlüssel aus einem Ordner und führt denselben erzwungenen Befehl aus, den sshd ausführen würde; `scripts/demo.sh` läuft so. Es prüft keinerlei Identität und **darf nur auf dem eigenen Rechner benutzt werden**.

## Zusammenfassung

**In einem Wort**: Platzanweisen.

**In einem Satz**: sshd prüft nur Schlüssel; der Platzanweiser prüft nur Plätze und verwandelt sich dann in git.

**In einem Absatz**: sshd kann beweisen „diese Person hält diesen Schlüssel“, weiß aber nichts von den Plätzen in Teehaus (Voraussetzung). Deshalb fragt sshd das Relay jedes Mal nach einer Zeile mit erzwungenem Befehl: Schlüssel mit Platz gehen in `shell`, fremde in `redeem-shell`, das nur Einladungen einlösen kann; der Platzanweiser antwortet auf „gibt es nicht“ und „kein Platz“ gleich und ersetzt sich dann durch `git upload-pack` oder `git receive-pack` (Entwurf). So gilt ein geänderter Platz ab der nächsten Verbindung, und der einzige Eingang, der dem Internet offensteht, versteht ein einziges Wort (Folge).

**Neue Begriffe**: `AuthorizedKeysCommand` · `authorized_keys` · `restrict` · `shell` · `redeem-shell` · `SSH_ORIGINAL_COMMAND` · `local-ssh` · gestaffelte Verteidigung
