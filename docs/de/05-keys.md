# Kapitel 5　Schlüssel und Fingerabdrücke

Zurück: [Der Sitzplan](04-chart.md) · Weiter: [Wer welche Datei anfassen darf](06-rules.md)

Teehaus hat keine Konten und keine Passwörter. Woher weiß das Haus also, dass Tante Wang diesen Beitrag pusht und nicht jemand, der ihren Einladungscode gefunden hat?

## Zwei neue Dateien auf Tante Wangs Telefon

Beim ersten Öffnen hat die App auf Tante Wangs Telefon zwei Dateien angelegt:

| Datei | Was | Wer sie sieht |
|---|---|---|
| `device` | Der private Schlüssel: ein ed25519-Privatschlüssel, ein paar hundert Bytes | Nur dieses Telefon. Modus 0600: nur die App kann ihn lesen |
| `device.pub` | Der öffentliche Schlüssel: eine Zeile `ssh-ed25519 AAAA… teahouse-device`, 89 Bytes | Alle. Beim Einlösen einer Einladung an das Haus übergeben, in den Sitzplan geschrieben |

Dieses Schlüsselpaar hat eine Eigenschaft: Was mit dem privaten Schlüssel signiert ist, kann jeder mit dem öffentlichen Schlüssel als von diesem privaten Schlüssel signiert prüfen – ohne aus dem öffentlichen den privaten berechnen zu können.

Derselbe Schlüssel hat in Teehaus drei Aufgaben:

1. **Hereinkommen**: sshd stellt eine Aufgabe, ihr Telefon löst sie mit dem privaten Schlüssel (Kapitel 3).
2. **Unterschreiben**: Jeder ihrer Commits wird mit dem privaten Schlüssel signiert; die Signatur steckt im Commit und reist mit der Geschichte auf alle Geräte.
3. **Zuordnen**: Der Sitzplan enthält ihren öffentlichen Schlüssel. „Tante Wang“ ist nur ein angezeigter Name; was für sie steht, ist der Schlüssel.

Wer den Einladungscode findet, kann damit also nur vor ihr einen leeren Platz besetzen; sobald Tante Wang Platz genommen hat, ist der Code verbraucht, und der Finder kann sich nicht als sie ausgeben, weil ihm die Datei `device` von ihrem Telefon fehlt.

## Nur eine Art Schlüssel

ssh kennt mehrere Arten Schlüssel: RSA, ECDSA, ed25519… Teehaus nimmt nur ed25519.

| | ed25519 |
|---|---|
| Öffentlicher Schlüssel | 32 Bytes |
| Optionen | Keine. RSA braucht eine Länge, ECDSA eine Kurve; bei ed25519 lässt sich nichts falsch wählen |
| Signaturen | Gleicher Inhalt und gleicher Schlüssel ergeben immer dieselbe Signatur; kein Zufall beim Signieren |

Mit nur einer Art sehen alle Schlüssel im Sitzplan gleich aus, und die Prüfung „zwei Personen teilen einen Schlüssel“ (Regel 5 aus Kapitel 4) bleibt einfach und verlässlich.

## Genau gelesen

Wie ein öffentlicher Schlüssel angenommen wird:

<!-- aus core/src/key.rs -->
```rust
        let point = r.string().ok_or_else(|| KeyError("truncated key".into()))?;
        if point.len() != 32 {
            return Err(KeyError("ed25519 key must be 32 bytes".into()));
        }
        if !r.buf.is_empty() {
            return Err(KeyError("trailing bytes in key".into()));
        }
        Ok(PublicKey {
            blob_b64: base64_encode(&blob),
        })
```

**Was sie tut**: Sie dekodiert das Base64 und liest das ssh-Format Stück für Stück: Der Algorithmusname muss `ssh-ed25519` sein, der Schlüssel genau 32 Bytes, danach darf nichts folgen. Dann kodiert sie die Bytes **erneut**, bevor sie sie speichert.

**Warum so**: Der letzte Schritt wirkt überflüssig – es kam als Base64 herein, warum nicht so speichern? Weil sich dieselben Bytes auf mehr als eine Weise in Base64 schreiben lassen. Unverändert gespeichert, könnte ein Schlüssel in zwei Schreibweisen im Sitzplan als zwei Personen zählen. Neu kodiert, hat ein Schlüssel genau eine Schreibweise.

Wie ein Fingerabdruck berechnet wird:

<!-- aus core/src/key.rs -->
```rust
    pub fn fingerprint(&self) -> String {
        let blob = base64_decode(&self.blob_b64).expect("checked when parsed");
        let mut h = crate::sha256::Sha256::new();
        h.update(&blob);
        format!(
            "SHA256:{}",
            base64_encode(&h.finish()).trim_end_matches('=')
        )
    }
```

**Was sie tut**: ein SHA-256 über die Bytes des Schlüssels, geschrieben als `SHA256:` plus 43 Zeichen. Das ist der **Fingerabdruck** des Schlüssels: ein Schlüssel, ein Fingerabdruck, kurz genug, um von Menschen verglichen zu werden.

**Warum so**: Das Format ist genau das von OpenSSHs `ssh-keygen -lf`. Ein Test in `core/` enthält einen Schlüssel, dessen Fingerabdruck nach diesem Code `SHA256:lx++ohV9/CHGh8+UuFCkhf2AfD+Idhh+D2W/lmuw2N8` ist; das echte `ssh-keygen -lf` gibt für denselben Schlüssel dieselbe Zeichenkette aus. Beim Entfernen eines Geräts unter „Meine Geräte“ lässt sich sein Fingerabdruck also mit anderen Werkzeugen vergleichen, statt Teehaus beim Wort zu nehmen.

Das hier genutzte SHA-256 sind 179 Zeilen in `core/src/sha256.rs`, von Hand geschrieben, ohne Bibliothek. Es hat noch zwei Aufgaben: Anhänge benennen (`blob: sha256:…`, Kapitel 10) und nur den Hash eines Einladungscodes speichern, nie den Code (Kapitel 9).

Das `ed25519:…vAlA9/AoLdti` im Prüfprotokoll und bei `teahouse-relay members` ist etwas anderes: nur die letzten 12 Zeichen des Schlüssels, damit man Einträge unterscheiden kann. Es ist **nicht** für Sicherheitsvergleiche gedacht, und der Kommentar im Code sagt das.

Wie ein Schlüssel auf dem Gerät entsteht (dieser Teil ist in der Engine, `client/`):

<!-- aus client/src/identity.rs -->
```rust
        std::fs::create_dir_all(root)?;
        let key =
            PrivateKey::random(&mut ssh_key::rand_core::OsRng, Algorithm::Ed25519).map_err(io)?;
        let pem = key.to_openssh(LineEnding::LF).map_err(io)?;
        write_private(&path, pem.as_bytes())?;
```

**Was sie tut**: Sie erzeugt mit dem Zufall des Betriebssystems einen ed25519-Privatschlüssel und schreibt ihn im Format von OpenSSH nach `device`.

**Warum so**: Im eigenen Format von OpenSSH können `ssh` und `git` den Schlüssel bei Bedarf direkt nutzen: Auch einfaches git kann Mitglied in Teehaus sein (Anhang B).

## Übung

Auf einem Rechner mit OpenSSH:

```sh
ssh-keygen -t ed25519 -N '' -f /tmp/me
ssh-keygen -lf /tmp/me.pub
```

Der erste Befehl erzeugt ein Schlüsselpaar, der zweite gibt den Fingerabdruck des öffentlichen Schlüssels aus.

**Ergebnis**: `/tmp/me.pub` ist eine Zeile, die mit `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5` beginnt. Dieser Anfang ist in jedem öffentlichen ed25519-Schlüssel gleich: Er ist nur der kodierte Algorithmusname `ssh-ed25519`; was folgt, gehört allein diesem Schlüssel. Der Fingerabdruck beginnt mit `SHA256:`, gefolgt von 43 Zeichen.

## Zusammenfassung

**In einem Wort**: Schlüssel.

**In einem Satz**: Wer du bist, ist der private Schlüssel, den du hältst.

**In einem Absatz**: Konten und Passwörter bedeuten, dass der Server eine Passwortdatenbank führt, das am leichtesten zu stehlende Gut eines Servers (Voraussetzung). Deshalb erzeugt jedes Gerät seinen eigenen ed25519-Schlüssel, die private Hälfte verlässt es nie, die öffentliche kommt in den Sitzplan; derselbe Schlüssel öffnet, unterschreibt und ordnet zu; `core/` nimmt nur eine Art Schlüssel an und speichert sie in nur einer Schreibweise (Entwurf). So gibt es auf dem Haus kein Passwort zu stehlen, und wer sich als jemand ausgeben will, braucht dessen Gerät; der Preis: Ein verlorenes Gerät oder eine deinstallierte App nimmt den Schlüssel mit, deshalb zuerst ein zweites Gerät koppeln (Folge).

**Neue Begriffe**: privater Schlüssel · öffentlicher Schlüssel · Signatur · ed25519 · Base64 · Fingerabdruck · SHA-256 · Geräteschlüssel
