# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Português (Brasil)** · [Polski](README.pl.md) · [Українська](README.uk.md) · [简体中文](README.zh-CN.md)

**[Baixar para Windows · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

Jogue a **versão da Steam** com um DualSense via Bluetooth ou USB. O AlicePad lê o controle diretamente e usa um adaptador XInput para os botões, analógicos e vibração. Basta um arquivo. Não é preciso instalar um driver de controle virtual.

## Primeira execução

1. Feche o jogo, o DSX e o DS4Windows. Na Steam, clique com o botão direito em Alice → **Propriedades → Controle → Desativar a Entrada Steam** apenas para este jogo.
2. Conecte o DualSense, baixe **AlicePad.exe** e dê dois cliques no arquivo.
3. O AlicePad procura o jogo nas bibliotecas da Steam, instala o adaptador uma única vez e inicia Alice pela Steam. Deixe o console aberto durante a partida. Da próxima vez, basta abrir **AlicePad.exe**.

**Pressione o touchpad** para alternar entre os pulsos do moedor de pimenta, o ponto de resistência do bule e os gatilhos livres. Os dois primeiros perfis também aplicam uma leve resistência ao L2. Escolha a arma separadamente no jogo. Os efeitos acompanham seus comandos. O AlicePad não detecta a arma equipada nem os acertos.

## Ajuda e desinstalação

- **O jogo não foi encontrado?** Na Steam, selecione **Gerenciar → Explorar arquivos locais**. Coloque AlicePad.exe em `Binaries\Win32`, ao lado de `AliceMadnessReturns.exe`, e execute o programa nessa pasta. Você precisa de permissão de gravação e de um sistema de arquivos com suporte a links físicos, como NTFS.
- **Conflito de arquivos.** O AlicePad preserva qualquer outro `xinput1_3.dll`. Confira a qual mod o arquivo pertence antes de alterá-lo. Nunca copie o adaptador para a pasta do Windows ou para outro jogo.
- Se você já usa o MadnessPatch, experimente `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0` para evitar conflitos. Para os ícones do PlayStation, use `UsePS3ControllerIcons=2`. O patch é distribuído separadamente.
- Para sair, pressione **Ctrl+C**. Para testar ou redefinir os gatilhos, abra o terminal na pasta de download e execute `.\AlicePad.exe --menu`. O comando `.\AlicePad.exe --verify` verifica o adaptador sem alterá-lo.
- Para desinstalar, feche o jogo e o AlicePad. Exclua AlicePad.exe e remova `Binaries\Win32\xinput1_3.dll` **somente após confirmar que a DLL pertence ao AlicePad**. Restaure a configuração anterior da Entrada Steam.

Utilitário não oficial para Windows, sem assinatura digital, destinado à versão de 32 bits da Steam, build 7889667. Testado com um DualSense padrão via Bluetooth. A conexão USB e as outras edições não foram testadas. Não inclui arquivos do jogo.

[Compilar o código-fonte (em inglês)](README.md#build-from-source)
