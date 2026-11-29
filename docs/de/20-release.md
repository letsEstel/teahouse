# Kapitel 20　Veröffentlichungen

Zurück: [Drei Sprachen und die Beispiele](19-i18n.md) · Weiter: [Nachwort](21-coda.md)

Jedes Update der Android-App muss mit demselben Schlüssel signiert sein. Warum würde ein neuer Signaturschlüssel alle zwingen, erneut Platz zu nehmen?

## Ein Schlüssel, zwei Bedeutungen

Android lässt eine neue Version eine installierte nur ersetzen, wenn beide mit demselben Schlüssel signiert sind. Mit einem neuen Schlüssel installiert sich die neue Version nicht; die alte muss erst deinstalliert werden.

Deinstallieren löscht die Daten der App und mit ihnen den Geräteschlüssel (Kapitel 5). Ohne Geräteschlüssel ist das Telefon nicht mehr du: Der Sitzplan hält den alten Schlüssel. Wer kein zweites Gerät hat, müsste den Gastgeber um eine neue Einladung bitten.

Der Schlüssel, der das Installationspaket signiert, schützt also faktisch den Platz aller. Er liegt außerhalb des Repositorys (lokal in `~/.config/teahouse/android.jks`, in der CI als GitHub-Secrets), und jedes Android-Paket, nächtlich oder lokal gebaut, wird damit signiert. Der Fingerabdruck seines Zertifikats:

```text
7b4848838eec36757c71729c215d40aac53f3cb8b6363ab74aae727f089e8294
```

## Genau gelesen

<!-- aus .github/workflows/app.yml -->
```sh
          CERT=$("$BT/apksigner" verify --print-certs teahouse-arm64.apk | sed -n 's/.*certificate SHA-256 digest: //p' | head -n1)
          echo "certificate SHA-256: $CERT"
          if [ "$CERT" != "$EXPECTED_CERT" ]; then
            echo "::error::signed with the wrong key (got $CERT, expected $EXPECTED_CERT)"; exit 1
```

**Was sie tut**: Nach dem Bauen des Android-Pakets liest die CI den Fingerabdruck seines Signaturzertifikats und vergleicht ihn mit dem im Workflow eingetragenen. Unterscheiden sie sich, scheitert der Job, und das Paket wird nicht als nächtliches veröffentlicht.

**Warum so**: Der gefährlichste Fall ist nicht „kann nicht signieren“, sondern „mit dem falschen Schlüssel signiert“: die Secrets versehentlich gelöscht, ein Skript, das hilfsbereit einen vorläufigen Schlüssel erzeugt. Ein solches Paket installiert sich und funktioniert, bis jemand merkt, dass sich das Update nicht installieren lässt, die alte Version deinstalliert und seinen Platz verliert. Deshalb scheitert die CI ohne die beiden Secrets sofort, erzeugt nie einen Schlüssel und prüft jedes Mal den Fingerabdruck.

## Versionsnummern und Codenamen

Teehaus nutzt semantische Versionierung, `Haupt.Neben.Patch`:

| Geändert | Erhöhung |
|---|---|
| Nur Fehlerbehebungen | Patch: 0.1.0 → 0.1.1 |
| Funktionen; alte Räume und Clients funktionieren weiter | Neben: 0.1.1 → 0.2.0 |
| Inkompatibel: Alte Clients erreichen ein neues Relay nicht, oder Aufbau des Repositorys oder Format des Sitzplans haben sich geändert | Haupt |

In 0.x darf auch eine Nebenversion die Kompatibilität brechen, aber die Versionshinweise müssen es sagen und mitteilen, ob zuerst das Relay aktualisiert werden soll. Oberfläche, Engine und Relay teilen eine Versionsnummer.

Jede Generation hat einen Codenamen, eine Teesorte, nur in lateinischen Buchstaben geschrieben: Diese ist **Anji** (安吉白茶), und das App-Symbol ist eine Knospe mit zwei Blättern.

Die einzige Quelle für Version und Codenamen ist `app/package.json`:

<!-- aus app/package.json -->
```json
  "version": "0.1.0",
  "codename": "Anji",
```

Ändert sich die Version, ändert sich die `version` in `Cargo.toml`, `app/src-tauri/Cargo.toml` und `app/src-tauri/tauri.conf.json` mit.

## Zwei Arten der Veröffentlichung

| | nightly | Offizielle Veröffentlichung |
|---|---|---|
| Wann | Jedes Zusammenführen in `main`; die CI baut automatisch | Ein Tag `v0.1.0` |
| Dateinamen | Ändern sich nie: `teahouse-android-arm64.apk`, `teahouse-windows-x64-setup.exe`, `teahouse-engine-cli-windows-x64.exe`, `teahouse-relay-linux-x86_64.tar.gz` | Mit Version und Codenamen: `teahouse-0.1.0-anji-arm64.apk` |
| Links | Die Download-Links im README zeigen immer darauf | Eine Seite pro Version |

Die nächtlichen Dateinamen ändern sich nie, die Download-Links im README und in diesem Buch funktionieren also immer.

Die Reihenfolge beim Aktualisieren: **erst das Relay, dann installieren alle den neuen Client.** Allen sagen: über die alte Version installieren, nie deinstallieren.

## Noch nicht

Offizielle Veröffentlichungen sind nicht automatisiert: Die CI veröffentlicht nur nightly, und ein Tag löst keinen Bau aus. Vor der ersten offiziellen Veröffentlichung (`v0.1.0`) braucht `app.yml` einen Job „bei Tag bauen, nach Version benennen, hochladen“.

## Übung

Das nächtliche `teahouse-android-arm64.apk` herunterladen; auf einem Rechner mit Android-SDK:

```sh
apksigner verify --print-certs teahouse-android-arm64.apk
```

**Ergebnis**: Die Zeile `certificate SHA-256 digest` zeigt die Zeichenkette von oben, `7b4848…8294`.

## Zusammenfassung

**In einem Wort**: derselbe Schlüssel.

**In einem Satz**: Der Schlüssel, der die Pakete signiert, schützt den Platz aller, deshalb ändert er sich nie und wird jedes Mal geprüft.

**In einem Absatz**: Android nimmt nur Updates an, die mit demselben Schlüssel signiert sind, und Deinstallieren nimmt den Geräteschlüssel mit (Voraussetzung). Deshalb wird jedes Android-Paket mit demselben, außerhalb des Repositorys gehaltenen Schlüssel signiert, und die CI scheitert ohne ihn oder mit dem falschen; die Version hat eine Quelle; nächtliche Dateinamen sind fest, offizielle tragen Version und Codenamen (Entwurf). So ist ein Update immer ein Installieren über die alte Version, und niemand verliert durch ein Update seinen Platz; „erst das Relay, dann die Clients“ hält Alt und Neu gesprächsfähig (Folge).

**Neue Begriffe**: Signaturschlüssel · Fingerabdruck des Zertifikats · darüber installieren · semantische Versionierung (SemVer) · Codename · nightly
