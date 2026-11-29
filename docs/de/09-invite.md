# Kapitel 9　Einladungen und Kopplung

Zurück: [Die Warenprüfung](08-hook.md) · Weiter: [Kassenbuch und Lager](10-store.md)

Ein Einladungscode hat 16 Zeichen nach `TH-`. Wie lange dauert es, einen zu erraten? Und wenn jemand die Festplatte des Hauses stiehlt, findet er darauf unbenutzte Codes?

## Li Jianguo nimmt Platz und fügt dann seinen Rechner hinzu

Auf einem Test-Relay:

1. Gastgeber Chen Li: `invite wutong --name 'Li Jianguo'`. Das Relay gibt `TH-JD9S-7JPY-E6DJ-MK6T` aus.
2. Li Jianguos neuer Schlüssel: `redeem TH-JD9S-7JPY-E6DJ-MK6T`. Das Relay gibt `house wutong` und `member li-jianguo` aus.
3. Derselbe Schlüssel löst noch einmal ein: Diese Einladung ist nicht gültig (vertippt, widerrufen oder schon benutzt).
4. Li Jianguo: `pair --name 电脑` ergibt den Kopplungscode `TH-QK80-AT8G-8F65-C529`.
5. Der neue Schlüssel auf seinem Rechner: `redeem TH-QK80-…`, wieder `house wutong` und `member li-jianguo`. Der Sitzplan wird `version = 2` mit einem `[[device]]` namens „电脑“ (Rechner).
6. „电脑“ mit genau diesem Schlüssel entfernen: Das ist das Gerät, das du gerade benutzt; entferne es von einem deiner anderen Geräte aus.

Einladungs- und Kopplungscodes sehen gleich aus; `redeem` nimmt beide, und das Relay unterscheidet sie. Die Unterschiede:

| | Einladungscode | Kopplungscode |
|---|---|---|
| Erstellt von | Dem Gastgeber | Jedem Schlüssel mit Platz, für sich selbst |
| Gültig | 1 bis 30 Tage, standardmäßig 7 | 1 bis 60 Minuten, standardmäßig 10 |
| Einlösen ergibt | Einen neuen Platz | Ein weiteres Gerät für einen bestehenden Platz, in **jedem** Raum, in dem dieser Schlüssel sitzt |
| Benutzbar | Einmal | Einmal |

## Nicht zu erraten, nicht zu stehlen

Ein Einladungscode sind 80 zufällige Bits: 10 Bytes aus `/dev/urandom` des Betriebssystems, geschrieben als 16 Zeichen Crockford-Base32 (ohne I, L, O, U, damit sie nicht mit 1, 0, V verwechselt werden).

Wer rät, stößt auf drei Grenzen: höchstens 5 Fehlversuche pro Schlüssel und Stunde; höchstens 30 Versuche pro Minute von allen zusammen; höchstens 50 unbenutzte Einladungen pro Haus zugleich. Selbst mit allen 50 offen und 30 Versuchen jede Minute dauert es im Schnitt 7,7 × 10¹⁴ Jahre, eine zu erraten.

Die Festplatte zu stehlen hilft nicht: Das Haus speichert nur den SHA-256 eines Codes, nie den Code.

<!-- aus relay/src/invites.rs -->
```rust
pub(crate) fn code_hash(code: &str) -> String {
    teahouse_core::sha256::hex(format!("teahouse-invite:{code}").as_bytes())
```

**Was sie tut**: Sie stellt dem Code `teahouse-invite:` voran und bildet den SHA-256. Die Gründungseinladung, die ich erzeugt habe, `TH-6G1B-T5QX-TJQ2-EB19`, liegt auf dem Relay als Datei `a134886fcd5e….inv`; selbst berechnet beginnt der SHA-256 von `teahouse-invite:6G1BT5QXTJQ2EB19` mit `a134886fcd5ef2c0`. Die Datei enthält nur die ersten vier Zeichen `6G1B`, den Platz sowie Erstellungs- und Ablaufzeit.

**Warum so**: Beim Einlösen hasht das Relay den empfangenen Code und sucht eine Datei dieses Namens. Der Code selbst wird einmal ausgegeben, beim Erstellen. Das Präfix `teahouse-invite:` macht den Hash nur hier bedeutsam; dieselbe Eingabe anderswo (etwa für Anhänge) ergibt einen anderen Wert.

## Das Relay schreibt in deinem Auftrag

Platz zu nehmen ist kein Push: Wer neu ist, hat noch keinen Platz und kann nicht pushen. Also schreibt das Relay diesen Commit selbst:

```text
author 陈立 <chenli@teahouse>
committer Teahouse Relay <relay@teahouse>
gpgsig -----BEGIN SSH SIGNATURE-----

Li Jianguo 入座（邀请）

Problem: meta
Act: seat
Invite: JD9S
```

Autor ist der Gastgeber: Er hat die Einladung geschickt. Committer ist Teahouse Relay, signiert mit dem eigenen Schlüssel des Relays `relay_signing_key`. Die Trailer halten fest, dass das eine Platznahme ist und welche Einladung (die ersten vier Zeichen). Kopplung und Umbenennung werden ebenso geschrieben, mit Trailern wie `Device: add 电脑` oder `Rename: …`.

Ein Commit, den das Relay schreibt, gehorcht denselben Gesetzen wie ein Push:

<!-- aus relay/src/invites.rs -->
```rust
        let cx = Context {
            git: &house.git,
            pusher: members.host(),
            now: now(),
            blobs: &blobs,
            signers: None,
        };
        let problems = hook::check_update(
            &cx,
```

**Was sie tut**: Sie behandelt den Commit des Relays, als wäre er „vom Gastgeber gepusht“, und übergibt ihn an `check_update` aus Kapitel 8. `signers: None` heißt: Er wird nicht gegen die Signaturen der Mitglieder geprüft, das Relay hat ihn selbst signiert.

**Warum so**: Das Relay schreibt an mehreren Stellen im Auftrag anderer: Einladungen, Kopplung, Geräte entfernen, Umbenennen. Hätte jede eigene Prüfungen, würde früher oder später eine ein Gesetz übersehen. Alle gehen durch dieselbe Funktion; die Gesetze sind einmal geschrieben.

Nach den Prüfungen kommt der Commit per **Compare-and-Swap** auf `main`: `main` bewegt sich nur, wenn es noch dort steht, wo es stand, als das Relay den Sitzplan las. Hat inzwischen jemand gepusht, liest das Relay den Sitzplan neu und beginnt von vorn, höchstens fünfmal.

## Noch nicht

- Die Clients der Mitglieder prüfen die Signaturen der vom Relay geschriebenen Commits noch nicht.
- Die Commits, die einen Raum eröffnen und ihn an einen Erben übergeben, sind anders als oben: Autor und Committer sind beide der Gastgeber (oder Erbe), mit der E-Mail `<id>@teahouse.invalid`, und **ohne Signatur**. Gesetz 13 und das alte RELAY.md sagten, sie seien „mit dem Schlüssel des Relays signiert“; das passt nicht zum Code: Ich habe auf einem Test-Relay einen Raum eröffnet und eine Nachfolge durchgeführt, und keiner der Commits war signiert. Entweder der Code oder der Wortlaut des Gesetzes muss sich ändern; Anhang E hält es fest.
- Blindes Vertrauen bei der ersten Verbindung zu einem Haus (Kapitel 14). Eine Einladung trägt nur eine Adresse, nicht den Fingerabdruck des Hostschlüssels des Hauses.

## Übung

Auf dem Server als Gastgeber in der App eine Einladung erstellen, dann:

```sh
sudo ls /var/lib/teahouse/invites/wutong/
sudo cat /var/lib/teahouse/invites/wutong/*.inv
```

**Ergebnis**: Der Dateiname sind 64 Hexadezimalziffern; der Inhalt enthält die ersten vier Zeichen deines Codes, nicht aber die übrigen zwölf. Der Dateiname lässt sich mit Python prüfen:

```sh
python3 -c "import hashlib; print(hashlib.sha256(b'teahouse-invite:' + b'der Code ohne TH- und Bindestriche').hexdigest())"
```

## Zusammenfassung

**In einem Wort**: im Auftrag.

**In einem Satz**: Einladungscodes werden nur als Hashes gespeichert; Plätze schreibt das Relay, und sie werden wie jeder Push beurteilt.

**In einem Absatz**: Gewöhnliche Menschen können und sollen keine öffentlichen Schlüssel herumkopieren (Voraussetzung). Deshalb schickt der Gastgeber einen einmaligen 80-Bit-Code, das Haus behält nur dessen Hash, und beim Einlösen schreibt das Relay im Namen des Gastgebers einen Commit der Platznahme, signiert ihn mit dem eigenen Schlüssel, schickt ihn durch dieselben Prüfungen wie einen Push und bringt ihn per Compare-and-Swap auf `main`; ein zweites Gerät zu koppeln ist derselbe Mechanismus (Entwurf). So ist eine Person oder ein Gerät hinzuzufügen ein einziges Einfügen, Codes lassen sich weder erraten noch stehlen, und jede Platznahme hinterlässt ihren Autor, das Relay als Schreiber und die ersten vier Zeichen des Codes in der Geschichte (Folge).

**Neue Begriffe**: Einladungscode · Kopplungscode · Crockford-Base32 · Ratenbegrenzung · vom Relay geschriebener Commit · `relay_signing_key` · Compare-and-Swap · `Act: seat`
