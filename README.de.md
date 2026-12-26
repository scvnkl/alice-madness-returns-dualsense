# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Für Windows herunterladen · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Spiele die **Steam-Version** mit einem DualSense über Bluetooth oder USB. AlicePad liest den Controller direkt aus und nutzt einen XInput-Adapter für Tasten, Sticks und Vibration. Eine Datei genügt. Du brauchst keinen Treiber für einen virtuellen Controller.

## Erster Start

1. Schließe das Spiel, DSX und DS4Windows. Klicke in Steam mit der rechten Maustaste auf Alice → **Eigenschaften → Controller → Steam-Eingabe deaktivieren**. Ändere die Einstellung nur für dieses Spiel.
2. Verbinde den DualSense, lade **AlicePad.exe** herunter und starte die Datei per Doppelklick.
3. AlicePad durchsucht deine Steam-Bibliotheken, installiert den Adapter einmalig und startet Alice über Steam. Lass das Konsolenfenster beim Spielen offen. Beim nächsten Mal reicht ein Doppelklick auf **AlicePad.exe**.

**Drücke das Touchpad**, um zwischen den Impulsen der Pfeffermühle, dem Druckpunkt der Teekanne und freien Triggern zu wechseln. Die ersten beiden Profile geben L2 einen leichten Widerstand. Wähle die Waffe im Spiel separat. Die Effekte reagieren auf deine Eingaben. AlicePad erkennt weder die ausgerüstete Waffe noch Treffer.

## Hilfe und Deinstallation

- **Spiel nicht gefunden?** Wähle in Steam **Verwalten → Lokale Dateien durchsuchen**. Lege AlicePad.exe in `Binaries\Win32` neben `AliceMadnessReturns.exe` und starte die Datei dort. Du brauchst Schreibrechte und ein Dateisystem mit Unterstützung für Hardlinks, etwa NTFS.
- **Dateikonflikt.** Eine vorhandene fremde `xinput1_3.dll` bleibt unverändert. Prüfe vor Änderungen, zu welcher Mod sie gehört. Kopiere den Adapter niemals in den Windows-Ordner oder ein anderes Spiel.
- Wenn du MadnessPatch verwendest, helfen bei Konflikten die Einstellungen `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0`. Für PlayStation-Symbole verwende `UsePS3ControllerIcons=2`. Der Patch ist separat erhältlich.
- Beende AlicePad mit **Strg+C**. Zum Testen oder Zurücksetzen der Trigger öffne das Terminal im Downloadordner und führe `.\AlicePad.exe --menu` aus. Mit `.\AlicePad.exe --verify` prüfst du den Adapter, ohne ihn zu verändern.
- Schließe zur Deinstallation Spiel und Programm. Lösche AlicePad.exe und entferne `Binaries\Win32\xinput1_3.dll` **nur, wenn du geprüft hast, dass die DLL zu AlicePad gehört**. Stelle die ursprüngliche Steam-Eingabe wieder her.

Inoffizielles Windows-Programm ohne digitale Signatur für die 32-Bit-Steam-Version, Build 7889667. Mit einem Standard-DualSense über Bluetooth getestet. USB und andere Editionen wurden nicht getestet. Keine Spieldateien enthalten.

[Aus dem Quellcode kompilieren (Englisch)](README.md#build-from-source)
