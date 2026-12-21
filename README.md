Angry Birds DVD-Collection (Media Center)

Ein selbst programmiertes Vollbild-Media-Center im klassischen DVD-Menü-Stil, entwickelt in Rust mit der Benutzeroberfläche Slint. Das Programm bündelt Serien, Kinofilme, Bonus-Videos, Musik und Spiele übersichtlich auf einer Oberfläche – ideal für den PC oder per HDMI am Fernseher.

Funktionen

• Serien-Übersicht: Eigene Bereiche und Staffel-Menüs für Piggy Tales (Staffel 1–4), Angry Birds Toons (Staffel 1–3), Angry Birds Stella (Staffel 1–2) und Angry Birds Blues.
• Kinofilme: Eigener Bereich für die drei Angry Birds-Kinofilme.
• Bonus & Extras (300 Plätze): Viel Platz für zusätzliche Clips, Specials oder Let's-Play-Reihen auf 60 Seiten mit Schnellsprung-Navigation (|« und »|).
• Automatische Fortsetzen-Funktion: Merkt sich bei langen Videos (aus Bonus & Extras und Kinofilme) automatisch die zuletzt geschaute Minute und bietet einen direkten Fortsetzen-Button.
• Musikbox (100 Plätze): Integrierter Soundtrack-Player mit Kachel-Ansicht, Play/Pause, Stopp und Loop-Funktion.
• Spiele-Launcher (30 Plätze): Startet eigene PC-Spiele, Mods oder Emulatoren direkt aus dem Menü über .lnk-, .exe- oder .bat-Dateien.
• Charakter-Buch: Interaktives Lexikon mit Bildern und Steckbriefen zu den Figuren (erweiterbar über eigene Text- und Bilddateien).
• DVD-Komfortfunktionen: Play All (spielt eine komplette Staffel am Stück ab), Zufalls-Folge, Vollbild-Umschaltung sowie getrennte Lautstärke-Regler für Menümusik und Videos.

Voraussetzungen (Windows)

• Windows 10 / 11
• VLC Media Player (im Standard-Installationspfad C:\Program Files\VideoLAN\VLC\vlc.exe) für die nahtlose Vollbild-Videowiedergabe.

Ordnerstruktur auf dem PC

Aus Urheberrechtsgründen enthält dieses Repository keine Videodateien, Musik oder Vorschaubilder. Lege einfach folgende Ordner direkt neben der fertigen .exe-Datei an:
Code anzeigen

Hinweise zu den Textdateien (titel.txt)

• In jedem Video-, Musik- und Spiele-Ordner kann eine titel.txt abgelegt werden.
• Jede Zeile entspricht dabei dem Titel des jeweiligen Platzes (Zeile 1 = Platz 1, Zeile 2 = Platz 2 usw.).
• Fehlt die titel.txt oder eine Zeile ist leer, zeigt das Menü automatisch Standardnamen wie Folge 1, Lied 1 oder Spiel 1 an.

Selbst kompilieren (für Entwickler)

Dieses Projekt nutzt Rust und Slint. Zum lokalen Bauen im Projektordner ausführen:
bash
cargo build --release
Die fertige ausführbare Datei liegt anschließend unter target/release/piggy-tales-menu.exe.
