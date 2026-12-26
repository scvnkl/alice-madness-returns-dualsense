# AlicePad · Alice: Madness Returns

**English** · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Download for Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Play the **Steam edition** with a DualSense over Bluetooth or USB. AlicePad reads the controller directly and passes buttons, sticks and rumble through a small XInput adapter. One standalone file. No virtual controller driver.

## First launch

1. Close the game. In Steam, right-click Alice → **Properties → Controller → Disable Steam Input** for this game. Close DSX and DS4Windows.
2. Connect your DualSense. Download **AlicePad.exe** above and double-click it.
3. AlicePad looks in your Steam libraries, installs its adapter once and starts Alice through Steam. Leave the console open while playing. Next time just run **AlicePad.exe**.

**Click the touchpad** to cycle R2 between Pepper Grinder pulses, the Teapot resistance point and free triggers. The first two profiles also add light L2 resistance. The click only changes the feel. Select the corresponding weapon in the game separately. Effects follow your inputs. AlicePad cannot read the equipped weapon or detect hits.

## Help and removal

- Can't find Alice? In Steam use **Manage → Browse local files**. Put AlicePad.exe in `Binaries\Win32` beside `AliceMadnessReturns.exe` and run it there. The folder must be writable and support hard links (e.g. NTFS).
- **File conflict** means another `xinput1_3.dll` is present. AlicePad leaves it intact. Check which mod owns it before changing anything. Never copy the adapter into Windows or another game.
- Optional MadnessPatch users can set `UseSDLControllerInput=0`, `InvertShoulderTriggers=0` and `TouchpadEnabled=0` to avoid conflicts. For PlayStation icons use `UsePS3ControllerIcons=2`. AlicePad does not include that patch.
- Stop with **Ctrl+C**. For a trigger test or reset, open Terminal in the download folder and run `.\AlicePad.exe --menu`. The read-only `--verify` option checks the installed adapter.
- To uninstall, close both apps, remove **only the verified AlicePad** `Binaries\Win32\xinput1_3.dll` and AlicePad.exe, then restore your previous Steam Input setting.

Unofficial, unsigned Windows utility. Targeted at the 32-bit Steam game, build 7889667. Tested with a standard DualSense over Bluetooth. USB hardware and other editions are unverified. No game files are distributed.

## Build from source

For developers only. Use Windows, PowerShell 7.2+, Rust 1.85.1 with the **i686-pc-windows-gnu** host and the 32-bit MinGW GNU assembler on PATH (as.exe and i686-w64-mingw32-as.exe). The Rust distribution must include its self-contained MinGW tools.

~~~powershell
rustup toolchain install 1.85.1-i686-pc-windows-gnu --profile minimal
./build.ps1 -Compiler (rustup which --toolchain 1.85.1-i686-pc-windows-gnu rustc)
~~~

Close Alice and AlicePad first. The script builds the adapter, tests the XInput interface and controller logic, then embeds the adapter in `dist/AlicePad.exe`.
