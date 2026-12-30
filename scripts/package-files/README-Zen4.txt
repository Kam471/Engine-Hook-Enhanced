Engine Hook Enhanced: EngineHook 3.2 for Windows 11 and NVIDIA RTX cards
========================================================================
Unofficial fork, a test version. Not made or supported by the EngineHook team.
This package is complete, but holds no game files and no files of NVIDIA.

You need
- your own copy of the game: the folder with game_scarlett_master.exe in it
- Windows 11 64-bit, an NVIDIA RTX card, Resizable BAR on, a recent driver
- this processor: AMD Zen 4 or newer. On an older one it closes without a message
- 32 GB of RAM and about 190 GB free for the converted game data, best on an SSD

Start
1. Unpack the WHOLE folder and keep all files together. Not into the game's folder.
   If you only take the exe you get the error "gdeflate-unavailable".
2. For DLSS, frame generation and Ray Reconstruction: double-click GET-FILES.cmd.
   It downloads NVIDIA's files from NVIDIA's own GitHub page and checks them.
3. Double-click enginehook.exe, choose the folder of your game and press Play.
4. The first start converts the game data and prepares the shaders. That takes long.

Update: close the game, copy your saves, unpack over the old folder, keep "data".

In the game: F10 opens the settings, F9 the frame counter, F4 the Kerosene menu.
Upscaler, Ray Reconstruction and Finer hair are on the page Display.

The mods folder comes ready to use: ViceHook, Kerosene, and plugins for the two
add-on packs listed in mods\durables.txt (Ultimate Edition Upgrade and Vintage
Vice City Pack) and for GTA+ and account rewards. Start with enginehook.exe
--no-mods, or set ENGINEHOOK_VICEHOOK=0, to leave the folder out. .asi files go
in mods\, scripts in mods\scripts\. The mods are third-party programs: licences
and credits are in mods\licenses\.

Logs are in data\logs. They can hold your Windows name and folder names: look
before you post them.

Licence: GPL-3.0-or-later. Credits: NOTICE. Libraries: the folder licenses.
Source: https://github.com/codyrainy1/Engine-Hook-Enhanced
