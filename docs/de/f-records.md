# Anhang F　Entwurfsprotokoll

[Vorwort](../../README.de.md) · Anhänge: [A Gesetze](a-laws.md) · [B Befehle](b-commands.md) · [C Prüfereignisse](c-audit.md) · [D Glossar](d-glossary.md) · [E Bekannte Probleme](e-known.md) · F Entwurfsprotokoll

Die Kapitel beschreiben, wie die Dinge sind. Dieser Anhang hält fest, wie sie so wurden: jede Entscheidung und was sie ersetzt hat. Die ursprünglichen Entwürfe, Vorschläge und Vorfallsberichte (INVITE.md, DEVICES.md, MCP.md, IDENTITY.md, WEB.md und andere) sind in der git-Geschichte; `git log --all -- docs/INVITE.md` findet sie.

## Entscheidungen, nach Datum

| Datum | Entscheidung | Ersetzt | Jetzt in Kapitel |
|---|---|---|---|
| 18.10.2026 | Ein Raum ist kein Ort zum Plaudern: kein Echtzeit-Chat, kein „schreibt…“, keine Lesebestätigungen; nur Aushänge und Beiträge, die nie bearbeitet werden | — | 3 |
| 18.10.2026 | Eine Farbe, eine Bedeutung: Rot, Gelb und Blau nur für die drei Plätze | Rot bedeutete zugleich Gastgeber, offen, Löschung und belegt | 18 |
| 19.10.2026 | Zuerst der Client, zuerst lokal: eine vollständige Kopie auf jedem Gerät; das Relay ist Treffpunkt und Vollstrecker | Zuerst das Web | 12 |
| 19.10.2026 | Plätze per Einladungscode, damit gewöhnliche Menschen nie mit öffentlichen Schlüsseln hantieren; Codes gehasht gespeichert; fremde Schlüssel dürfen nur `redeem` | Der Gastgeber sammelt öffentliche Schlüssel von Hand | 9 |
| 20.10.2026 | Keine Grenze zwischen Menschen und KIs; `kind` ist nur eine Kennzeichnung, eine Maschine kann jeden Platz besetzen | Entwurf: „KIs dürfen nur Gäste sein“ | 16 |
| 20.10.2026 | Mehrere Geräte pro Person: `[[device]]`-Tabellen, `version = 2`, höchstens 5 je Person, ein Kopplungscode gilt für jeden Raum, auch Maschinen dürfen koppeln | Entworfen `keys = [...]` und `[[member.key]]`: verworfen, weil sie den Parser aufweichen würden | 4, 9 |
| 20.10.2026 | Gesetz 13 verschärft: Der signierende Schlüssel muss im Moment des Pushs auf dem Sitzplan stehen | „Kam in irgendeiner Fassung des Sitzplans vor“: Ein entferntes Gerät konnte noch neue Commits signieren | 8 |
| 20.10.2026 | Webversion nur als Machbarkeitsstudie: isomorphic-git im Browser; ein HTTPS-Eingang, an dem der Geräteschlüssel eine zufällige Aufgabe gegen ein kurzlebiges Token signiert, dann dieselbe Shell und derselbe Hook; Browserspeicher kann gelöscht werden, also nur ein leichtes Fenster; libgit2 bleibt vorerst | — | Anhang E Nr. 14 |
| 25.–26.10.2026 | Vorfall mit dem Hostschlüssel: mit dem Fingerabdruck die Art des Schilds festhalten, nur auf dieses schauen, beim ersten Kontakt immer zuerst Ed25519 verlangen (#49, #64, #65; endgültig behoben mit #66) | Nur der Fingerabdruck | 14 |
| 07.11.2026 | Der Gehilfe als Verwalter: darf Vorschläge übernehmen und ablehnen (Sitzplan und `meta` bleiben allein beim Gastgeber); Gesetz 5 gelockert, damit der Gehilfe fremde Vorschlagszweige löschen darf (#91) | Nur der Gastgeber entschied über Vorschläge | 1, 6 |
| 08.11.2026 | Die Namenstabelle: Haus / Raum / Gastgeber / Gehilfe / Gast / Betreiber / Walnussgarten / Stand | Teehaus / Besitzer / Teegast | Anhang D |
| 08.11.2026 | Maschinen-Mitglieder in `kind = "machine"` umbenannt, Kennungen `bot-`; `ai` als ältere Schreibweise behalten | `kind = "ai"` | 16 |
| 08.11.2026 | Die Veröffentlichungsdatei der Kommandozeilen-Engine in `teahouse-engine-cli-windows-x64.exe` umbenannt, damit sie nicht für ein zweites Installationsprogramm gehalten wird | `teahouse-client-windows-x64.exe` | 20 |
| 09.11.2026 | Ein @ in E-Mail-Adressen und Domains ist keine Erwähnung; eine Regel für Oberfläche und Engine (#125) | — | 15 |

## Noch offen

- Wann die Nachfolge wirksam wird (vom Gastgeber im Voraus signiert? nach einer Zeit der Inaktivität?), und wie Clients eine Nachfolgemitteilung prüfen und automatisch folgen.
- Das Adressformat für Verbindungen zwischen Räumen, etwa `teahouse://<relay>/<Raum-ID>@<Commit-Hash>/<Pfad>`.
- Wer Relays betreibt; das rechtliche Risiko, ein Relay in einer Region mit Zensur zu betreiben.
