# Änderungen

## 1.6.2

- Dunkler Modus. In den Einstellungen gibt es die neue Zeile „Darstellung“ mit System, Hell und Dunkel; „System“ folgt dem Gerät. Im Dunkeln ist auch das Logo dunkel gehalten.
- Bausteine aktualisiert: Rust 1.101, die Oberfläche (egui 0.38), die Datenbank (SQLite über rusqlite 0.44) und weitere Bibliotheken.

## 1.6.1

- Einstellungen, Tastenkürzel und „Über FormPly3D Vault“ schließen sich mit einem Klick neben das Fenster. Dahinter löst dieser Klick nichts mehr aus: Wer bisher das X knapp verfehlte, drückte den Knopf darunter, und das Fenster blieb offen. Das Sync-Fenster schließt sich weiter nur mit dem X.

## 1.6.0

- Sync: Eine Datei, deren Name sich auf einem Gerät nicht anlegen lässt, hält den Abgleich dort nicht mehr auf. Das betrifft unter Windows Namen mit ? oder :, sehr lange Namen und eine Datei, die dort steht, wo ihr Ordner hingehört. Bisher blieb jeder Lauf an dieser Datei stehen: Nichts Neueres kam an, nichts ging hoch. Jetzt wird sie auf diesem Gerät übersprungen und im Protokoll mit Namen genannt.
- Sync: Ein Konflikt bei einem sehr langen Dateinamen hält den Abgleich nicht mehr auf: Der Name der Kopie („Name (Konflikt Datum)“) wird am Ende gekürzt, damit das Gerät sie anlegen kann. Bisher blieb jeder Lauf daran stehen, ab etwa 225 Zeichen.
- Sync: Die Einstellungen (sync.json) werden in eine Kopie geschrieben, die dann die Datei ersetzt. Ein Absturz mitten im Schreiben hinterlässt die alten Einstellungen statt einer halben Datei.
- Sync: Eine in IPv6 verpackte IPv4-Adresse (::ffff:192.168.1.5) gilt nicht mehr als eigenes Netz.
- Großer Versionssprung auf 1.6.0 wegen umfangreicher Änderungen am Code. Die Workflows auf GitHub heißen „FormPly3D Vault Windows“ und „FormPly3D Vault Mac“.

## 1.0.10

- Sync prüft zuerst, ob unter der Adresse wirklich ein FormPly3D Sync Server antwortet. Antwortet etwas anderes (falscher Port, Router, fremde Webseite), steht dort „Dies ist kein FormPly3D Sync Server.“, und weder Passwort noch Anmeldung werden gesendet.
- Das Sync-Fenster fragt deshalb zuerst nur nach der Adresse und danach nach dem Konto. Gespeichert wird die Adresse erst, wenn der Server stimmt.
- Auch vor jedem Abgleich wird geprüft. Dateien und Anmeldung bleiben erhalten, der Abgleich läuft von selbst weiter, sobald der richtige Server antwortet. Stimmt die gespeicherte Adresse nicht mehr, lässt sie sich nach „Pausieren“ ohne Abmelden ändern.
- Nach „Pausieren“ oder „Abmelden“ ändert eine verspätete Antwort des Servers nichts mehr. Sie konnte die Anzeige überschreiben oder eine laufende Anmeldung noch abschließen.
- Die Links in „Über FormPly3D Vault“ (Webseiten, Impressum, Datenschutz, Quellcode, Fehler melden, Lizenzen) und „Buy me a coffee“ öffnen den Browser. Bisher passierte beim Anklicken nichts.

## 1.0.9

- FormPly3D-Designs lassen sich wie STL-Dateien als 3D-Vorschau drehen. Dafür muss das Design mit FormPly3D 1.0.8 oder neuer gespeichert sein; ältere zeigen weiter ihr Bild. Liegt im selben Ordner eine Druckdatei (STL, 3MF …), zeigt die Vorschau wie bisher diese.
- Duplikate: Die Zeitangabe ist ausgeschrieben („Zuletzt gesucht vor 6 Stunden.“); mit „Std.“ standen am Satzende zwei Punkte.
- Einstellungen: Die Trennstriche reichen bis an beide Ränder des Fensters.
- Einstellungen: Die Zeilen stehen so dicht wie in FormPly3D; das Fenster wird dadurch niedriger.
- Sync: Als Server-Adresse reicht die Adresse ohne https:// oder http:// (etwa 192.168.178.30:9090). Zuerst wird https probiert, danach http, das aber nur im eigenen Netz. Nach dem Verbinden merkt sich der Vault die vollständige Adresse.
- Sync: Unverschlüsseltes http geht nur noch im eigenen Netz und im VPN, überall sonst ist https nötig. Kontoname und Passwort gehen damit nicht mehr lesbar durchs Internet. Eine früher eingetragene http-Adresse im Internet verbindet nicht mehr.
- „Über FormPly3D Vault“: Links zu Impressum und Datenschutz.

## 1.0.7

- Graue Trennstriche wie in FormPly3D: zwischen den Einstellungen, im Info-Fenster um den Kaffee-Kasten und über den Knöpfen in den Fenstern zum Löschen und im Sync-Fenster. Die Knöpfe beim Löschen stehen jetzt in der Mitte.
- „Rechner“ statt „PC“ in den Texten, weil es den Vault auch für den Mac gibt.
- Gleiches Aussehen wie FormPly3D: normale Knöpfe hellgrau gefüllt statt nur Text, Knöpfe in Fenstern gleich breit mit runden Ecken, alle Fenster öffnen in der Bildschirmmitte, die Menüs (Programm-Menü, Sortieren, Rechtsklick) haben Symbole, kurze Nachfragen stehen komplett mittig, und in den Einstellungen beginnen die Wahlknöpfe an derselben Stelle wie in FormPly3D.
- Knöpfe überall gleich angeordnet: Der Hauptknopf steht rechts, die Knöpfe stehen mittig (Löschen, Senden, Sync-Fenster, Anmelden, Zertifikat bestätigen).
- Duplikate: Neben jeder Kopie steht „Modell“. Ein Klick zeigt rechts das Modell, zu dem sie gehört, mit Vorschau und allen Dateien; so sieht man, wo eine Kopie noch gebraucht wird. Die Duplikate selbst öffnen ohne Modell daneben.
- Endgültig löschen auf einem Netzlaufwerk: Eine gesperrte oder schon fehlende Datei hält die übrigen nicht mehr auf; die Meldung nennt alle, die nicht gelöscht werden konnten.
- Mac: Eine Bibliothek auf der NAS (unter `/Volumes` eingehängt, SMB, AFP, NFS oder WebDAV) wird jetzt als Netzlaufwerk erkannt. Bisher hielt der Mac-Vault sie für einen lokalen Ordner und lud ihre Dateien auf den Sync-Server.
- Die Hinweise zum Löschen sprechen vom „Papierkorb“ statt vom „Papierkorb von Windows“, weil es den Vault auch für den Mac gibt.
- Sync: Ist der Server nicht erreichbar, versucht es der Vault von selbst wieder, erst nach 5 Sekunden, dann in wachsenden Abständen bis zu 5 Minuten. Ein abgebrochener Download oder eine volle Festplatte überspringt eine Datei nicht mehr dauerhaft.
- Bibliotheken aktualisiert; keine bekannten Sicherheitslücken.
- GitHub-Abläufe laufen nur noch mit den Rechten, die sie brauchen.
- Oben in der Titel-Pille sitzen der Name der Bibliothek und das Suchfeld jetzt mittig (bisher etwas zu hoch).
- Obere Leiste: gleicher Abstand über und unter Schriftzug, Titel-Pille und Symbolen (bisher saß alles etwas zu tief). Schriftzug und Titel-Pille haben dort keinen Schatten mehr; er wurde am unteren Rand der Leiste abgeschnitten.

## 1.0.6

- Neuer Stand von FormPly3D Sync (gleiches Protokoll); die Homepage im „Über“-Fenster ist www.FormPly3D.de.

## 1.0.5

### Neue Oberfläche
- Wie FormPly3D: oben links der Schriftzug mit dem Menü (Bibliotheksordner, Neu einlesen, Tastenkürzel, Einstellungen, Über), in der Mitte die Titel-Pille mit dem Namen der Bibliothek, der Suche und „⋯“ für die Reihenfolge, rechts Sync, Einstellungen und Info als kleine Karten.
- Seitenleiste und Details schweben als Karten über dem hellgrauen Hintergrund.
- Der helle Schriftzug auch auf der Willkommensseite und in der README.

### Schneller mit großen Bibliotheken
- Der Vault sucht beim Start nach neuen Dateien, danach nur noch auf Wunsch (F5 oder „Neu einlesen“). Bisher suchte er alle 2 Minuten von vorn und hielt dabei jedes Mal die Vorschauen an; auf der NAS kamen sie so kaum voran. Ändert sich ein Modell, wird nur seine Vorschau neu gemacht statt aller.
- Duplikate nur noch auf Knopfdruck: „Scan starten“ unter „Duplikate“, im Hintergrund. Das Ergebnis bleibt mit dem Zeitpunkt erhalten, auch nach einem Neustart. Bisher rechnete der Vault nach jedem Durchsuchen alles neu, und das Fenster stand still.
- „Je eine behalten, Rest anhaken“ und „Keine“ als graue Pillen.
- Die Slicer-Suche läuft beim Start im Hintergrund und schaut nur noch in die Ordner der bekannten Slicer.
- `langsam.log` im Datenordner nennt jeden Schritt, der das Fenster länger als 0,1 s aufhält.

### NAS und Sync
- Bei einer Bibliothek auf der NAS ist die Anmeldung am Sync-Server jetzt möglich (freiwillig): Der Vault prüft Konto und Sync-Passphrase und erscheint in der Weboberfläche als Gerät. Dateien lädt er weiterhin nicht hoch.
- Mit Anmeldung werden Tags, Notizen und die übrigen gemeinsamen Angaben in `.formply-vault/meta` mit der Sync-Passphrase verschlüsselt. Ein Vault ohne Anmeldung kann sie weder lesen noch ändern. Die Dateien auf der NAS bleiben unverändert.
- Das Ergebnis der Duplikat-Suche teilen sich die PCs einer NAS-Bibliothek: Die anderen müssen die Dateien nicht noch einmal lesen.
- Liegen auf dem Server noch Vault-Dateien aus einem früheren Abgleich, weist das Sync-Fenster darauf hin.
- Fehlen in der Bibliothek mehr als die Hälfte der abgeglichenen Dateien (ab 10), fragt der Sync, statt sie auf dem Server zu löschen: „Vom Server zurückholen“ oder „Trotzdem löschen“.
- Ist der Bibliotheksordner leer (etwa ein nicht verbundenes Laufwerk), bleibt der Index mit Tags und Notizen erhalten.
- Wie lange gelöschte Dateien im Papierkorb des Servers bleiben, sagt jetzt der Server selbst.
- Eine beschädigte Datei auf dem Server hält den Abgleich nicht mehr auf; unveränderte Dateien werden nicht bei jedem Abgleich neu gelesen.
- Die Anmeldung am Server liegt im Schlüsselbund des Systems; Abmelden wartet nicht mehr auf den Server.
- Sync-Einstellungen, Schlüsselbund und Abgleich teilen sich Vault und FormPly3D jetzt in einem gemeinsamen Baustein.

### Bibliothek
- ZIP-Archive werden beim Neu-Einlesen nur geöffnet, wenn sie sich geändert haben (auf der NAS deutlich schneller).
- Dateien öffnen unter Windows über den Explorer: Zeichen wie & oder % im Dateinamen stören nicht mehr.

### Mac
- FormPly3D Vault läuft auf dem Mac (Apple-Chip und Intel): Einstellungen unter „Application Support“, Slicer und FormPly3D werden in „Programme“ gefunden, „Im Finder zeigen“, ⌘ und ⇧ in den Tastenkürzeln. `scripts/build-macos.sh` und der Workflow „Mac-Build“ bauen die DMG.

## 1.0.1

### Bibliothek
- Mülleimer neben „Im Explorer zeigen“: löscht das ganze Modell nach einer Rückfrage. Lokal geht es in den Windows-Papierkorb, auf einem Netzlaufwerk wird endgültig gelöscht (mit roter Rückfrage). Leere Modellordner verschwinden mit.
- Ordnerbaum wie im Explorer: per Pfeil oder Doppelklick auf- und zuklappen, der Zustand bleibt gespeichert.
- Duplikate: Kandidaten werden im Hintergrund ganz gelesen, nur wirklich gleiche Dateien erscheinen. Neu ist „Absichtlich doppelt“, das auch auf anderen PCs gilt.
- Auf Netzlaufwerken sprechen Duplikate und Mülleimer von „endgültig löschen“ statt vom Windows-Papierkorb.
- Vorschaubilder entstehen im Hintergrund, bis zu 8 gleichzeitig; für eine Kachel liest der Vault höchstens 4 Teile.

### Sync
- Der Sync-Client kommt jetzt aus dem Repo FormPly3D Sync und ist derselbe wie in FormPly3D. Dadurch prüft auch der Vault den Kanal jedes Eintrags doppelt (Server und verschlüsselte Daten), Live-Benachrichtigungen anderer Kanäle lösen keinen Abgleich mehr aus, und ungültige Kanalnamen werden abgefangen.

### Oberfläche
- Info-Fenster wie in FormPly3D, mit Link auf www.FormPly3D.de.
- Einstellungen mit denselben Auswahl-Pillen wie in FormPly3D.

### Installation
- Lizenzhinweise zu Name und Logo (`NOTICE.txt`) liegen mit im Programmordner.
- Herausgeber und Copyright „Peter Schäfer (RetroPeter)“ in Setup und Programm.

## 1.0.0

Erste Veröffentlichung.

- Liest den 3D-Druck-Ordner ein (STL, 3MF, OBJ, STEP, G-Code, ZIP …), ohne Dateien zu verschieben oder zu ändern.
- Eigene Vorschaubilder und drehbare 3D-Ansicht, auch bei großen Modellen.
- Kategorien, Tags, Notizen, Favoriten und Suche.
- Mit einem Klick an den Slicer oder an FormPly3D senden, bei mehreren Dateien mit Auswahl.
- Duplikate finden und entfernen.
- Bibliothek auf einem Netzlaufwerk: Tags, Notizen und Favoriten teilen die PCs über den Ordner `.formply-vault`, ohne Server.
- Sync über FormPly3D Sync, Ende-zu-Ende-verschlüsselt.
- Deutsch und Englisch.
