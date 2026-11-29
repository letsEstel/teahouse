# Kapitel 18　Form und Farbe

Zurück: [Die Oberfläche kennt kein git](17-app.md) · Weiter: [Drei Sprachen und die Beispiele](19-i18n.md)

Auf der Seite der Plätze ist der Gastgeber ein rotes Quadrat, der Gehilfe ein gelbes Dreieck, ein Gast ein blauer Kreis. Warum Form und Farbe? Reichte Farbe allein nicht?

## Eine Farbe, eine Bedeutung

In der ersten Fassung der Oberfläche bedeutete Rot zugleich den Gastgeber, die Zahl offener Punkte, Löschungen in einem Vergleich und belegte Plätze auf dem Parkplan. Man konnte sie nicht auseinanderhalten: Ist ein roter Punkt „der Gastgeber“ oder „etwas stimmt nicht“?

Seitdem hält die Oberfläche eine Regel: **Farbe gehört den Menschen.** Rot, Gelb und Blau unterscheiden nur Gastgeber, Gehilfe und Gast. Alles andere – der Status eines Problems, die Zahl der Aufgaben, Hinzufügungen und Löschungen in einem Vergleich – wird mit Helligkeit und Form ausgedrückt. Wann immer also Farbe auf dem Bildschirm erscheint, sagt sie „wer“.

Die Form ist eine zweite Sicherung:

| Platz | Form | Farbe |
|---|---|---|
| Gastgeber | Quadrat | Rot |
| Gehilfe | Dreieck, mit dünnem Tuschrand | Gelb |
| Gast | Kreis | Blau |
| Freier Platz | Kreis mit Tuschrand | Keine |

Die Form allein unterscheidet die drei Plätze; die Farbe allein auch. Wer Rot und Grün nicht unterscheiden kann, ein schwarz-weiß gedruckter Screenshot, ein Bildschirm, dessen Farben sich im dunklen Modus ändern: Keiner verwechselt die Plätze.

## Wie alles andere gezeichnet wird

| Was | Gezeichnet als | Warum nicht Farbe |
|---|---|---|
| Status eines Problems | Ein Balken: leer unbeansprucht, halb voll in Arbeit, voll erledigt | Farbe ist an Menschen vergeben |
| Aufgaben | Papierfarbene Ziffern auf Tusche | Rot ist der Gastgeber |
| Vergleiche | Hinzufügungen mit einer durchgehenden Tuschlinie markiert, Löschungen in heller Tusche durchgestrichen | Blau sind die Gäste, Rot der Gastgeber |
| Maschinen-Mitglieder | Ein Kästchen mit Tuschrand neben dem Namen, darin „Bot“ | Eine Maschine ist keine Art Platz |
| Dateirechte | Bleistift: direkt änderbar; schräger Pfeil: eine Änderung wird ein Vorschlag; Schloss: nur lesen | Was passiert, wenn ich tippe, auf einen Blick |
| Laden | Umrisse von Quadrat, Dreieck und Kreis, nacheinander gefüllt | Nur Tusche; dauert das Laden unter 300 ms, erscheint es gar nicht |

## Genau gelesen

<!-- aus app/src/lib/Shape.svelte -->
```svelte
  {#if role === 'host'}
    <rect x="1" y="1" width="18" height="18" fill="var(--red)" />
  {:else if role === 'steward'}
    <!-- 黄色本身在米白底上对比度不足：加一圈细墨线（任何尺寸都是 1px），颜色不变 -->
    <polygon points="10,1.6 19,18.6 1,18.6" fill="var(--yellow)" stroke="var(--ink)" stroke-width="1" stroke-linejoin="miter" vector-effect="non-scaling-stroke" />
  {:else if role === 'guest'}
    <circle cx="10" cy="10" r="9" fill="var(--blue)" />
```

**Was sie tut**: Die ganze Oberfläche zeichnet Plätze mit dieser einen Komponente. Der Gastgeber ein Quadrat, der Gehilfe ein Dreieck, ein Gast ein Kreis.

**Warum so**: Gelb ist auf dem papierfarbenen Grund zu blass. Das Gelb zu ändern, ließe es weniger gelb aussehen; ein Tuschrand von 1 Pixel behält die Farbe und macht das Dreieck in jeder Größe deutlich. `vector-effect="non-scaling-stroke"` verhindert, dass der Rand beim Vergrößern der Form dicker wird.

Die Farben sind am Anfang von `app/src/styles/base.css` festgelegt:

<!-- aus app/src/styles/base.css -->
```css
 *   --red / --yellow / --blue   只用于人：东家 / 伙计 / 客人。
```

(„nur für Menschen: Gastgeber / Gehilfe / Gast“.) Die ganze Oberfläche nimmt ihre Farben nur über diese Variablen. Der dunkle Modus tauscht nur die Reihen für Papier und Tusche; jede der drei Farben hat einen Wert für den dunklen Modus, die **Bedeutung** bleibt. Nebentext erreicht gegen den Hintergrund einen Kontrast von mindestens 4,5:1 (WCAG AA); jeder Wert ist neben seiner Variable notiert.

## Ein paar weitere Regeln

- **Eine Haupthandlung pro Seite.** Knöpfe nennen die Folge, nicht den Namen der Handlung: „Übernehmen, in den Raum schreiben“, nicht „Mergen“. Ein Satz daneben sagt, was geschehen wird.
- **Keine Fachwörter in der Oberfläche.** Kein git, Commit, Zweig oder Schlüssel; nur Raum, Problem, Ergebnis, Vorschlag, Platz.
- **Bewegung nur bei Zustandswechseln.** Seiten blenden 360 ms über, Platz nehmen und Übernehmen 520 ms, je einmal. Bittet das System um reduzierte Bewegung, hört alles auf.
- **Nie ein leerer Bildschirm.** In jedem Moment sagt der Bildschirm, was vor sich geht: wird gelesen, gelesen, oder nicht lesbar und warum.
- **Schrift.** Chinesisch in Noto Sans SC, Lateinisch und Ziffern in Jost, beide mit der App ausgeliefert, kein Netz nötig.

## Noch nicht

Schriftgrößen und Abstände haben noch keine gemeinsamen Variablen; die meisten sind in den Komponenten festgelegt.

## Übung

Die Oberfläche im Browser öffnen (Kapitel 17), `?theme=dark` an die Adresse hängen und die Seite der Plätze erneut ansehen.

**Ergebnis**: Die drei Plätze behalten ihre Formen; die Farben wechseln zu ihren Werten für den dunklen Modus, und Rot ist noch der Gastgeber, Gelb der Gehilfe, Blau die Gäste. Ein schwarz-weiß gemachter Screenshot der Seite zeigt den Gastgeber noch auf einen Blick.

## Zusammenfassung

**In einem Wort**: eine Farbe, eine Bedeutung.

**In einem Satz**: Farbe sagt nur „wer“; alles andere wird mit Helligkeit und Form gesagt.

**In einem Absatz**: Ein Bildschirm muss vieles zugleich sagen: wer, in welchem Zustand, was sich geändert hat, was ich tun kann (Voraussetzung). Deshalb sind Rot, Gelb und Blau den drei Plätzen vorbehalten, gepaart mit Quadrat, Dreieck und Kreis; Status, Erinnerungen und Vergleiche nutzen nur Helligkeit und Form der Tusche; jede Seite hat eine Haupthandlung, deren Knopf ihre Folge nennt (Entwurf). So bedeutet Farbe einen Menschen, und weder Farbenblindheit noch ein schwarz-weißer Screenshot noch der dunkle Modus lassen jemanden einen Platz falsch lesen (Folge).

**Neue Begriffe**: semantische Farbe · Helligkeit · Kontrast · WCAG AA · dunkler Modus · Haupthandlung · Folgenhinweis
