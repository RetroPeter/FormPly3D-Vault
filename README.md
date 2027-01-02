<p align="center">
  <img src="branding/lockup/formply3d-vault-lockup-light.svg" alt="FormPly3D Vault" width="420">
</p>

<h1 align="center">FormPly3D Vault</h1>

<p align="center">🇩🇪 <b>Deutsch</b> | 🇬🇧 <a href="README.en.md">English</a></p>

<p align="center"><a href="https://www.FormPly3D.de">www.FormPly3D.de</a></p>

<p align="center"><a href="https://www.buymeacoffee.com/RetroPeter"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me A Coffee" height="60" width="217"></a></p>

**FormPly3D Vault** ist die Bibliothek für deine 3D-Druck-Dateien unter Windows und auf dem Mac. Der Vault
liest einen Ordner mit STL-, 3MF-, OBJ-, STEP-, G-Code- und ZIP-Dateien ein, erstellt selbst
Vorschaubilder, ordnet alles nach Kategorien und schickt Modelle mit einem Klick an deinen
Slicer oder an [FormPly3D](https://github.com/RetroPeter/FormPly3D). Mit
[FormPly3D Sync](https://github.com/RetroPeter/FormPly3D-Sync) bleibt die Bibliothek auf
allen Rechnern gleich, Ende-zu-Ende-verschlüsselt.

> Deine Dateien bleiben, wo sie sind. Der Vault verschiebt und ändert nichts an deinen
> Dateien. Tags, Notizen und Favoriten stehen in einem eigenen Index. Nur wenn mehrere Rechner
> die Bibliothek teilen, legt er dafür den versteckten Ordner `.formply-vault` an.

<p align="center">
  <img src="docs/img/screenshot.png" alt="FormPly3D Vault mit Kacheln, Kategorien und drehbarer 3D-Vorschau" width="900">
</p>

## Funktionen

- **Eigene Vorschaubilder:** Der Vault rendert STL, OBJ, 3MF und Modelle in ZIP-Dateien
  selbst, ohne Grafikkarte, im FormPly-Farbverlauf. Mehrteilige Modelle liegen nebeneinander
  wie auf der Druckplatte, flache Teile werden von schräg oben gezeigt. Im Hintergrund
  bereitet der Vault die Vorschauen aller Modelle vor, auch während er die Bibliothek
  durchsucht; danach erscheint jede Kachel sofort, auch von der NAS. Ändert sich ein Modell,
  wird nur seine Vorschau neu gemacht
- **Lokale Vorschauen:** Auf Wunsch nimmt der Vault Bilder aus dem Modellordner (JPG, PNG …)
  und die in 3MF- und G-Code-Dateien eingebetteten Vorschauen. Ein Titelbild lässt sich auch
  von Hand wählen
- **Drehbare 3D-Ansicht:** Jedes Modell lässt sich in der Vorschau mit der Maus drehen, auch
  große mit Millionen Dreiecken
- **Zwei Arten zu ordnen:** **Pro Ordner** (ein Ordner ist ein Modell, z. B. eine Figur aus
  mehreren STLs) oder **Pro Datei** (jede Datei ist ein Modell, Ordner sind Kategorien).
  Einzelne Ordner lassen sich in Einzelmodelle aufteilen und wieder zusammenfassen
- **Suchen und filtern:** nach Name, Tag, Kategorie, Dateiname und Notiz, dazu Kategorien
  als Baum, Tags, Formate und Favoriten. Sortieren nach Name, Datum, Größe oder Kategorie.
  Der Kategorienbaum klappt wie im Explorer über den Pfeil oder per Doppelklick auf und zu
  und merkt sich, was offen ist; die linke Leiste lässt sich breiter ziehen
- **Tags, Notizen, Favoriten:** auch für mehrere Modelle auf einmal (Strg+Klick,
  Umschalt+Klick, Strg+A)
- **Druckdaten:** Drucker, Material, Düse, Schichthöhe, Druckzeit und Filament aus 3MF- und
  G-Code-Dateien
- **An den Slicer senden:** Doppelklick oder Knopf öffnet das Modell im Slicer. Bei mehreren
  Dateien wählst du in einem Fenster aus, welche mitgehen. Erkannt werden Anycubic Slicer
  Next, UltiMaker Cura, PrusaSlicer, OrcaSlicer, Bambu Studio, Creality Print und ELEGOO
  SatelLite; jedes andere Programm lässt sich auswählen
- **An FormPly3D senden:** STEP, IGES, STL, 3MF, OBJ, glTF und `.formply` öffnen sich direkt
  in FormPly3D
- **Modell löschen:** Der Mülleimer neben „Im Explorer zeigen“ legt alle Dateien eines
  Modells in den Papierkorb (auf einem Netzlaufwerk: endgültig löschen, nach deutlicher
  Rückfrage)
- **Duplikate finden:** 3D- und Druckdateien mit gleichem Inhalt, die größten zuerst. Gesucht
  wird nur auf Knopfdruck (**„Scan starten“** unter „Duplikate“), im Hintergrund. Es zählt der
  Inhalt, nicht der Name: Mögliche Duplikate liest der Vault ganz und vergleicht sie Byte für
  Byte, nur geprüfte Gruppen erscheinen. Das Ergebnis bleibt mit dem Zeitpunkt der Suche
  erhalten, auch nach einem Neustart; hat sich die Bibliothek seither geändert, sagt der Vault
  es dazu. Neben jeder Kopie zeigt **„Modell“** rechts das Modell, zu dem sie gehört, mit
  Vorschau und allen Dateien; so sieht man, wo eine Kopie noch gebraucht wird. Überzählige
  Kopien anhaken und in den Papierkorb verschieben (auf einem Netzlaufwerk: löschen); von jeder
  Gruppe bleibt immer eine Datei. Was bewusst mehrfach da
  ist, blendet **„Absichtlich doppelt“** aus, auch auf den anderen Rechnern. Bei einer Bibliothek
  auf der NAS übernehmen die anderen Rechner das Ergebnis, statt alles noch einmal zu lesen
- **Bibliothek auf der NAS:** Liegt die Bibliothek auf einem Netzlaufwerk, unter
  `\\server\freigabe` oder auf dem Mac auf einer unter `/Volumes` eingehängten Freigabe, öffnen
  alle Rechner denselben Ordner. Tags, Notizen & Co. teilen sie
  automatisch, ganz ohne Sync-Server (siehe [Sync](#sync)). Systemordner der NAS wie
  `@eaDir`, `#recycle` und `#snapshot` überspringt der Vault
- **Schnelles Einlesen mit Fortschritt:** Große Dateien liest der Vault nur stichprobenartig
  (Anfang, Ende, Mitte), so geht auch eine große Bibliothek auf der NAS deutlich schneller. Was er
  gerade tut, zeigt er mit Zahlen und Balken. Ist ein Ordner einmal nicht erreichbar, bleiben
  seine Modelle samt Tags und Notizen im Index. Nach neuen Dateien sucht der Vault beim Start,
  danach nur auf Wunsch: **F5** oder „Neu einlesen“ im Menü. So entstehen die Vorschauen in Ruhe
  und ohne Unterbrechung
- **Sync:** über FormPly3D Sync mit denselben Konten und derselben Verschlüsselung wie
  FormPly3D, in einem eigenen Kanal (siehe [Sync](#sync))
- **Deutsch und Englisch**, umschaltbar in den Einstellungen
- **Hell oder dunkel:** Die Darstellung folgt dem System oder bleibt fest hell oder dunkel,
  umschaltbar in den Einstellungen

## Installieren

Unter [Releases](https://github.com/RetroPeter/FormPly3D-Vault/releases) liegt
`FormPly3D-Vault-Setup-<Version>.exe`. Das Setup installiert für alle Benutzer nach
`C:\Programme\FormPly3D Vault` (Windows fragt dafür nach Administratorrechten), legt einen
Eintrag im Startmenü und auf Wunsch eine Desktop-Verknüpfung an. Deinstallieren geht wie gewohnt
über die Windows-Einstellungen.

Voraussetzung: Windows 10 oder 11, 64 Bit. Ein Update installierst du einfach über die alte
Fassung, Bibliothek und Einstellungen bleiben erhalten.

**Mac:** Unter Releases liegt `FormPly3D-Vault-<Version>-macOS.dmg` (Apple-Chip und Intel, ab
macOS 11). DMG öffnen und FormPly3D Vault in „Programme“ ziehen. Beim ersten Start fragt macOS
nach, weil die App nicht bei Apple notarisiert ist: Rechtsklick auf die App › Öffnen.

## Erste Schritte

1. Beim ersten Start den **Bibliotheksordner** wählen, also den Ordner mit deinen
   3D-Druck-Dateien
2. Wählen, ob **ein Ordner ein Modell** ist oder **jede Datei einzeln** zählt. Das lässt sich
   später in den Einstellungen ändern
3. Der Vault liest den Ordner ein und erstellt die Vorschaubilder. Bei großen Bibliotheken
   dauert das beim ersten Mal eine Weile, danach liest er nur noch Neues und Geändertes

Neue Dateien im Ordner liest der Vault beim Start ein, zwischendurch mit **F5**.

## Sync

Der Vault gleicht seine Bibliothek über
[FormPly3D Sync](https://github.com/RetroPeter/FormPly3D-Sync) ab, Version **1.0 oder neuer**.
Er nutzt dieselben Konten und dieselbe Sync-Passphrase wie FormPly3D, aber einen eigenen
**Kanal** (`vault`): FormPly3D sieht keine Vault-Dateien und umgekehrt.

1. Oben rechts auf die **Wolke** klicken
2. Server-Adresse, Benutzer, Passwort und einen Gerätenamen eintragen
3. Den **Fingerabdruck** des Server-Zertifikats mit der Statusseite des Servers vergleichen
   und vertrauen
4. Die **Sync-Passphrase** eingeben, dieselbe wie in FormPly3D

Abgeglichen wird die ganze Bibliothek mit Bildern, Anleitungen und ZIP-Dateien. Gelöschte
Dateien bleiben 60 Tage im Papierkorb des Servers, von jeder Datei bleiben die letzten drei
Fassungen. Dateien über der Größengrenze des Servers (Standard 1024 MB) überspringt der Vault
und nennt sie im Protokoll. Der Punkt an der Wolke zeigt den Stand: grün aktuell, orange
gleicht ab, rot Fehler.

Tags, Notizen, Favoriten, Titelbilder und aufgeteilte Ordner gehen mit: Jeder Rechner schreibt
seine Änderungen in eine eigene Datei unter `.formply-vault/meta` in der Bibliothek, und der
Sync bringt sie zu den anderen. Pro Modell gilt die jüngste Änderung.

### Bibliothek auf einem Netzlaufwerk

Liegt die Bibliothek auf einer NAS (Netzlaufwerk wie `Z:` oder ein Pfad wie
`\\DISKSTATION\Daten\3D-Druck`), lädt der Vault **keine Dateien** auf den Sync-Server: Sie
liegen ja schon zentral, und jeder Rechner öffnet denselben Ordner. Nur Tags, Notizen, Favoriten,
Titelbilder, aufgeteilte Ordner und das Ergebnis der Duplikat-Suche werden zwischen den Rechnern
geteilt, über denselben Ordner `.formply-vault/meta`. Dafür braucht es keinen Sync-Server.

Die **Anmeldung am Sync-Server** ist hier freiwillig. Im Sync-Fenster mit Server, Benutzer,
Passwort und Sync-Passphrase anmelden:

- Der Vault prüft Konto und Sync-Passphrase und erscheint in der Weboberfläche des Servers
  als Gerät.
- Tags, Notizen und die übrigen Angaben in `.formply-vault/meta` werden mit der
  Sync-Passphrase **verschlüsselt**. Ein Vault ohne Anmeldung kann sie dann weder lesen noch
  ändern; alle Rechner brauchen dieselbe Passphrase.
- **Verschlüsselt werden nur diese Metadaten.** Die Dateien auf der NAS bleiben unverändert
  und für jeden lesbar, der Zugriff auf die Freigabe hat. Wer zugreifen darf, legst du auf der
  NAS fest (Rechte der Freigabe).
- Ohne die Sync-Passphrase lassen sich verschlüsselte Tags und Notizen nicht
  wiederherstellen. Die Dateien selbst sind davon nicht betroffen.

Ist der Server einmal nicht erreichbar, entsperrt der Vault die Metadaten mit der gemerkten
Passphrase trotzdem. Liegen auf dem Server noch Vault-Dateien aus einem früheren Abgleich,
weist das Sync-Fenster darauf hin; sie lassen sich in der Weboberfläche des Servers mit
**„Vault-Daten leeren“** entfernen.

## Einstellungen

| Einstellung | Bedeutung |
|---|---|
| **Sprache / Language** | Deutsch oder Englisch |
| **Bibliothek** | der Ordner mit deinen 3D-Druck-Dateien |
| **Modelle bilden** | Pro Ordner oder Pro Datei |
| **Kachelgröße** | Klein, Mittel oder Groß |
| **Slicer** | automatisch der erste gefundene oder ein bestimmtes Programm |
| **FormPly3D** | wird automatisch gefunden, sonst hier auswählen |
| **Lokale Vorschauen verwenden** | Ein: Bilder aus dem Ordner und eingebettete Vorschauen; Aus: alles selbst rendern |
| **Vorschaubilder** | alle neu erstellen |

## Tastenkürzel

| Taste | Was |
|---|---|
| Strg+F | Suchen |
| F5 | Bibliothek neu einlesen |
| Esc | Auswahl aufheben, Vorschau schließen |
| Strg+A | alle Modelle auswählen |
| Strg+Klick, Umschalt+Klick | mehrere Modelle, einen Bereich auswählen |
| Doppelklick | im Slicer öffnen |
| Rechtsklick | Menü des Modells |
| F1 | Übersicht der Tastenkürzel |

## Formate

| Format | Erkannt | Eigene Vorschau | An Slicer | An FormPly3D |
|---|---|---|---|---|
| STL, OBJ | ✓ | ✓ | ✓ | ✓ |
| 3MF | ✓ | ✓, auch eingebettetes Bild | ✓ | ✓ |
| ZIP mit Modellen | ✓ | ✓ (Modelle im Archiv) | | |
| STEP, IGES | ✓ | | ✓ | ✓ |
| glTF | ✓ | | | ✓ |
| AMF, PLY | ✓ | | ✓ | |
| `.formply` | ✓ | drehbar (ab mit FormPly3D 1.0.8 gespeichert), sonst Bild aus der Datei | | ✓ |
| G-Code, BGCode | ✓ | eingebettetes Bild | ✓ | |
| Bilder, PDF, Text | als Teil des Modells | als Titelbild | | |

## Wo die Daten liegen

| Was | Ort |
|---|---|
| Einstellungen, Sync-Anmeldung | `%APPDATA%\FormPly3D Vault` (Mac: `~/Library/Application Support/FormPly3D Vault`) |
| Index (Tags, Notizen, Favoriten), Vorschaubilder, `absturz.log`, `langsam.log` (Schritte, die das Fenster länger als 0,1 s aufhalten) | `%LOCALAPPDATA%\FormPly3D Vault` (Mac: `~/Library/Caches/FormPly3D Vault`) |
| Sync-Stand der Bibliothek | Ordner `.formply-sync` im Bibliotheksordner |
| Gemeinsame Tags, Notizen & Co. (NAS oder Sync) | Ordner `.formply-vault/meta` im Bibliotheksordner, eine Datei pro Rechner |
| Sync-Zugang | Windows-Anmeldeinformationsverwaltung bzw. Schlüsselbund am Mac („FormPly 3D Sync“) |

Den Index kannst du löschen, der Vault baut ihn neu auf. Dabei gehen nur Tags, Notizen,
Favoriten und Titelbilder verloren, außer die Bibliothek wird geteilt (NAS oder Sync): Dann
holt er sie aus `.formply-vault/meta` zurück.

## Selbst bauen

Rust laut [`rust-toolchain.toml`](rust-toolchain.toml):

```bash
git clone https://github.com/RetroPeter/FormPly3D-Vault.git && cd FormPly3D-Vault
cargo test --workspace
cargo run --release -p formply3d-vault
```

Für Windows unter Linux (MinGW und NSIS): `scripts/build-windows.sh` baut
`FormPly3D-Vault.exe` und das Setup nach `dist/windows`. Unter Windows mit
`TARGET=x86_64-pc-windows-msvc ./scripts/build-windows.sh` (Git Bash).

Auf dem Mac baut `scripts/build-macos.sh` FormPly3D Vault.app und die DMG nach `dist/macos`
(Xcode oder die Command Line Tools werden gebraucht).

Auf GitHub baut **Actions › FormPly3D Vault Windows › Run workflow** die Tests und die Exe,
**Actions › FormPly3D Vault Mac › Run workflow** die DMG; das Ergebnis liegt danach als Download beim Lauf.

## Projektaufbau

```
apps/vault            die Windows-App (Oberfläche, Hintergrundarbeit, Sync-Fenster)
crates/vault-core     Einlesen, Dateiarten, Index (SQLite), Tags, Duplikate, 3MF/G-Code-Daten
crates/vault-render   Netze laden (STL, OBJ, 3MF, ZIP) und Software-Renderer für die Vorschau
branding/             Logo, Icons, Schriftzüge
packaging/windows     Setup (NSIS)
scripts/              Build-Skripte
```

Den Sync-Client (Verschlüsselung, Sync-API, Ordnerabgleich) teilen sich FormPly3D und FormPly3D Vault:
Cargo lädt ihn beim Bauen aus [`FormPly3D-Sync/rust/formply-sync`](https://github.com/RetroPeter/FormPly3D-Sync/tree/main/rust/formply-sync).

## Zweckbestimmung

FormPly3D Vault ist ein kostenloses, nicht-kommerzielles Open-Source-Werkzeug zum Verwalten,
Durchsuchen und Vorschauen von 3D-Druck-Dateien. Es verändert keine Modelle und beurteilt nicht,
ob ein Modell für einen Einsatzzweck geeignet ist. Maße, Skalierung und ein geschlossenes Netz
prüft, wer druckt, im Slicer. Die vollständigen Hinweise stehen in der App unter „Info“. Fehler bitte über die [Issues](https://github.com/RetroPeter/FormPly3D-Vault/issues) melden.

## Unterstützen

FormPly3D, FormPly3D Sync und FormPly3D Vault sind kostenlos und frei. Wenn du das Projekt
unterstützen willst, freue ich mich über einen Kaffee.

<p align="center"><a href="https://www.buymeacoffee.com/RetroPeter"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me A Coffee" height="60" width="217"></a></p>

## Lizenz

© 2026 Peter Schäfer (RetroPeter) · [www.FormPly3D.de](https://www.FormPly3D.de) · [www.RetroPeter.de](https://www.RetroPeter.de)

FormPly3D Vault ist freie Software unter der
[GNU Affero General Public License v3.0 oder später](LICENSE) (AGPL-3.0-or-later).

**Name und Logo** „FormPly3D“, „FormPly3D Sync“, „FormPly3D Vault“ und das FormPly-Logo sind
davon ausgenommen (AGPL-3.0, Abschnitt 7 c und e): Wer FormPly3D Vault weitergibt, muss einen eigenen
Namen und ein eigenes Logo verwenden und darf seine Fassung nicht als das Original ausgeben.
Offizielle Fassungen veröffentlicht nur der Urheber. Einzelheiten stehen in [`NOTICE.md`](NOTICE.md).

Die verwendeten freien Bestandteile und ihre Lizenzen stehen in
[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
