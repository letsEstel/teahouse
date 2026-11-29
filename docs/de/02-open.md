# Kapitel 2　Einen Raum eröffnen

Zurück: [Drei Arten von Plätzen](01-seats.md) · Weiter: [Das Leben eines Beitrags](03-a-post.md)

Ein Raum braucht einen Server. Der billigste Server und ein paar Befehle – reicht das?

Es reicht. Dieses Kapitel geht vom Mieten eines Servers bis zum ersten Problem: vier Befehle und dreimal Einfügen.

## Chen Lis Nachmittag

Chen Li will für die Wutong-Gasse Nr. 3 einen Raum eröffnen. Er hält zwei Dinge auseinander:

- Ein **Haus** ist ein Server, auf dem das Relay läuft. Ein Haus kann viele Räume haben. Wer ein Haus betreibt, ist sein **Betreiber**.
- Ein **Raum** ist der Ort, an dem eine Gruppe eine Sache erledigt. Der Gastgeber entscheidet im Raum und muss nicht der Betreiber sein; und der Betrieb des Hauses gibt dem Betreiber kein Wort in seinen Räumen.

Chen Li ist beides zugleich. Sein Nachmittag:

| Schritt | Wo | Was | Ergebnis |
|---|---|---|---|
| 1 | Online | Einen Linux-Server mieten | Eine öffentliche Adresse, etwa `203.0.113.7` |
| 2 | Sein Rechner | Das Relay hinüberkopieren, das Installationsprogramm ausführen | Eine Gründungseinladung |
| 3 | Teehaus-App | „Einem Raum beitreten“, die Gründungseinladung einfügen | Er ist Gastgeber |
| 4 | Teehaus-App | „Jemanden an den Tisch einladen“, die Einladung in den Chat des Hofs schicken | Zhou Xiaoman, Tante Wang … nehmen Platz |
| 5 | Teehaus-App | „Problem einbringen“: Kaum freie Parkplätze im Hof | Problem 0001, für alle sichtbar |

Ab Schritt 3 fasst er den Server nicht mehr an.

## Schritt 1: der Server

Debian 12 oder Ubuntu 22.04 oder neuer, eine öffentliche Adresse, ssh-Anmeldung als root oder mit `sudo`. Die billigste Stufe reicht: 1 Kern, 2 GB Arbeitsspeicher, 20 GB Platte; Anbieter wie Hetzner oder Netcup verlangen ein paar Euro im Monat.

Wer es erst allein ausprobieren will, ohne Server: siehe Übung.

## Schritt 2: Installation

Auf dem eigenen Rechner [teahouse-relay-linux-x86_64.tar.gz](https://github.com/letsEstel/teahouse/releases/download/nightly/teahouse-relay-linux-x86_64.tar.gz) herunterladen, dann:

```sh
scp teahouse-relay-linux-x86_64.tar.gz root@203.0.113.7:
ssh root@203.0.113.7
tar xzf teahouse-relay-linux-x86_64.tar.gz && cd teahouse-relay
sh deploy/install.sh --binary ./teahouse-relay --found wutong --name "梧桐里三号院"
```

`wutong` ist die Kennung des Raums: nur Kleinbuchstaben, Ziffern und `-`; sie erscheint in Adressen. `--name` ist der Name, den die Leute sehen, in beliebiger Schrift.

Das Installationsprogramm hat sieben Schritte und gibt je Schritt eine Zeile aus. Am Ende:

```text
茶馆 Relay 装好了 · The relay is ready.
  地址 · address:  teahouse@203.0.113.7
  检查 · check:    sudo -u teahouse /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse check
  日志 · audit:    /var/lib/teahouse/log/audit.log

开张邀请 · Founding invitation（一次性，7 天内有效 · one-time, valid 7 days）
  把下面这一整行发给要当东家的人，让他在客户端里粘贴：
  Send this whole line to the person who will be the host; they paste it into the client:

    TH-6G1B-T5QX-TJQ2-EB19@203.0.113.7
```

Die letzte Zeile ist die Gründungseinladung. Nach `TH-` kommt ein Einmalcode, nach `@` die Adresse des Hauses. Diese Zeile wurde wirklich auf einem Test-Relay erzeugt; deine sieht anders aus.

Solange niemand sie einlöst, gibt es den Raum nicht. An die falsche Person geschickt, oder sieben Tage vorbei: eine neue erzeugen.

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse found wutong --name "梧桐里三号院" --address 203.0.113.7
```

### Was das Installationsprogramm anfasst

| Fasst an | Lässt in Ruhe |
|---|---|
| Installiert OpenSSH, git und ssh-keygen, falls sie fehlen | Andere Benutzer |
| Legt das Relay nach `/usr/lib/teahouse/`, auf dem ganzen Pfad nur für root schreibbar | Jede sshd-Einstellung außerhalb von `Match User teahouse` |
| Legt einen Systembenutzer `teahouse` ohne Rechte an; alle Daten liegen in `/var/lib/teahouse` | Jeden Port außer dem, den sshd schon nutzt |
| Fügt einen sshd-Abschnitt hinzu, der nur für den Benutzer `teahouse` gilt, und lädt sshd neu | |
| Schaltet eine tägliche Integritätsprüfung ein | |

Ein zweiter Lauf ist ungefährlich. Zum Aktualisieren das neue `teahouse-relay` hinlegen und denselben Befehl erneut ausführen.

Ist das ssh des Servers anderweitig belegt, oder lieber mit Docker:

```sh
docker build -f deploy/docker/Dockerfile -t teahouse-relay .
docker run -d --name teahouse -p 22:22 -v teahouse:/var/lib/teahouse --restart unless-stopped teahouse-relay
```

Ist Port 22 belegt, `-p 2222:22` verwenden; die Adresse wird `teahouse@203.0.113.7:2222`. Alle Daten liegen im Volume `teahouse`.

## Schritt 3: Gastgeber werden

In der App „Einem Raum beitreten“ tippen, die ganze Gründungseinladung einfügen (eine ganze Chatnachricht geht auch; die App findet den Code), einen Namen schreiben, „Platz nehmen“ tippen.

In diesem Moment passieren drei Dinge:

1. Beim ersten Öffnen hat die App auf diesem Gerät schon einen **Geräteschlüssel** erzeugt. Er verlässt das Gerät nie, und niemand muss ihn sehen.
2. Beim Einlösen gibt die App die öffentliche Hälfte des Schlüssels an das Haus.
3. Das Haus legt den Raum `wutong` an und schreibt diesen Schlüssel auf den Gastgeberplatz im Sitzplan.

Kein Konto, kein Passwort. „Wer du bist“ heißt „welchen Schlüssel du hältst“. Kapitel 5 erklärt, warum.

Jede Person im Sitzplan hat eine Kennung. Sie wird aus den ASCII-Buchstaben und Ziffern des Namens gebildet: `Wang Li` wird `wang-li`; ein Name ohne ASCII-Buchstaben bekommt `m1`, `m2` und so weiter. Beim Einlösen mit dem Namen „陈立“ war die Kennung `m1`. Die Kennung ändert sich nie; der Name jederzeit.

## Schritt 4: Leute einladen

Der Gastgeber tippt „Jemanden an den Tisch einladen“, wählt „Platz als“ (Gast oder Gehilfe: ein Raum hat höchstens einen Gehilfen) und „Gültig für“ (1 bis 30 Tage, standardmäßig 7) und kann einen Namen vorschlagen. „Einladung erstellen“, dann „Einladung kopieren“ ergibt eine Nachricht wie:

```text
Du bist in den Raum „Wutong-Gasse Nr. 3“ eingeladen. Öffne Teehaus, wähle „Einem Raum beitreten“ und füge diese ganze Nachricht ein: TH-…@203.0.113.7
```

In den Chat des Hofs schicken, oder an eine Person. Sie fügt sie in die App ein, schreibt ihren Namen und nimmt Platz.

- Eine Einladung gilt einmal.
- Ein Name gehört seinem Träger: Der vom Gastgeber vorgeschlagene Name ist nur vorausgefüllt; die eingeladene Person kann ihn ändern.
- Ein Einladungscode hat 80 Zufallsbits. Das Haus begrenzt das Einlösen: höchstens 30 Versuche pro Minute von allen zusammen, höchstens 5 Fehlversuche pro Stunde und Schlüssel. Bei 30 pro Minute dauert das Erraten einer Einladung im Mittel 3,8 × 10¹⁶ Jahre.

## Schritt 5: das erste Problem

Der Gastgeber (oder der Gehilfe) tippt unter „Probleme“ auf „Problem einbringen“, schreibt Titel und Text und dann „Im Raum einbringen“.

Am besten hat der Text drei Teile: Ist-Zustand, Ziel, Rahmenbedingungen. Die 0001 der Wutong-Gasse lautet:

> **Ist-Zustand** 42 Stellplätze, 57 gemeldete Anwohnerautos. Ab 19:00 ist alles belegt, etwa 8 Plätze dauerhaft von Fremdfahrzeugen.
> **Ziel** Bis Jahresende hat jeder Haushalt einen verlässlichen Stellplatz; Fremdfahrzeuge belegen weniger als 2 Plätze.
> **Rahmenbedingungen** Keine neue Flächenversiegelung; keine Zusatzgebühren der Hausverwaltung; der Eigentümerbeirat muss zustimmen.

Von nun an gilt jeder Eintrag im Raum einem Problem: Dieser Plan wurde für 0001 geschrieben, dieser Beitrag unter 0001 gesagt. Ein Gast, der ein neues Problem möchte, tippt „Problem vorschlagen“; es geht an den Gastgeber zum Übernehmen.

## Genau gelesen

Der Abschnitt, den das Installationsprogramm sshd hinzufügt, ist diese Datei. sshd ist das Programm auf dem Server, das ssh-Verbindungen annimmt und Schlüssel prüft; Kapitel 3 fängt bei null an.

<!-- aus deploy/sshd/teahouse.conf -->
```text
Match User teahouse
    AuthenticationMethods publickey
    PubkeyAuthentication yes
    PasswordAuthentication no
    KbdInteractiveAuthentication no
    PubkeyAcceptedAlgorithms ssh-ed25519
    AuthorizedKeysFile none
    AuthorizedKeysCommand /usr/lib/teahouse/teahouse-relay --root /var/lib/teahouse authorized-keys --key %k
```

**Was sie tut**: Die erste Zeile zäunt alles Folgende auf den einen Benutzer `teahouse` ein. Dann: nur Schlüssel, keine Passwörter; nur ed25519-Schlüssel; und ob ein Schlüssel bekannt ist, steht nicht in einer Datei, sondern das Relay wird jedes Mal gefragt.

**Warum so**: Das root-Konto, mit dem sich der Betreiber anmeldet, behält jede Einstellung; die Installation von Teehaus kann den Betreiber nicht aussperren. Weil Schlüssel „jedes Mal beim Relay“ nachgeschlagen werden, gilt eine Änderung des Sitzplans ab der nächsten Verbindung; es gibt keine Schlüsselliste, die veralten kann.

Das Installationsprogramm hat noch eine lesenswerte Prüfung:

<!-- aus deploy/install.sh -->
```sh
  [ "$1" = 0 ] || die "$d 不属于 root · not owned by root (sshd will refuse it)"
  case "$2" in *[2367]?|*?[2367]) die "$d 可被他人写入（权限 $2）· writable by group/others (sshd will refuse it)" ;; esac
```

**Was sie tut**: Vom Verzeichnis des Relays aufwärts, Stufe für Stufe: gehört es root? Können andere schreiben? Scheitert eine Stufe, bricht die Installation ab.

**Warum so**: sshd startet das Relay bei jeder Verbindung. Wer dieses Programm austauschen könnte, könnte bestimmen, wer hereinkommt. Deshalb weigert sich sshd selbst, ein Programm auszuführen, auf dessen Pfad ein Verzeichnis liegt, in das andere schreiben können; es schreibt eine Zeile ins Protokoll und lehnt dann jeden Schlüssel ab. Das Installationsprogramm prüft vorher, und macht aus einem Fehler, den man um Mitternacht findet, eine Zeile bei der Installation.

## Übung

**Auf dem eigenen Rechner (Linux oder WSL)**, im Wurzelverzeichnis des Repositorys:

```sh
scripts/dev-stack.sh
```

Es startet lokal ein Relay, legt sechs Beispielräume an und öffnet die Oberfläche. Ein Telefon erreicht WSL auf dem Rechner nicht; für Telefon oder andere Leute braucht es den Server oben.

**Auf einem echten Server**, nach der Installation:

```sh
sudo -u teahouse teahouse-relay --root /var/lib/teahouse list
sudo -u teahouse teahouse-relay --root /var/lib/teahouse check
```

**Ergebnis**: Nach dem Einlösen der Gründungseinladung zeigt `list` den Raum `wutong`; `check` gibt eine Zeile mit `ok`, der Kennung des Raums, der Zahl der Plätze und der Kennung des Gastgebers aus. Ein zweites Gerät, das eine Gasteinladung einlöst, zeigt Problem 0001.

## Alltag

| Um | So |
|---|---|
| Zu sehen, welche Räume offen sind | `sudo -u teahouse teahouse-relay list` |
| Gesundheitsprüfung | `sudo -u teahouse teahouse-relay check` (läuft auch täglich) |
| Wer was getan hat | `/var/lib/teahouse/log/audit.log`, eine Zeile pro Ereignis |
| Abgelehnte Anmeldungen, Weiterleitungsversuche | `journalctl -u ssh` |
| Sichern | Ganz `/var/lib/teahouse`. Jedes Mitglied hält ebenfalls eine vollständige Kopie |
| Aktualisieren | Das neue `teahouse-relay` hinlegen, `install.sh` erneut ausführen |
| Einen weiteren Raum eröffnen | Der `found`-Befehl oben, mit einer anderen Kennung |

## Fünf Dinge, die jedes Mitglied wissen sollte

1. **Die App nicht deinstallieren, bevor es ein zweites Gerät gibt.** Der Geräteschlüssel gehört zu den Daten der App; Deinstallieren löscht ihn, und das Gerät ist nicht mehr du. Zum Aktualisieren über die alte Fassung installieren.
2. **Telefon und Rechner können denselben Platz teilen.** Auf einem Gerät, das schon Platz hat, „Meine Geräte“ öffnen, „Gerät hinzufügen“ tippen und einen Kopplungscode bekommen; ihn innerhalb von 10 Minuten auf dem neuen Gerät unter „Einem Raum beitreten“ einfügen. Jeder Raum, in dem du sitzt, kommt mit. Bis zu 5 Geräte pro Person.
3. **Ein Gerät verloren?** Auf einem anderen unter „Meine Geräte“ entfernen. Es kommt in keinen deiner Räume mehr hinein, und neue mit ihm signierte Commits werden nicht mehr angenommen. Alle verloren? Den Gastgeber um eine neue Einladung bitten.
4. **Nach dem Entfernen vom Platz** zeigt der Bildschirm „kein Platz mehr“. Die Kopie auf dem Gerät bleibt: lesen und ganz mitnehmen geht, schreiben nicht mehr.
5. **Die Daten gehören euch.** Unter „Archiv“ exportiert „Den ganzen Raum mitnehmen“ die ganze Geschichte und alle Anhänge.

## Noch nicht

- Inhalte sind nicht verschlüsselt. Der Betreiber kann jeden Raum des Hauses lesen; das Haus sollte also jemandem gehören, dem die Mitglieder vertrauen.
- Beim Einlösen einer Einladung sieht das Gerät das Haus zum ersten Mal und merkt sich sein „Türschild“ (den Host-Schlüssel). Dieses erste Mal ist blindes Vertrauen: Gäbe sich jemand genau in diesem Moment als das Haus aus, merkte sich das Gerät das falsche Schild. Kapitel 14 behandelt die Einzelheiten und den Weg nach vorn.
- Hosting (jemand anderes betreibt das Haus, du buchst nur einen Raum) gibt es noch nicht.

## Zusammenfassung

**In einem Wort**: Eröffnung.

**In einem Satz**: Ein Installationsbefehl eröffnet ein Haus; eine Gründungseinladung schafft einen Raum und seinen Gastgeber.

**In einem Absatz**: Gewöhnliche Leute können und sollten sich nicht um einen Server kümmern müssen (Voraussetzung). Deshalb schrumpft alles auf dem Server zu einem Installationsbefehl, der beliebig oft laufen darf; alles danach, Platz nehmen, einladen, Probleme einbringen, geschieht in der App durch Einfügen, mit einem Schlüssel, den das Gerät selbst erzeugt (Entwurf). So kostet ein Raum einen gemieteten Server, und Betreiber und Gastgeber können zwei Personen sein, ohne dass der Betreiber im Raum etwas zu sagen hat (Folge).

**Neue Begriffe**: Haus (das Relay) · Betreiber · Gründungseinladung · Einladung · Geräteschlüssel · Kennung · sshd · ed25519
