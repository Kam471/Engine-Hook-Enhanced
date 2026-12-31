# Engine Hook Enhanced 3.3

**This is a test version.** It moves the whole fork onto the newest original EngineHook (3.4.0) and keeps our own features. About 6,000 automatic tests pass, but when this was written nobody had played it yet. If 3.2 runs well for you, copy your saves before you try this one.

**Zips replaced on 31 December, afternoon:** the first start now asks how to keep the game's files, and **Go to Settings** lets you set everything up before anything is prepared. If your 3.3 already runs, you do not need the new zip.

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

DLSS and DLAA, frame generation (NVIDIA, SM86, XeMFG), Ray Reconstruction, Max Ray Tracing (Beer RR), DLSS 5 sliders, Reflex, HDR with the RenoDX controls, console profiles with PS5 Pro (Feroz), finer hair, sharper HUD, DualSense haptics and adaptive triggers, the R2 speed limiter, rumble strength, ultrawide, VISE, and the mods folder with ViceHook and Kerosene.

## Known problems

- Not played yet: anything can be worse than in 3.2
- On some Xbox pads a motor keeps running. Set F10 > Game > **Controller rumble** to Off and please send the log.
- Ray Reconstruction and Max Ray Tracing cost many frames, most of all on RTX 20 and 30
- Path tracing is not included
- A grainy picture after a long session was reported in 3.2. Film grain is off by default, but the cause is not confirmed.

Six of the automatic tests fail on the build PC every time, and one more now and then. Four need files that are not there and one trips over a long folder name. The other two make a small test program crash and wait 2 or 3 seconds for it to end; Windows seems to take longer than that on this PC.

## Check your download (SHA-256)

| Zip | SHA-256 |
|---|---|
| `Engine-Hook-Enhanced-AVX2.zip` | `423906d8ea47359b50bc51fd966d935de7026ddd6b2fad959ac4eae9a7373c1c` |
| `Engine-Hook-Enhanced-Zen3.zip` | `a63656c05135437815e65daca751b2482519ce86f7306094fe82dc8bd9f3405f` |
| `Engine-Hook-Enhanced-Zen4.zip` | `7487578db435a98b66a4de6563a0ef78221d00ca353dd477dd77fee62370fa95` |
| `Engine-Hook-Enhanced-Zen5.zip` | `5d3304172a97f69058f8cc999988dda46db5fdce40de46202f81fd01273cf01c` |

NVIDIA's files and game files are not included. The mods folder holds programs of other people; `--no-mods` starts without them.

**Thanks** to the EngineHook team, to Volteone and everyone behind EngineHook Revamped, Darner, nevardasilva (EngineHook-RR), Tequila, larp, ittrrr, Kam471, and all who send logs. Full credits: NOTICE. Licence: GPL-3.0-or-later. The source of this version is in this repository.
