# Engine Hook Enhanced 3.3

**This is a test version.** It moves the whole fork onto the newest original EngineHook (3.4.0) and keeps our own features. Players have started it by now, but what is new in the newest zips has only passed automatic tests. If 3.2 runs well for you, copy your saves before you try this one.

**Zips replaced on 31 December, evening. Take the new one if you use DLSS, HDR, a PlayStation controller or a PS5 Pro preset, miss 4K, or your game did not start.**
- **Fixed: the game stopped at its start** with `fsr4-patch-failed` (0xC0000409) on some PCs. It depended on where Windows put the game in memory, so with an older zip it can take several restarts of the PC until it works.
- **Fixed: "Smoother LOD changes" stopped the game at its start** with `title-fixes-site-bytes` (0xC0000409), on every PC. It and the fix "Trees at every distance" changed the same place in the game. With an older zip, leave the setting off.
- **Fixed: the RenoDX rows in HDR.** They put a second tone mapping over a picture the game had already finished: dark parts went black and bright parts lost half their light. Now nothing changes until you move a row.
- **HDR looks washed out?** The game is now told a real black, and your screen is told how bright the picture gets. If it still looks flat: F10 > HDR > **Tone mapper** to RenoDX, then raise **Black depth (flare)**. Not confirmed by a player yet, so please write what you see and add your log.
- **Fixed: ray traced sun and lamp shadows went back to the preset's** at the next start when you set them to High over Low with the PS5 Pro preset. Your choice now stays.
- **Fixed: DualSense and DualShock 4 did nothing in the game** although the PlayStation buttons showed. It happened when Windows had another controller too, also a virtual one that a program left behind. If yours stays dead at first, press a few of its buttons: after three presses that no other controller follows, it is taken. Not confirmed by a player yet. With an older zip: launcher > Controls > **PlayStation controllers** > Always.
- **DLSS preset "Auto" is lighter below 100 %:** Auto now picks the preset NVIDIA recommends for each quality: K from 57 % render scale up, M at 50 %, L below. Before, it took the heavier M everywhere under 100 %. It should cost less, most of all on RTX 20 and 30; how much was not measured. If you like M better, choose it under **DLSS preset**.
- **New: Telemetry log**, Full, Basic or Off, in the launcher under Game. The log stays on your PC, nothing is sent. Basic leaves out the speed and memory figures, Off keeps warnings and errors alone. Set it to Full before you report a problem.
- **3840 x 2160 is in the list on every monitor.** Before, only when the main monitor was 4K. On a smaller monitor it is sharper and slower.
- **New: Third person field of view**, 90 to 120 degrees, on foot and in vehicles: F10 > Game, or the launcher.
- **Gone: the PS5 Pro (Feroz) preset.** Who had it starts with Xbox Series X; what you changed by hand stays.
- The first start asks how to keep the game's files (since the afternoon's zips).

> **Warning: only the Xbox Series X graphics preset was tested.** Every other preset and graphics setting can break the picture, cost many frames or crash the game. The launcher says so before it starts the game, and has a button that puts only those settings back. Change one thing at a time.

Something wrong? Please write it under [Issues](https://github.com/codyrainy1/Engine-Hook-Enhanced/issues/new/choose) with your newest file from `data\logs`. Look into it first: it can hold your Windows name.

## Which zip do I need?

You need **one** zip. It goes by your **processor (CPU)**, not by your graphics card.

| Your processor | Download |
|---|---|
| **Any Intel** Core from 2013 (4th generation) or newer | `Engine-Hook-Enhanced-AVX2.zip` |
| **AMD Ryzen 1000, 2000, 3000, 4000** | `Engine-Hook-Enhanced-AVX2.zip` |
| **AMD Ryzen 5000** desktop, for example 5600X, 5800X3D, 5950X | `Engine-Hook-Enhanced-Zen3.zip` |
| **AMD Ryzen 6000** laptop | `Engine-Hook-Enhanced-Zen3.zip` |
| **AMD Ryzen 7000** desktop, for example 7600X, 7800X3D, 7950X | `Engine-Hook-Enhanced-Zen4.zip` |
| **AMD Ryzen 8000**, and **Ryzen 200** laptop | `Engine-Hook-Enhanced-Zen4.zip` |
| **ROG Ally, Legion Go** and others with **Ryzen Z1 or Z1 Extreme** | `Engine-Hook-Enhanced-Zen4.zip` |
| **AMD Ryzen 9000** desktop, for example 9600X, 9800X3D, 9950X3D | `Engine-Hook-Enhanced-Zen5.zip` |
| **AMD Ryzen AI 300, AI 400, AI Max** laptop | `Engine-Hook-Enhanced-Zen5.zip` |
| **Not sure, or not in this list** | `Engine-Hook-Enhanced-AVX2.zip` |

- **AVX2 works on every processor in this table.** The others are the same program, made for newer AMD processors. We have not measured how much faster they are.
- **It closes at once without a message?** The zip is for a newer processor than yours. Take AVX2.
- **Laptops with Ryzen 5000 or 7000:** the number can hide an older processor. If Zen 3 or Zen 4 closes at once, take AVX2.
- **Where do I see my processor?** Press Ctrl+Shift+Esc > **Performance** > **CPU**. The name is at the top right.

You also need Windows 11 64-bit, an NVIDIA RTX card with a recent driver, 32 GB of memory and your own copy of the game.

## New install

1. Download your zip and unpack the **whole** folder, not into the game's folder.
2. Open `enginehook.exe`, choose the folder with `game_scarlett_master.exe` in it and follow the steps. It asks how to keep the game's files: **Full copy** (190 GB, recommended) or **Save space** (8 GB). Press **Go to Settings** if you want to set everything up first.
3. For DLSS, Ray Reconstruction and frame generation, choose them in the launcher. It gets the files from the makers' own GitHub pages and checks them.

The first start prepares the shaders. That takes a while and happens once.

## Update from 3.2

**Read this first: 3.3 gives the folders inside `data` new names. After its first start, 3.2 and older versions no longer start on that `data` folder.**

**To keep 3.2 as well (recommended):**

1. Unpack 3.3 into a **new folder on the same drive** as the old one.
2. Make a text file named `start-from.txt` beside the new `enginehook.exe`. Write the path of your old folder in it, for example `D:\Games\Engine-Hook-Enhanced-AVX2`.
3. Close the old version, then start the new one. It copies your settings, keys and saves, and uses the converted game files without taking up the 190 GB again. The old folder is not changed. You choose the folder of your game once more, and the launcher gets NVIDIA's files again.

From then on the two versions have separate saves.

**To replace 3.2:** close the game, copy `data\saves` somewhere safe, unpack over the old folder and **keep `data`**.

The converted game files stay. On NVIDIA cards the shaders of the last 3.2 build should stay too, so the first start only has a shorter preparation. Coming from an older build, it takes longer.

## What changed since the last 3.2 build

### From the original EngineHook 3.4.0

**Crashes and freezes repaired**
- Possible crashes when a script moves you somewhere else, when objects are placed, and after a change in the settings menu
- A possible freeze with more than 256 doors and windows near you, and one when a body falls in the middle of an animation

**Things that ran wrong at high frame rates**
- Ropes, waves in shallow water, raindrops on cars and people, and the game's countdowns now run at the right speed at any frame rate
- Phone photos no longer keep a white veil from the flash

**Picture**
- With trees at High or Ultra there is no empty ring any more between full trees and far ones
- Two lamps no longer draw their shadows into the same map
- Objects at the edge of the screen no longer go missing for a frame
- With ray tracing, the shadow on something that just appeared is smooth at once

Each of these has its own switch under **Fixes**.

**Launcher and settings**
- New page **Achievements**, and a **Mods** page with a switch for each mod
- **Low video memory** for cards with 8 GB and less, on by itself at a first start on such a card
- **Grass distance** and **Ground and surroundings**, for slower PCs
- F10 says for each graphics row what it costs, and marks what was never tested
- EngineHook's own keys can be changed or taken away under **Keys**
- The first start shows what holds it up, and how much of the processor it may use
- The settings files explain every line, and one wrong line no longer spoils the others

### New in this fork

**Game files**
- **You choose how the game's files are kept** (the DirectStorage cache). The first start asks, and you can change it later under Launcher > Settings > Preparation > **Game files**. Switching deletes nothing.
  - *Full copy, 190 GB (recommended):* least work for the processor in the game, but a lot of space and a long first start.
  - *Save space, 8 or 32 GB:* little space and a shorter first start, but more work for the processor, and textures can get sharp later when you drive fast.

**Launcher**
- Gets the files for DLSS, frame generation and FSR itself when you choose them
- **Custom resolution:** type a size of your own

**Picture**
- **Calmer tree shadows with DLSS** (F10 > Graphics > **Steady sun shadows**, on)
- **Fewer cars appearing on top of others:** the smoother change between near and far objects is now **off**, because players saw cars pop in with it. Switch: **Smoother LOD changes**. Not confirmed by a player yet.
- F9 shows real frames and displayed frames apart when frame generation is on

**Controls**
- **Button pictures follow what you use:** keys, Xbox or PlayStation, by what you pressed last. Or choose one kind in the launcher.
- The PlayStation pictures are drawn anew
- **F6** opens the Kerosene menu. Recording frame times moved to **F5**.

**Memory and crashes**
- More room in lists that could fill up and stop the game
- Cards with 8 GB and less: textures come down to what fits when the card is full, instead of slowing everything down
- A damaged VISE file no longer opens a Windows error box; the log says it

**Also different**
- One program for every graphics card. It accepts AMD cards too, but **we have not tested this fork on AMD**.
- F9 and the log show **Enhanced 3.3**

### Still here from 3.2

DLSS and DLAA, frame generation (NVIDIA, SM86, XeMFG), Ray Reconstruction, Max Ray Tracing (Beer RR), DLSS 5 sliders, Reflex, HDR with the RenoDX controls, console profiles, finer hair, sharper HUD, DualSense haptics and adaptive triggers, the R2 speed limiter, rumble strength, ultrawide, VISE, and the mods folder with ViceHook and Kerosene.

## Known problems

- Little played yet: anything can be worse than in 3.2
- On some Xbox pads a motor keeps running. Set F10 > Game > **Controller rumble** to Off and please send the log.
- Ray Reconstruction and Max Ray Tracing cost many frames, most of all on RTX 20 and 30
- Path tracing is not included
- A grainy picture after a long session was reported in 3.2. Film grain is off by default, but the cause is not confirmed.

Six of the automatic tests fail on the build PC every time, and one more now and then. Four need files that are not there and one trips over a long folder name. The other two make a small test program crash and wait 2 or 3 seconds for it to end; Windows seems to take longer than that on this PC.

## Check your download (SHA-256)

| Zip | SHA-256 |
|---|---|
| `Engine-Hook-Enhanced-AVX2.zip` | `911db8df2401ffbbd459694534b4dfac131fab5aca13f483d9cf636e7a250ade` |
| `Engine-Hook-Enhanced-Zen3.zip` | `3c263b1b7bc5b54a45e892014ab34704c91bb49d260d43a22490c1102da014ab` |
| `Engine-Hook-Enhanced-Zen4.zip` | `a2934d24221773913ef666958029648ceecda25b57dabee3ea3f871a965a10bc` |
| `Engine-Hook-Enhanced-Zen5.zip` | `ec09de2df37d15aae84282c4875194c14d59008fb0c1f281ff112c680ddbc71f` |

NVIDIA's files and game files are not included. The mods folder holds programs of other people; `--no-mods` starts without them.

**Thanks** to the EngineHook team, to Volteone and everyone behind EngineHook Revamped, Darner, nevardasilva (EngineHook-RR), Tequila, larp, ittrrr, Kam471, and all who send logs. Full credits: NOTICE. Licence: GPL-3.0-or-later. The source of this version is in this repository.
