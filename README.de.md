# Teahouse · Teehaus

*Architecture No. 1 in Rust, Op. 1*

<p align="center">
  <img src="docs/screenshots/de/1-seats.jpg" alt="Plätze: Wutong-Gasse Nr. 3, ein Nachbarschaftsraum (Beispieldaten)" width="49%">
  <img src="docs/screenshots/de/2-notices.jpg" alt="Aushänge mit Antworten (Beispieldaten)" width="49%">
</p>
<p align="center">
  <img src="docs/screenshots/de/3-proposal.jpg" alt="Ein Vorschlag: genau sehen, was sich ändert, dann übernehmen oder nicht (dunkler Modus)" width="98%">
</p>
<p align="center">
  <img src="docs/screenshots/de/4-phone-band.jpg" alt="Telefon: die Plätze von The Old Laces, einer Band" width="32%">
  <img src="docs/screenshots/de/5-phone-lab.jpg" alt="Telefon: ein Problem der Tröpfchen-Schreibgruppe" width="32%">
</p>

v0.1 · *Anji* (安吉白茶)

[English](README.md) · [中文](README.zh.md) · **Deutsch**

## Vorwort

Die Wutong-Gasse Nr. 3 ist ein Hof mit zweiundvierzig Haushalten, siebenundfünfzig Autos und zweiundvierzig Stellplätzen. Für die Parkplätze gründeten die Bewohner einen Gruppenchat. Drei Monate später enthielt er Zehntausende Nachrichten und konnte drei Fragen nicht beantworten: Wie weit ist die Sache mit den Parkplätzen? Welche Fassung des Plans für zeitversetztes Parken ist die neueste? Wer entscheidet?

Der Chat hat nichts falsch gemacht. Ein Chat ist eine Zeitleiste; neue Nachrichten schieben alte weg, nichts bleibt stehen. Um etwas zu erledigen, braucht es drei andere Dinge: eine Liste von Problemen, die alle sehen, einen Ort, an dem Ergebnisse bleiben, und Regeln, die vorher vereinbart sind.

Teehaus bietet alle drei. Eine Gruppe eröffnet in Teehaus einen **Raum** mit höchstens fünfzehn Plätzen und setzt sich zusammen, um eine Sache zu erledigen. Jeder Eintrag im Raum muss sagen, welchem Problem er gilt, und wird vom Gerät signiert, das ihn geschrieben hat. Wer direkt schreiben darf und wer nur vorschlagen darf, entscheidet der Platz, und der Server setzt es durch.

Das Gerät jedes Mitglieds hält die vollständige Geschichte des Raums. Der Server kann abgeschaltet werden; der Raum bleibt.

### Plätze

Der **Gastgeber** darf alles ändern, auch den Sitzplan: wer im Raum sitzt, und auf welchem Platz.

Der **Gehilfe** schreibt Probleme, Ergebnisse und Aushänge direkt und übernimmt oder lehnt Vorschläge anderer ab. Der Gehilfe ist auch der Erbe: Ist der Server des Gastgebers verschwunden, eröffnet der Gehilfe den Raum aus seiner eigenen Kopie neu.

Ein **Gast** liest alles und darf Beiträge schreiben. Um etwas anderes hinzuzufügen oder zu ändern, reicht ein Gast einen Vorschlag ein, den Gastgeber oder Gehilfe übernehmen oder ablehnen. Beide Ausgänge bleiben in der Geschichte.

Ein Platz kann von einem Menschen oder einer Maschine besetzt sein (einer KI, einem Skript, das die Apps baut). Eine Maschine ist überall mit „Bot“ gekennzeichnet; was sie darf, entscheidet ihr Platz, wie bei einem Menschen.

### Grundsätze

- **Nichts wird umgeschrieben.** Die Geschichte wächst nur. Jede Änderung ist ein neuer Eintrag; niemand, auch nicht der Gastgeber, kann einen früheren ändern oder löschen.
- **Befugnis kommt aus dem Sitzplan.** Der Server beurteilt jedes Schreiben nach dem Sitzplan, wie er **vor** diesem Schreiben war; so kann kein Schreiben seinen eigenen Urheber befördern.
- **Die Identität bleibt auf dem Gerät.** Jedes Gerät erzeugt seinen eigenen Schlüssel, der es nie verlässt. Keine Konten, keine Passwörter.

## Stand

Teehaus ist in einer frühen Testphase. Es läuft auf Android und Windows, mit einem Server unter Linux. Inhalte sind noch nicht verschlüsselt: Wer den Server betreibt, kann alles in seinen Räumen lesen; der Server sollte also jemandem gehören, dem die Mitglieder vertrauen. Wichtiges bitte zusätzlich anderswo aufbewahren.

## Erste Schritte

**Einem Raum beitreten**: die App installieren, „Einem Raum beitreten“ wählen und die ganze erhaltene Einladung (`TH-XXXX-XXXX-XXXX-XXXX@Adresse`) einfügen.

**Einen Raum eröffnen**: ein Haus (das Relay) auf einem Linux-Server installieren und `--found` anhängen, siehe [Kapitel 2](docs/de/02-open.md). Das Installationsprogramm gibt eine Gründungseinladung aus; wer sie einlöst, wird Gastgeber.

**Erst ansehen**: in der App „Erst den Walnussgarten ansehen“ wählen. Seine Stände sind erfunden und bleiben auf deinem Gerät.

## Herunterladen

Automatisch aus dem neuesten Code gebaut:

- Android: [teahouse-android-arm64.apk](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-android-arm64.apk)
- Windows: [teahouse-windows-x64-setup.exe](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-windows-x64-setup.exe)
- Server (Linux): [teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz)
- Alle Dateien: [Releases → nightly](https://github.com/letsEstel/teahouse/releases/tag/nightly)

## Das Buch

Diese README ist das Vorwort eines Buchs. Das Buch hat zwei Wege.

| Du bist | Lies | Danach kannst du |
|---|---|---|
| Jemand, der Teehaus nutzen oder einen Raum eröffnen will | Teil eins | Gastgeber, Gehilfe und Gast unterscheiden; selbst einen Raum eröffnen, Leute einladen, das erste Problem einbringen |
| Jemand, der den Code lesen oder ändern will | Kapitel 3, dann Teile zwei bis fünf | Jeden Gedanken eines Kapitels im Code finden und ändern, ohne ein Gesetz zu brechen |

Jedes Kapitel beginnt mit einer Frage und einer konkreten Szene, gibt dann die Begriffe, liest zwei oder drei Stellen echten Codes und endet mit einer Übung und ihrem Ergebnis. Jede zitierte Stelle nennt ihre Datei; `python3 scripts/check-book.py` prüft, dass jede Wort für Wort noch dort steht.

**Teil eins: Platz nehmen**

1. [Drei Arten von Plätzen](docs/de/01-seats.md): Wenn der Gastgeber weg ist, was wird aus dem Raum?
2. [Einen Raum eröffnen](docs/de/02-open.md): der billigste Server und ein paar Befehle – reicht das?
3. [Das Leben eines Beitrags](docs/de/03-a-post.md): Nach dem Tippen auf „In den Raum schreiben“ – durch wessen Hände geht der Beitrag?

**Teil zwei: Die Gesetze (`core/`)**

4. [Der Sitzplan](docs/de/04-chart.md): Warum verweigert sein Parser lieber, als zu raten?
5. [Schlüssel und Fingerabdrücke](docs/de/05-keys.md): Ohne Passwort – woher weiß das Haus, dass du du bist?
6. [Wer welche Datei anfassen darf](docs/de/06-rules.md): Ein Gast ändert einen fremden Beitrag – in welcher Zeile wird er gestoppt?

**Teil drei: Der Torwächter (`relay/`)**

7. [Pförtner und Platzanweiser](docs/de/07-gate.md): Ein unbekannter Schlüssel klopft an – was passiert?
8. [Die Warenprüfung](docs/de/08-hook.md): Warum darf ein Push nicht nach dem Sitzplan beurteilt werden, den er mitbringt?
9. [Einladungen und Kopplung](docs/de/09-invite.md): Wie lange dauert es, einen Einladungscode zu erraten?
10. [Buch und Lager](docs/de/10-store.md): Warum bleiben Bilder außerhalb von git?
11. [Nachfolge](docs/de/11-succession.md): Der Server ist weg – wie führt der Gehilfe den Raum weiter?

**Teil vier: Die Engine (`client/`)**

12. [Die lokale Kopie](docs/de/12-copy.md): Warum lässt sich offline die ganze Geschichte lesen?
13. [Zuerst lokal](docs/de/13-write.md): Solange ein Beitrag nicht gesendet werden kann – wo ist er?
14. [Synchronisieren](docs/de/14-sync.md): Warum gilt derselbe Server von einem anderen Rechner aus als Betrüger?
15. [Eingang und Mitnehmen](docs/de/15-inbox.md): Ohne Push-Dienst – woher kommen Benachrichtigungen?
16. [Maschinen als Mitglieder](docs/de/16-machines.md): Wenn eine KI Platz nimmt – was ist anders als bei einem Menschen?

**Teil fünf: Die Oberfläche (`app/`)**

17. [Die Oberfläche kennt kein git](docs/de/17-app.md): Warum spricht sie nur durch eine einzige Öffnung mit der Engine?
18. [Form und Farbe](docs/de/18-design.md): Warum sind die drei Plätze Quadrat, Dreieck und Kreis?
19. [Drei Sprachen und die Beispiele](docs/de/19-i18n.md): Wenn eine Übersetzung fehlt – wer merkt es?
20. [Veröffentlichung](docs/de/20-release.md): Warum würde ein neuer Signierschlüssel alle zwingen, neu Platz zu nehmen?

[Schluss](docs/de/21-coda.md) · Anhänge: [Gesetze](docs/de/a-laws.md) · [Befehle](docs/de/b-commands.md) · [Prüfereignisse](docs/de/c-audit.md) · [Glossar](docs/de/d-glossary.md) · [Bekannte Probleme](docs/de/e-known.md) · [Entscheidungsprotokoll](docs/de/f-records.md)

## Lizenz

Teehaus steht unter der [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only). Alle dürfen es nutzen, verändern und weitergeben. Wer eine veränderte Fassung anderen als Dienst anbietet, auch durch den Betrieb eines Hauses, muss den veränderten Quellcode seinen Nutzern zugänglich machen.
