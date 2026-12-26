# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · **Polski** · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Pobierz dla systemu Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Graj w **wersję ze Steam** na kontrolerze DualSense przez Bluetooth lub USB. AlicePad odczytuje dane bezpośrednio z kontrolera i obsługuje przyciski, drążki oraz wibracje za pomocą adaptera XInput. Wystarczy jeden plik. Sterownik wirtualnego kontrolera nie jest potrzebny.

## Pierwsze uruchomienie

1. Zamknij grę, DSX i DS4Windows. W Steam kliknij prawym przyciskiem myszy grę Alice → **Właściwości → Kontroler → Wyłącz Steam Input** tylko dla tej gry.
2. Podłącz DualSense, pobierz **AlicePad.exe** i kliknij plik dwukrotnie.
3. AlicePad przeszuka biblioteki Steam, jednorazowo zainstaluje adapter i uruchomi grę przez Steam. Podczas gry zostaw okno konsoli otwarte. Następnym razem wystarczy uruchomić **AlicePad.exe**.

**Naciśnij panel dotykowy**, aby przełączać się między pulsowaniem młynka do pieprzu, punktem oporu czajnika i swobodnym ruchem spustów. Pierwsze dwa profile dodają też lekki opór na L2. Broń wybierz osobno w grze. Efekty zależą od naciśnięć. AlicePad nie wykrywa wybranej broni ani trafień.

## Pomoc i odinstalowanie

- **Nie znaleziono gry?** W Steam wybierz **Zarządzaj → Przeglądaj pliki lokalne**. Przenieś AlicePad.exe do `Binaries\Win32` obok `AliceMadnessReturns.exe` i uruchom go stamtąd. Potrzebujesz prawa do zapisu i systemu plików obsługującego dowiązania twarde, np. NTFS.
- **Konflikt plików.** AlicePad pozostawi inny plik `xinput1_3.dll` bez zmian. Przed zmianami ustal, z którego moda pochodzi. Nigdy nie kopiuj adaptera do folderu Windows ani do innej gry.
- Jeśli używasz MadnessPatch, w razie konfliktu ustaw `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0`. Aby wyświetlić ikony PlayStation, ustaw `UsePS3ControllerIcons=2`. Pakiet nie zawiera tej łatki.
- Zakończ program skrótem **Ctrl+C**. Aby przetestować lub zresetować spusty, otwórz terminal w folderze pobierania i uruchom `.\AlicePad.exe --menu`. Polecenie `.\AlicePad.exe --verify` sprawdza adapter bez wprowadzania zmian.
- Aby odinstalować program, zamknij grę i AlicePad. Usuń AlicePad.exe, a plik `Binaries\Win32\xinput1_3.dll` usuń **tylko po potwierdzeniu, że pochodzi z AlicePad**. Przywróć poprzednie ustawienie Steam Input.

Nieoficjalny program dla systemu Windows bez podpisu cyfrowego. Przeznaczony do 32-bitowej wersji Steam, kompilacja 7889667. Sprawdzono na standardowym kontrolerze DualSense przez Bluetooth. Nie testowano połączenia USB ani innych wydań. Pakiet nie zawiera plików gry.

[Kompilacja ze źródeł (po angielsku)](README.md#build-from-source)
