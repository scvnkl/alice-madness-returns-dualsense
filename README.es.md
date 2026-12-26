# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Descargar para Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Juega a la **versión de Steam** con un DualSense por Bluetooth o USB. AlicePad lee el mando directamente y usa un adaptador XInput para los botones, las palancas y la vibración. Solo necesitas un archivo y ningún controlador de mando virtual.

## Primeros pasos

1. Cierra el juego, DSX y DS4Windows. En Steam, haz clic derecho en Alice → **Propiedades → Mando → Desactivar Steam Input** solo para este juego.
2. Conecta el DualSense, descarga **AlicePad.exe** y haz doble clic en el archivo.
3. AlicePad busca el juego en tus bibliotecas de Steam, instala el adaptador una sola vez e inicia Alice desde Steam. Deja la consola abierta mientras juegas. La próxima vez, basta con abrir **AlicePad.exe**.

**Pulsa el panel táctil** para alternar entre las pulsaciones del molinillo de pimienta, el punto de resistencia de la tetera y los gatillos libres. Los dos primeros perfiles también añaden una ligera resistencia a L2. Elige el arma por separado en el juego. Los efectos responden a tus pulsaciones. AlicePad desconoce el arma equipada y los impactos.

## Ayuda y desinstalación

- **¿No encuentra el juego?** En Steam, selecciona **Administrar → Ver archivos locales**. Coloca AlicePad.exe en `Binaries\Win32` junto a `AliceMadnessReturns.exe` y ejecútalo desde allí. La carpeta debe permitir la escritura y admitir enlaces físicos, por ejemplo, en NTFS.
- **Conflicto de archivos.** AlicePad conserva cualquier otro `xinput1_3.dll`. Averigua a qué mod pertenece antes de cambiarlo. Nunca copies el adaptador en Windows ni en otro juego.
- Si ya usas MadnessPatch, puedes evitar conflictos con `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0`. Para los iconos de PlayStation, usa `UsePS3ControllerIcons=2`. El parche se distribuye por separado.
- Sal con **Ctrl+C**. Para probar o restablecer los gatillos, abre la terminal en la carpeta de descarga y ejecuta `.\AlicePad.exe --menu`. Comprueba el adaptador sin modificarlo con `.\AlicePad.exe --verify`.
- Para desinstalar, cierra ambos programas. Elimina AlicePad.exe y `Binaries\Win32\xinput1_3.dll` **solo si has verificado que la DLL pertenece a AlicePad**. Restaura la configuración anterior de Steam Input.

Utilidad no oficial para Windows, sin firma digital. Diseñada para la versión de Steam de 32 bits, compilación 7889667. Probada con un DualSense estándar por Bluetooth. No se han probado la conexión USB ni otras ediciones. No incluye archivos del juego.

[Compilar desde el código fuente (en inglés)](README.md#build-from-source)
