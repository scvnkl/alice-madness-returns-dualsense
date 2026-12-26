# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Scarica per Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Gioca alla **versione Steam** con un DualSense tramite Bluetooth o USB. AlicePad legge direttamente il controller e usa un adattatore XInput per tasti, levette e vibrazione. Basta un file. Non serve un driver per controller virtuali.

## Primo avvio

1. Chiudi il gioco, DSX e DS4Windows. Su Steam, fai clic destro su Alice → **Proprietà → Controller → Disabilita Steam Input** solo per questo gioco.
2. Collega il DualSense, scarica **AlicePad.exe** e fai doppio clic sul file.
3. AlicePad cerca il gioco nelle librerie di Steam, installa l’adattatore una sola volta e avvia Alice tramite Steam. Lascia aperta la console durante la partita. Le volte successive basta aprire **AlicePad.exe**.

**Premi il touchpad** per passare dagli impulsi del macinapepe al punto di resistenza della teiera e infine ai grilletti liberi. I primi due profili aggiungono una leggera resistenza anche a L2. Seleziona l’arma separatamente nel gioco. Gli effetti seguono i tuoi comandi. AlicePad non rileva l’arma equipaggiata né i colpi a segno.

## Assistenza e disinstallazione

- **Gioco non trovato?** In Steam scegli **Gestisci → Sfoglia i file locali**. Sposta AlicePad.exe in `Binaries\Win32` accanto a `AliceMadnessReturns.exe` e avvialo da lì. La cartella deve consentire la scrittura e supportare i collegamenti fisici, ad esempio su NTFS.
- **Conflitto tra file.** AlicePad lascia intatto qualsiasi altro `xinput1_3.dll`. Prima di modificarlo, verifica a quale mod appartiene. Non copiare mai l’adattatore in Windows o in altri giochi.
- Se usi già MadnessPatch, prova le impostazioni `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0` per evitare conflitti. Per le icone PlayStation usa `UsePS3ControllerIcons=2`. La patch è distribuita separatamente.
- Esci con **Ctrl+C**. Per provare o ripristinare i grilletti, apri il terminale nella cartella di download ed esegui `.\AlicePad.exe --menu`. Il comando `.\AlicePad.exe --verify` verifica l’adattatore senza modificarlo.
- Per disinstallare, chiudi il gioco e AlicePad. Elimina AlicePad.exe e rimuovi `Binaries\Win32\xinput1_3.dll` **solo dopo aver verificato che la DLL appartenga ad AlicePad**. Ripristina l’impostazione precedente di Steam Input.

Utilità non ufficiale per Windows, priva di firma digitale, per la versione Steam a 32 bit, build 7889667. Testata via Bluetooth con un DualSense standard. Collegamento USB e altre edizioni non testati. Non include file del gioco.

[Compilazione dai sorgenti (in inglese)](README.md#build-from-source)
