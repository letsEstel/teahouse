# Kapitel 4　Der Sitzplan

Zurück: [Das Leben eines Beitrags](03-a-post.md) · Weiter: [Schlüssel und Fingerabdrücke](05-keys.md)

Dies ist das erste Kapitel von Teil zwei. Teil zwei behandelt `core/`: 2.554 Zeilen Rust, die von keiner Bibliothek Dritter abhängen, keine Dateien lesen, kein Netz berühren und nur beantworten: „Hält das die Gesetze ein?“ Das Relay und die Engine auf jedem Gerät nutzen dasselbe `core/`; Server und Clients können also keine zwei Fassungen der Gesetze haben.

Die ganze Macht eines Raums steht in einer Textdatei von ein paar Dutzend Zeilen. Wer sie ändern kann, ist Gastgeber. Was soll das Programm, das diese Datei liest, also tun, wenn es eine Zeile nicht versteht?

Die Antwort von `core/`: ablehnen, nie raten.

## Fünf kaputte Sitzpläne

Der Sitzplan ist `.teahouse/members.toml` im Raum. Die Wutong-Gasse Nr. 3 beginnt so:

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

Jedes `[[member]]` ist ein Platz: Kennung, Name, Rolle (host Gastgeber, steward Gehilfe, guest Gast), Geräteschlüssel.

Als Gastgeber Chen Li habe ich fünf kaputte Sitzpläne an ein Test-Relay gepusht. Der Gastgeber darf alles ändern, und doch wurden alle fünf abgelehnt:

| Geändert | Antwort des Relays |
|---|---|
| Eine Zeichenkette in einfachen Anführungszeichen, `'guest'` | line 22: only basic "..." strings are supported |
| Auch den Gehilfen zum Gastgeber gemacht | exactly one host is required, found 2 |
| Tante Wang ein Feld `phone = "138"` hinzugefügt | unknown field member[2].phone |
| Eine Zeile `tags = ["a"]` | line 2: unsupported value "[\"a\"]" |
| Ein 16. Platz | 16 members; a room has at most 15 seats |

Jeder gewöhnliche TOML-Parser würde die erste und vierte lesen: Zeichenketten in einfachen Anführungszeichen und Arrays sind gültiges TOML. Der Parser von Teehaus nicht.

## Die Regeln

Ein Sitzplan muss sieben Regeln erfüllen:

1. 1 bis 15 Plätze.
2. Genau ein Gastgeber.
3. Höchstens ein Gehilfe.
4. Alle anderen sind Gäste.
5. Keine zwei gleichen Kennungen, keine zwei gleichen Schlüssel.
6. `kind = "machine"` kennzeichnet ein Maschinenmitglied (eine KI, einen Bau-Job, ein Skript) – eine Kennzeichnung, keine Beschränkung der Plätze; `agent` darf nur bei Maschinen stehen.
7. Jede Person hat 1 bis 5 Geräte: das erste in `key`, die übrigen als `[[device]]`-Tabellen, dann mit `version = 2`.

Eine Kennung darf Kleinbuchstaben, Ziffern, `-` und `_` enthalten, 1 bis 32 Zeichen, beginnend mit Buchstabe oder Ziffer. Kennungen erscheinen in den Namen von Vorschlagszweigen (`refs/proposals/wang/…`) und in Dateinamen von Beiträgen; sie müssen langweilig sein.

Das Dateiformat ist eine sehr kleine Teilmenge von TOML: Kommentare, `key = value`, `[Tabelle]`, `[[Tabellen-Array]]`, Zeichenketten in doppelten Anführungszeichen, ganze Zahlen, Wahrheitswerte. Arrays, Inline-Tabellen, Schlüssel mit Punkt, Zeichenketten in einfachen Anführungszeichen, mehrzeilige Zeichenketten, Gleitkommazahlen und Daten werden alle abgelehnt, mit Zeilennummer.

## Genau gelesen

<!-- aus core/src/toml.rs -->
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

**Was sie tut**: Der Anfangskommentar der Datei führt in zwei Listen auf, was sie versteht und was nicht.

**Warum so**: Warum keine ausgereifte TOML-Bibliothek? Weil `core/` keine Bibliotheken Dritter nutzt (Kapitel 3), und mehr noch: Zwei Parser, die aus einer Datei zwei Bedeutungen lesen, sind eine echte Klasse von Sicherheitslücken – das Relay liest einen Gast, irgendein Client einen Gastgeber. Je kleiner die Teilmenge, desto weniger Stellen, an denen zwei Programme uneins sein können. Ein Parser von 309 Zeilen für die Teilmenge ist billiger zu prüfen als eine Bibliothek für die ganze Grammatik.

Die Prüfungen des Sitzplans selbst:

<!-- aus core/src/members.rs -->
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

**Was sie tut**: Plätze zählen, Gastgeber zählen. Die zweite und fünfte Zeile der Tabelle oben kommen von hier.

**Warum so**: Diese Prüfungen stehen in `validate()` von `core/`, nicht im Relay. Das Relay ruft sie auf, wenn ein Push ankommt; es ruft sie auf, wenn es selbst Plätze schreibt (Einladungen einlösen, Geräte koppeln, umbenennen, Nachfolge); Clients rufen sie ebenfalls auf, beim Lesen und vor dem Schreiben eines Sitzplans. Die Gesetze sind einmal geschrieben und an drei Stellen genutzt.

Auch die Nachfolge ist eine Umformung des Sitzplans:

<!-- aus core/src/members.rs -->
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

**Was sie tut**: Der Gehilfe wird Gastgeber, der frühere Gastgeber Gast, sonst bewegt sich nichts; dann wird der neue Sitzplan erneut geprüft. Kein Gehilfe, kein Erbe.

**Warum so**: Der frühere Gastgeber wird nicht gelöscht, sondern auf einem Gastplatz behalten. Nach einer Nachfolge bleiben seine Identität, was er geschrieben, wen er eingeladen hat, in der Geschichte; kommt er zurück, hat er noch einen Platz.

## Übung

Im Wurzelverzeichnis des Repositorys:

```sh
cargo test -p teahouse-core
```

**Ergebnis**: Die letzte Zeile ist `test result: ok. 27 passed`. Einer der Tests, `rejects_what_it_does_not_understand` in `core/src/toml.rs`, führt ein Dutzend TOML-Zeilen auf, etwa `a = 'lit'`, `a = [1, 2]`, `a.b = 1`: in gewöhnlichem TOML gültig, hier muss jede abgelehnt werden; eine weitere ausgefallene Schreibweise in der Liste besteht den Test ebenso.

## Zusammenfassung

**In einem Wort**: nicht raten.

**In einem Satz**: Die Datei, die entscheidet, wer schreiben darf, wird abgelehnt, sobald sie nicht verstanden wird.

**In einem Absatz**: Die ganze Macht eines Raums steht in einer Textdatei, die das Relay und jedes Gerät lesen müssen (Voraussetzung). Deshalb nutzt die Datei eine kleine Teilmenge von TOML, gelesen von einem 309-zeiligen Parser in `core/`, der von nichts abhängt; die Platzregeln sind ein `validate()`, durch das jeder Weg geht, der den Sitzplan ändert (Entwurf). So können keine zwei Programme aus einem Sitzplan zwei Bedeutungen lesen, und wer sich mit einer ausgefallenen Syntaxzeile befördern will, bekommt eine Zeilennummer und eine Fehlermeldung (Folge).

**Neue Begriffe**: `core/` · `members.toml` · TOML-Teilmenge · `[[member]]` · Kennung · `kind = "machine"` · `[[device]]` · `validate()` · `succeed()`
