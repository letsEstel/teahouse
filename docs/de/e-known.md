# Anhang E　Bekannte Probleme

[Vorwort](../../README.de.md) · Anhänge: [A Gesetze](a-laws.md) · [B Befehle](b-commands.md) · [C Prüfereignisse](c-audit.md) · [D Glossar](d-glossary.md) · E Bekannte Probleme · [F Entwurfsprotokoll](f-records.md)

Die Abschnitte „Noch nicht“ aller Kapitel, hier nach Gewicht gesammelt. Stand: `main` 829a447 (09.11.2026).

## Sicherheit und Vertrauen

| Nr. | Problem | Folge | Richtung | Kapitel |
|---|---|---|---|---|
| 1 | Inhalte sind nicht verschlüsselt | Der Betreiber kann jeden Raum im Haus lesen | Ende-zu-Ende-Verschlüsselung, noch nicht entworfen | 2 |
| 2 | Die erste Verbindung zu einem Haus ist blindes Vertrauen; Einladungen tragen eine Adresse, aber nicht den Fingerabdruck des Hostschlüssels | Gibt sich in diesem Moment jemand als das Haus aus, vertraut ihm das Gerät fortan | Den Fingerabdruck in Einladungs- und Kopplungscodes packen | 2, 14 |
| 3 | Wechselt ein Haus seinen Hostschlüssel (Neuinstallation, Umzug, Nachfolge), meldet jedes Gerät „Hostschlüssel geändert“, ohne sicheren Weg zu sagen, dass das normal ist | Die Nachfolge trifft zwangsläufig darauf; jedes Gerät muss von Hand behandelt werden | `relay_signing_key` für den Hostschlüssel bürgen lassen | 11, 14 |
| 4 | `adopt` prüft nur den öffentlichen Schlüssel des Gehilfen, keine Signatur des Gehilfen | Wer eine Kopie hat, kann im Namen des Gehilfen eine „Nachfolge“ eröffnen; Clients folgen noch nicht automatisch, der Schaden ist also begrenzt | Eine mit dem Geräteschlüssel des Gehilfen signierte Nachfolgemitteilung, bevor automatisches Folgen gebaut wird | 11 |
| 5 | Die Commits der Eröffnung und der Nachfolge sind nicht signiert; Autor und Committer sind Gastgeber oder Erbe, E-Mail `@teahouse.invalid`. Das alte RELAY.md und Gesetz 13 sagten, sie seien mit dem Schlüssel des Relays signiert, was nicht zum Code passt | Der allererste Eintrag der Geschichte und der Nachfolge-Eintrag tragen keine prüfbare Signatur | Den Code ändern, sodass er mit `relay_signing_key` signiert, oder den Wortlaut des Gesetzes ändern | 9 |
| 6 | Clients prüfen die Signaturen der vom Relay geschriebenen Commits nicht (Einladungen, Kopplung, Umbenennung) | Ist das Relay kompromittiert, nehmen Clients seine Platzänderungen so an, wie sie sind | Clients merken sich den Signaturschlüssel des Relays und prüfen | 9 |
| 7 | Der Geräteschlüssel ist eine gewöhnliche Datei im App-Datenordner (0600), nicht im Schlüsselbund des Systems | Jedes Programm desselben Systembenutzers kann ihn lesen | Beim Paketieren in den Schlüsselbund verlegen | 12, 16 |
| 8 | Nur Einladungen sind ratenbegrenzt; alles andere verlässt sich auf `MaxStartups` und `MaxSessions` von sshd | Mit Verkabelung A kann jeder Schlüssel im Internet eine `redeem-shell`-Sitzung öffnen | `MaxStartups` auf dem Standard oder niedriger halten; später fail2ban und Ähnliches | 7 |

## Funktionen

| Nr. | Problem | Kapitel |
|---|---|---|
| 9 | Nachfolge ist Handarbeit: Die Geräte der Mitglieder folgen nicht von selbst ins neue Haus (v0.2 plant „überprüfbare Nachfolgemitteilungen“) | 11 |
| 10 | Der Benachrichtigungsbereich des Systems meldet sich nicht; Benachrichtigungen leben nur im Eingang der App | 15 |
| 11 | Offizielle Veröffentlichungen sind nicht automatisiert; die CI veröffentlicht nur nightly | 20 |
| 12 | Hosting (wir betreiben das Haus, andere buchen Räume) gibt es nicht | 2 |
| 13 | Verbindungen zwischen Räumen (Yunxiang) gibt es nicht | — |
| 14 | Keine Webversion, nur eine Machbarkeitsstudie (Anhang F) | — |
| 15 | Keine fertige Kommandozeilen-Engine für Linux; sie muss aus dem Quellcode gebaut werden | 16 |
| 16 | Schriftgrößen und Abstände haben keine gemeinsamen Variablen | 18 |
| 17 | Das Deutsche wurde noch nicht von Muttersprachlern geprüft | 19 |

## Nur mit einer Version geprüft

Das Relay ist nur hinter OpenSSH 9.6p1 (Ubuntu 24.04) geprüft, mit beiden Verkabelungen, von der CI bei jedem Push ausgeführt. Ab 9.8 spaltet sshd `sshd-session` ab; das sollte keine Rolle spielen, wurde aber nicht ausprobiert.
