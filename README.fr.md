# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Télécharger pour Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Jouez à la **version Steam** avec une DualSense en Bluetooth ou en USB. AlicePad lit directement la manette et utilise un adaptateur XInput pour les boutons, les sticks et les vibrations. Un seul fichier suffit, sans pilote de manette virtuelle.

## Premier lancement

1. Fermez le jeu, DSX et DS4Windows. Dans Steam, faites un clic droit sur Alice → **Propriétés → Manette → Désactiver Steam Input** pour ce jeu uniquement.
2. Connectez la DualSense, téléchargez **AlicePad.exe** et double-cliquez dessus.
3. AlicePad recherche le jeu dans vos bibliothèques Steam, installe son adaptateur une seule fois et lance Alice via Steam. Laissez la console ouverte pendant la partie. Les fois suivantes, ouvrez simplement **AlicePad.exe**.

**Appuyez sur le pavé tactile** pour passer des pulsations du moulin à poivre au point de résistance de la théière, puis aux gâchettes libres. Les deux premiers profils ajoutent aussi une légère résistance à L2. Changez d’arme séparément dans le jeu. Les effets suivent vos gestes. AlicePad ignore l’arme équipée et les impacts.

## Aide et désinstallation

- **Jeu introuvable ?** Dans Steam, choisissez **Gérer → Parcourir les fichiers locaux**. Placez AlicePad.exe dans `Binaries\Win32` à côté de `AliceMadnessReturns.exe` et lancez-le depuis ce dossier. Le dossier doit être accessible en écriture et prendre en charge les liens physiques, par exemple sur NTFS.
- **Conflit de fichiers.** AlicePad laisse intact tout autre fichier `xinput1_3.dll`. Vérifiez à quel mod il appartient avant toute modification. Ne copiez jamais l’adaptateur dans Windows ni dans un autre jeu.
- Si vous utilisez déjà MadnessPatch, essayez `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0` pour éviter les conflits. Pour les icônes PlayStation, utilisez `UsePS3ControllerIcons=2`. Le patch est fourni séparément.
- Quittez avec **Ctrl+C**. Pour tester ou réinitialiser les gâchettes, ouvrez le terminal dans le dossier de téléchargement et exécutez `.\AlicePad.exe --menu`. La commande `.\AlicePad.exe --verify` vérifie l’adaptateur sans le modifier.
- Pour désinstaller AlicePad, fermez les deux applications. Supprimez AlicePad.exe et `Binaries\Win32\xinput1_3.dll` **uniquement après avoir vérifié que la DLL appartient à AlicePad**. Rétablissez le réglage précédent de Steam Input.

Utilitaire Windows non officiel et non signé pour la version Steam 32 bits, build 7889667. Testé en Bluetooth avec une DualSense standard. La connexion USB et les autres éditions restent à tester. Aucun fichier du jeu n’est inclus.

[Compiler à partir des sources (en anglais)](README.md#build-from-source)
