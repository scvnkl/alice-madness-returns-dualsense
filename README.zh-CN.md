# AlicePad · Alice: Madness Returns

[English](README.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · **简体中文**

**[下载 Windows 版 · AlicePad.exe](https://github.com/scvnkl/alice-madness-returns-dualsense/releases/latest/download/AlicePad.exe)**

通过蓝牙或 USB 连接 DualSense，即可游玩 **Steam 版**。AlicePad 直接读取手柄输入，通过 XInput 适配器传递按键、摇杆和振动信号。只需下载一个文件，无需安装虚拟手柄驱动。

## 首次启动

1. 关闭游戏、DSX 和 DS4Windows。在 Steam 库中右键点击 Alice，选择 **属性 → 控制器 → 禁用 Steam 输入**。仅对这款游戏更改此设置。
2. 连接 DualSense，下载 **AlicePad.exe**，然后双击运行。
3. AlicePad 会在各个 Steam 库中查找游戏，首次运行时安装适配器，然后通过 Steam 启动 Alice。游戏期间请保持控制台窗口打开。下次只需运行 **AlicePad.exe**。

**按下触摸板**即可循环切换 R2 的三种手感，依次为胡椒研磨器的脉冲、茶壶的阻力点和无阻力模式。前两种模式也会为 L2 增加轻微阻力。请在游戏中另行切换武器。效果取决于按键操作，AlicePad 无法识别当前武器或判断是否命中。

## 常见问题与卸载

- **找不到游戏？** 在 Steam 中选择 **管理 → 浏览本地文件**。将 AlicePad.exe 放入 `Binaries\Win32`，与 `AliceMadnessReturns.exe` 放在一起，然后在该目录中运行。该目录需要有写入权限，且文件系统需支持硬链接，例如 NTFS。
- **文件冲突。** AlicePad 会保留其他来源的 `xinput1_3.dll`。更改前请先确认它属于哪个模组。切勿将适配器复制到 Windows 目录或其他游戏目录。
- 如果已安装 MadnessPatch，可尝试设置 `UseSDLControllerInput=0`, `InvertShoulderTriggers=0`, `TouchpadEnabled=0` 来避免冲突。如需显示 PlayStation 图标，请设置 `UsePS3ControllerIcons=2`。AlicePad 不包含此补丁。
- 按 **Ctrl+C** 退出。如需测试或重置扳机，请在下载目录中打开终端，运行 `.\AlicePad.exe --menu`。运行 `.\AlicePad.exe --verify` 可检查已安装的适配器，不会修改文件。
- 卸载时先关闭游戏和 AlicePad。删除 AlicePad.exe，**确认 DLL 属于 AlicePad 后**再删除 `Binaries\Win32\xinput1_3.dll`。将 Steam 输入恢复为原来的设置。

本工具为非官方 Windows 程序，未经数字签名，适用于 Steam 32 位版本（构建号 7889667）。已使用标准版 DualSense 通过蓝牙测试。尚未实测 USB 连接及其他游戏版本。下载文件中不含游戏文件。

[从源码构建（英文）](README.md#build-from-source)
