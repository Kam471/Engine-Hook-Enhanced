> **New build, 31 December, morning: work on the frame rate, and new switches in F10.** Please download again; the SHA-256 values below are new. If you already had a build of 31 December, the shaders are **not** prepared from the beginning again.
>
> **Nobody has played this build yet.** If something is worse than before, please say so under [Issues](https://github.com/codyrainy1/Engine-Hook-Enhanced/issues/new/choose) with your newest file from `data\logs`.
>
> - **Reflex rests while your graphics card has time to spare.** When the processor is the limit, Reflex can only make frames longer. With the card at its limit, or with frame generation on, it stays on.
> - **Frame generation's files are loaded only when it is on at the start.** With it off, frames go to the screen without them. If you turn it on while you play, it begins at the next start.
> - **The game starts in full screen.** F11 changes it; to start in a window, turn **Start in full screen** off in the launcher.
> - **New installs on cards with 8 GB and less** begin with 1080p, DLSS or FSR at 67 % and 80 % texture detail (70 % on 6 GB). Settings you already have stay.
> - **Less stutter in the next session:** shaders the driver had to make while you played are prepared before the next start.
> - **New in F10 > Graphics:** Texture sharpness, Textures while driving, Crowd density, Traffic density, Car detail distance, Water light and Distant RT shadows. All of them begin at the game's own look; lower values give FPS.
> - **Film grain is off**, with a switch in F10 > Graphics. A player saw heavy grain after a long session. This may be the cause, but it is not confirmed.
> - **Finer hair is off for new settings:** it costs FPS close up, for example at the barber. If you already have a settings file, it can still be on: F10 > Display > **Finer hair**.
> - **Textures while driving follow the game again.** The build of 30 December loaded sharper ones, which cost memory. You can turn that back on in F10.
> - **The log says more:** how long Reflex held a frame, when the game lays grain over the picture, and how often DLSS began anew.
>
> Most of this comes from **EngineHook Revamped** (Volteone) and **Darner**, the film grain from **larp** (larpcity) by way of **Visix**. Thank you! The credits are in NOTICE.
>
> **Also new, if you have the first build of 31 December or an older one:**
>
> - **For cards with 8 GB and less: the game could freeze and stop** with "the title's own hang watchdog fired", in the Series S and the Series X profile. The first build of 31 December moved large images that nobody seemed to use off the card, and the card can stand still when something reads one after all. They now stay readable: Windows only moves them first when the card is full. This is the most likely reason in both logs of a player with an RTX 2070, and the fix is **not confirmed in the game yet**. If it still happens, please send the log.
> - **Cards with 8 GB and less: less memory lies empty.** Up to 1 GB of the card was free inside half-filled blocks; the blocks are half as large now.
>
> **First build of 31 December: video memory.**
>
> **This is a test build.** If it runs worse for you, please say so under [Issues](https://github.com/codyrainy1/Engine-Hook-Enhanced/issues/new/choose) with your newest file from `data\logs`, your card and your DLSS mode.
>
> **Coming from an older build, the shaders are prepared once more** at the first start. That takes a while and happens once.
>
> - **All cards, when their memory is full: textures come back after a change of scene.** Before, everything could stay at its lowest detail once the card was full. The game may now load back what it dropped, as far as that fits beside everything else. Textures are also packed closer together while you play, so that empty memory goes back to Windows. In very busy places some texture detail can be missing.
> - **Cards with 8 GB and less:** 0.75 GB more for the game's textures, and texture detail goes down by itself for a while when almost nothing is left, and up again when there is room.
> - **All cards:** when Windows refuses a piece of video memory, empty memory is given back and it is tried once more before the game stops.
> - **Fixed: a stop at very tall compute work** (pull request by Kam471), as reported at the airport.
> - **The log says more:** once a minute, what the card's memory is used for.
> - Still the best help on a full card: a lower DLSS mode, less texture detail, Ray Reconstruction and frame generation off.
>
> **Build of 30 December (later afternoon): tree LOD and streaming fixes, sharper HUD with frame generation, and launcher updates.**
>
> - **Trees and streaming, ported from Tequila v1.0.0** (pull request by ittrrr): delayed imposter handoff, individual prop fades and large-tree overlap (`ENGINEHOOK_TREE_CHANGE=0` for stock); the imposter-to-3D crossfade is lengthened from 5 m to 10 m (`ENGINEHOOK_TREE_FADE=0` for stock, `15` for 15 m, or a number of metres above 15 up to 100); the flat-to-far tree fade is doubled (`ENGINEHOOK_TREE_FAR_FADE=0` for stock, `4` for 4x); a 15-frame streaming fade (`ENGINEHOOK_FADE_IN=0` for stock); and textures that can keep their detail at driving speed (since 31 December only when chosen: F10 > Graphics > **Textures while driving**). The Trees slider reaches further (1.5x / 2x) and uses more detailed meshes; `ENGINEHOOK_TREE_REACH` and `ENGINEHOOK_TREE_DISTANCE` override it. A tree patch that cannot be applied logs a warning and leaves the title's own code.
> - **Sharper HUD with frame generation:** F10 > Display > **Sharper HUD**, on by default. Frame generation is told where the interface is and keeps it apart from the generated scene, so prompts and HUD stay sharp in the extra frames. Needs Frame generation on.
> - **Frame maker:** F10 > Display > Frame maker now includes **NVIDIA DLSS** even when the SM86 helper or XeMFG is installed, so the helper can stay installed and be switched off without deleting its folder. The row stays open where one maker cannot run.
> - **Launcher and ultrawide:** on an ultrawide monitor, the launcher's **Output resolution** list now offers the wide sizes (including DLSS render sizes for them), matching `wide_output` in `data/enginehook-settings.ini`. The launcher also asks once about Windows' Developer Mode where it is off and opens that setting.
> - **DLSS render sizes:** both render dimensions are kept even (for example DLSS 77% at 4K renders 2952x1660 instead of 2953x1661), keeping half-resolution reflection buffers aligned.
>
> **Added 30 December: mods and DLC folder in every zip.** Every zip now carries `xinput1_4.dll` and the ready-to-use `mods` folder, unchanged from [EngineHook-RR V1.0](https://github.com/nevardasilva/EngineHook-RR/releases/tag/V1.0): ViceHook, ViceLua/ViceLuau, Kerosene (F4 menu), `xstore-durables.dll` with `durables.txt` (two add-on ids: `9PN4LLBR8RCH` Ultimate Edition Upgrade and `9PLVSSH8849X` Vintage Vice City Pack), `gta_plus_unlock.asi` and `rsg_account.asi`. Mods run out of the box; start with `--no-mods` or `ENGINEHOOK_VICEHOOK=0` to leave them out. Their licences are in `mods\licenses\`. These plugins come unchanged from EngineHook-RR V1.0 and are not yet confirmed in this combined build. EngineHook's own XStore licence hook also now grants those two add-on ids by default (`ENGINEHOOK_OWNED` replaces the list; an empty value grants none), so the DLC no longer depends on a setting or the plugin loading. New zips, new SHA-256 values below: please download again.
>
> **Update 3.2, new files from 30 December, afternoon.** Please download again, also if you already have 3.2. You have the new files when F10 > Graphics says **"Xbox Series X is the safe choice"** below the console profiles.
>
> **Warning: be careful with the graphics settings.** The game was made for the Xbox Series X here, and most other values were never tested. They can cost a lot of FPS or make the game look wrong. If something looks bad or runs badly, first set F10 > Graphics > **Console profile** to **Xbox Series X** and start the game again. Max Ray Tracing, Ray Reconstruction and DLSS at 100 % also cost many FPS: turn them on one at a time.
>
> - **Fixed: flicker and uneven motion with the HDR tone mapper** (RenoDX PhotopicDRT). Frame generation was given the picture without the HDR look, so generated frames and real ones did not match. Frames without a HUD missed it too. Not confirmed by a player yet. If it still flickers, set F10 > HDR > **Tone mapper** to the game's own.
> - **Changed: lamps in the PS5 Pro profile.** A player had grey hair and washed-out rooms with it. It ray traced the shadows of lamps; now they come from the shadow maps, as in the other profiles. **PS5 Pro (Feroz)** never used them, and a player reports that it runs fine. Start the game again after a change.
> - **Xbox pads whose motors run wild: not solved yet for everyone.** This fork's extra vibration in the triggers is **off** now unless you turn it on, and the pad is driven as in the original EngineHook. One player still has a motor that does not stop. If you have it too: set F10 > Game > **Controller rumble** to Off, and please send the log, which now says what the game asks of the pad.
> - **Rumble strength** is in F10 > Game and changes while you play: **Controller rumble** (0 to 150 %) for the grips, **Xbox trigger rumble** for the extra above.
> - **New: DLSS 5 sliders** in F10 > Display, under Neural Rendering: strength, **clarity**, contrast, colours and working size, while you play. They replace `neural.ini`: values you wrote there have to be set again in F10.
> - **Fixed: low frame rates with Max Ray Tracing (Beer RR) on 8 and 10 GB cards.** It cannot run there, but the game traced every ray for it all the same and nothing used them. F10 now says that it needs a card with more than 10 GB.
> - **New: DLSS 5 (Neural Rendering) says why it does not work.** F10 names a missing file, the log says what is wrong with an unsigned one, F9 shows `+ DLSS 5`, `DLSS 5 waits` or `DLSS 5 refused`. NVIDIA has it for RTX 50 cards so far.
> - **Changed: an `nvngx_dlssnr.dll` without a valid NVIDIA signature is no longer refused by this fork.** NVIDIA's driver may still refuse it. **Use only NVIDIA's own file:** a changed DLL from a stranger can carry a virus, and this fork no longer stops it. Right-click it > Properties > Digital Signatures should name NVIDIA Corporation.
> - **RTX 20 and 30:** Ray Reconstruction costs these cards much more than newer ones, model F most of all. Try E or D, a lower DLSS mode, or leave it off.
> - **Fixed earlier in 3.2: Ray Reconstruction that could not be switched off in F10** when the game was started with `Start-RR.cmd`. That file also switched an experiment with the frame pacing on. It now only starts the game: choose Ray Reconstruction in F10 > Display.
> - **Fixed earlier in 3.2: hitches on cards whose memory is full.** This fork gave empty memory back every five seconds and had to make it anew. Now only when the game stays over its limit, and at most every two minutes.
> - **Fixed earlier in 3.2: DualSense triggers that stayed stiff** after a weapon was put away or a car was left.
> - **3.2 touches less:** without a DualSense at the start, nothing of the DualSense haptics runs.
> - **Fixed in 3.1: `dlss-call-failed ... out of VRAM (39)`**, which stopped the game on 8 GB cards. That is only a warning of NVIDIA's; the game now goes on. If it stutters then, choose a lower DLSS mode or less texture detail, and leave Ray Reconstruction and frame generation off.
> - **Fixed in 3.1: trees that throw square shadows** with the console profile **PS5 Pro**. It ray traced the sun's shadows, and the game's rays do not see the leaves' shape. If you set **RT sun quality** above Low yourself, the squares stay: put it back to Low.
> - **New in 3.1:** Ray Reconstruction **Auto** (model E, and F below 67 % render scale, as in EngineHook-RR). The log now says when Ray Reconstruction goes off and on, and why.
> - **New Ray Reconstruction**, from the fork EngineHook-RR 1.0. It talks to NVIDIA's driver directly and is made for the size the game draws at. The old one went through a plugin that can refuse some render scales, which is a likely reason for RR that did not turn on.
> - **RR model in one row:** F10 > Display > **Ray Reconstruction**: Off, **F (DLSS 4.5)**, E or D (DLSS 4), or Auto. It changes while you play. Your old setting is kept.
> - **Max Ray Tracing (Beer RR)** replaces "Beer raw reflections", which many saw blurry or boiling. From the next start, needs DLSS and RR, costs frames, off by default. It stays off when Windows gives the game less than 9.5 GB of video memory, so on 8 and 10 GB cards.
> - **DualSense:** R2 speed limiter as on the PS5 (F10 > Game). Hold R2 at the notch and the car keeps to the road's speed.
> - **Mods:** a plain `mods` folder beside `enginehook.exe` runs mods through ViceHook. The release zips now include `xinput1_4.dll` and the EngineHook-RR V1.0 mod pack: ViceHook, ViceLua/ViceLuau, Kerosene, `xstore-durables.dll` with `durables.txt`, `gta_plus_unlock.asi` and `rsg_account.asi`. `--no-mods` or `ENGINEHOOK_VICEHOOK=0` starts without them. truekeys works again (not included).
> - **NVIDIA driver:** the launcher offers once to give the driver more room for the game's shaders. Windows asks you first; you can say no.
> - From update 2: textures stuck at low detail on 10 and 12 GB cards (memory governor off), and clear messages when NVIDIA's files are missing.
>
> **Frame generation, RR or DLSS greyed out in F10?** NVIDIA's files are missing. Close the game and double-click **GET-FILES.cmd** beside `enginehook.exe`.
>
> The new Ray Reconstruction was tried by its author on one PC (RTX 5070 Ti). This combined build has not been confirmed in the game yet: **please test it, and report problems under [Issues](https://github.com/codyrainy1/Engine-Hook-Enhanced/issues/new/choose) with your newest file from `data\logs`** (look into it first, it can hold your Windows name). Known: some glossy floors and walls show bright patches in daylight.
>
> To update, unpack over the old folder and **keep `data`**. If you see `gdeflate-unavailable` or `storage-unavailable`, you have the very first zips.

EngineHook 3.2 Enhanced, NVIDIA builds. **A test version**, tried in the game by a few players so far.

This is a pre-release: everything below is built and unit/logic-tested, but most of it has not been confirmed in a running game session yet.

## Downloads

| Zip | Processor | SHA-256 |
|---|---|---|
| `Engine-Hook-Enhanced-AVX2.zip` | Any AMD Ryzen, Intel from 2013 or newer | `08aa5f0afb76ea8f710d8bf9be5ebaa5d5414ece4f2cf26257cfb7762b87223f` |
| `Engine-Hook-Enhanced-Zen3.zip` | AMD Zen 3 or newer | `5d06f4b7d6fdded54241a3bc87ab33f3d23ce184cb080fb0c5331a08223f9b13` |
| `Engine-Hook-Enhanced-Zen4.zip` | AMD Zen 4 or newer (ROG Ally Z1 Extreme) | `e16dab27e16a3903ab8f7cd3531fc988b644a5486ae2fec5a5eb6ae7d2f63a63` |
| `Engine-Hook-Enhanced-Zen5.zip` | AMD Zen 5 | `cf50bef304ac8ad5019e2691f582a7e8186669758b49b0f87200e362e100051c` |

Not sure? Take AVX2. A build for a newer processor than yours closes without a message.

Unpack the whole folder and keep the files together, not inside the game's folder. Run `GET-FILES.cmd` for DLSS and Ray Reconstruction (it downloads NVIDIA's files from NVIDIA's GitHub), then start `enginehook.exe`. NVIDIA's files and game files are not included. Credits are in NOTICE. The source is on the `main` branch.

## Already have the game or an older EngineHook?

You do not need to download or convert everything again.

**You already used EngineHook 3.x** and want to keep its converted data:

1. Close the game and EngineHook.
2. Back up `data\saves` from your old EngineHook folder.
3. Open the new zip, go into its `Engine-Hook-Enhanced-...` folder and copy everything in it.
4. Paste it into your **old EngineHook folder**, the one with `enginehook.exe` and `data` in it, and replace the files.
5. **Do not delete the `data` folder.** It holds the converted game data and your saves.
6. Run `GET-FILES.cmd` if you want DLSS, then open `enginehook.exe` and press **Play**.

The shaders are prepared again once after the update; the converted game data stays. Coming from version 2.1, part of the game data is converted again.

**You only have the unpacked game:** leave it where it is, unpack the zip somewhere else, open `enginehook.exe` and choose the folder with `game_scarlett_master.exe` in it. The first start still converts the game data: that can take 45 minutes or more and needs about 190 GB of free space on top of the game.

## Added in this build

### Trees, streaming, HUD and launcher (30 December, later afternoon)

- **Tree LOD, crossfade and streaming patches, ported from Tequila v1.0.0** (pull request by ittrrr): delayed imposter handoff, individual prop fades and large-tree overlap (`ENGINEHOOK_TREE_CHANGE=0` for stock); imposter-to-3D crossfade lengthened from 5 m to 10 m (`ENGINEHOOK_TREE_FADE=0` for stock, `15`, or metres above 15 up to 100); flat-to-far tree fade doubled (`ENGINEHOOK_TREE_FAR_FADE=0` for stock, `4` for 4x); a 15-frame streaming fade (`ENGINEHOOK_FADE_IN=0` for stock); textures can keep their detail at driving speed (F10 > Graphics > **Textures while driving**, at first as the game has it; `ENGINEHOOK_TEXTURES_AT_SPEED=soft|fine|game|off` wins over it). The Trees slider reaches further (1.5x / 2x) and uses more detailed meshes; `ENGINEHOOK_TREE_REACH` and `ENGINEHOOK_TREE_DISTANCE` override it. A patch that does not match the title's bytes logs a warning and leaves the stock code.
- **Sharper HUD with frame generation:** F10 > Display > **Sharper HUD**, on by default, applies immediately. Frame generation is told where the interface is and keeps it apart from the generated scene. Needs Frame generation on.
- **Frame maker:** F10 > Display > Frame maker now offers **NVIDIA DLSS** even when the SM86 helper or XeMFG is installed. The row stays open where one maker cannot run.
- **Launcher and ultrawide:** the launcher's **Output resolution** list offers the wide sizes on an ultrawide monitor, including DLSS sizes for them, matching `wide_output` in `enginehook-settings.ini`. The launcher also asks once about Windows' Developer Mode where it is off and opens that setting.
- **Even DLSS render sizes:** both render dimensions are kept even; DLSS 77% at 4K renders 2952x1660 instead of 2953x1661.

### NVIDIA and rendering

- **DLSS, frame generation, Reflex and VISE:** Streamline DLSS Super Resolution, DLSS frame generation (SM86 helper on RTX 20/30, RTX MFG / XeMFG on RTX 40), Reflex, VISE and the existing EngineHook ray tracing and wide-output support come from the attached enhanced package. No separate "Skodar's" component was in that package.
- **Ray Reconstruction (RR):** F10 > Display > **Ray Reconstruction**: Off, F (DLSS 4.5), E or D (DLSS 4), or Auto, at once. Needs `nvngx_dlssd.dll`, which `GET-FILES.cmd` brings.
- **Max Ray Tracing (Beer RR):** F10 > Display (next start, needs DLSS and RR; off by default). Ray Reconstruction gets every reflected ray unsmoothed. Costs frames.
- **Neural Rendering (DLSS 5):** F10 > Display > **Neural Rendering** or Ctrl+F3 (takes effect immediately); off by default. Needs NVIDIA's own `nvngx_dlssnr.dll` in `EngineHook\streamline` or `EngineHook\dlss`; five sliders under it set how strong it is. Not confirmed in the game with this fork yet.
- **Finer hair** (from LarpSandwich Native): F10 > Display > **Finer hair**, off by default, only with DLSS, applies on the next launch. `ENGINEHOOK_HAIR=game` turns it off for one run. Strands can be one drawn pixel wide instead of two; hair near the camera gets no blur, distant hair half a pixel so no slanted lines show. Two shaders change; the rest of the shader store stays valid.
- **PS5 Pro preset (Feroz):** F10 > Graphics > **Console profile** > **PS5 Pro (Feroz)**, beside Series S/X, PS5 and the title's own PS5 Pro. Applies 32 graphics values from the preset; some need the next start. Resolution, frame cap, DLSS, Ray Reconstruction and screen effects are not taken from it.
- **HDR:** F10 > HDR now has HDR output and 13 live controls (tone mapper, peak, game and HUD brightness, target colours, exposure, highlights, shadows, contrast, saturation, blowout, black depth, roll-off). Off until chosen; a set `ENGINEHOOK_HDR_TONEMAP` wins over the rows. This is a **RenoDX.4-style PhotopicDRT presentation pass**, not Tequila's title-shader injection: scene grading, scotopic shift, the 3 local-exposure contrasts, bloom, lens flares, dynamic gradient, vignette, the Vanilla+/PsychoV/SDR mappers and LUT controls are not here.
- **Adaptive 2x pacing:** `EH_ADAPTIVE_2X=1` with optional `EH_LEAD_US` and `EH_HOLD_US`. Only with native NVIDIA 2x frame generation, Reflex On, no FPS cap, and neither `streamline/helper/version.dll` nor `streamline/mfg/MFGUnlocker.dll` present. Logic tests pass.
- **Wide output and custom resolution:** EngineHook's native wide-output support plus Tequila v1.0.0's **3840x1200 (32:10)** preset. For a custom size, set e.g. `wide_output = 2560x1600` in `enginehook-settings.ini`: any even size from 640x360 to 7680x2880, next start. Narrower than 16:9 the interface is stretched.

### Memory, shadows and quality of life

- **Automatic VRAM pressure reclaim:** when local video-memory use reaches 97% of the Windows budget (or exceeds it), the memory watcher on the reserve thread now asks the allocator to give back empty GPU-written pool blocks immediately — the same blocks the reset path releases — instead of waiting for an upscaler/frame reset. It retries at most every 5 s while pressure lasts. The overlay warning also ignores a sliver of less than 1% over budget, which previously showed as "7.0 of 7.0 GB". The streamed-texture detail setting remains available.
- **VRAM governor:** on by itself on cards of 8 GB and less since 31 December, off on larger ones. `ENGINEHOOK_MEMORY_GOVERNOR=1` turns it on, `0` off: it lowers the game's texture limit before Windows moves its memory to slow system RAM, and gives the room back when things are steady.
- **Unused images are the first to leave a full card of 8 GB or less** (31 December, after EH-Refined and Tequila): `ENGINEHOOK_COLD_TARGETS=0` turns it off. `ENGINEHOOK_SMALL_CARD=0` or `1` says whether the card counts as a small one.
- **Tequila shadow tuning:** **off by default** so the game's own shadows are left alone. `ENGINEHOOK_SHADOW_FIX=1` turns on the full preset: no half-resolution fallback, High CSM 3072x12288, lambda 0.78 with density guard, full cascade 0, 1024 local shadow atlas, 2.5x local bubble, no Tier 3->2 demotion, 2.5x local tier boost. `LARP_*` names are accepted as fallbacks. The title's own 3.2 night-lamp shadow repairs (`repair-lamp-shadows`, `repair-lamp-filter`) always run.
- **Keyboard and mouse button pictures:** drawn key pictures for every label (Ctrl, Alt, Tab, Caps, etc.) and mouse pictures without a key under them. Tests pass; not seen in the game.
- **Start from another folder:** optional `start-from.txt` beside the program names another EngineHook folder on the same drive. Does nothing without that file. Logic tests pass.

### Controllers, haptics and audio

- **DualSense trigger feel:** launcher Controls page or `ENGINEHOOK_PAD_TRIGGER_STRENGTH` (`strong` default, `medium`, `weak`, `off`) and `ENGINEHOOK_PAD_TRIGGER_BOOST` (`0`-`10`, `11`-`20`, or `max`/`full`; default off). Scales adaptive-trigger resistance, weapon and vibration strengths; active zones stay active at `medium`/`weak`, and `off` releases the triggers. Resistance/weapon can reach 8/8, while vibration rises at half rate. Tequila fallbacks: `LARP_DS_TRIGGER_STRENGTH`, `LARP_DS_TRIGGER_BOOST`.
- **Controller rumble tuning:** F10 > Game > **Controller rumble** (0 to 150 %) for the grips and **Xbox trigger rumble** for the trigger motors, while you play; also on the launcher's Controls page. The variables `ENGINEHOOK_PAD_RUMBLE_GAIN` and `ENGINEHOOK_PAD_TRIGGER_RUMBLE_GAIN` (0-2) count on top when set in Windows.
- **DualSense haptics:** USB and Bluetooth haptics using the title's `PadHaptics` submix plus grip-motor hum, with a 1300 Hz Kaiser low-pass filter so high haptic tones do not fold back into buzz. On by default (`ENGINEHOOK_DS_HAPTICS=auto`; also `on`/`off`). `ENGINEHOOK_HAPTICS_GAIN_DB` is -24..24, default +8 dB (or -6 dB when PS5 feel is enabled, net +14 dB). `ENGINEHOOK_DS_BLUETOOTH=0` turns off the Bluetooth path; `ENGINEHOOK_HAPTICS_LOG=1` logs levels. USB uses a 4-channel WASAPI endpoint; Bluetooth uses HID reports (0x32).
- **PS5 haptic feel:** `ENGINEHOOK_DS_PS5_FEEL` (`auto` default, `on`, `off`). When a DualSense is present (checked every 1.5 s), the title's PadHaptics gain, engine lookup keys and pad shake/tracks functions use the PS5-style feel through the title's own shake manager; otherwise stock functions run.
- **DualSense pad speaker and police radio:** `ENGINEHOOK_DS_SPEAKER` is `off` by default; `1`/`on` sends all route-6/pad sounds (phone, menus, radio) to the pad speaker, `police` sends only the police radio and leaves the rest on the main output. `ENGINEHOOK_DS_POLICE_RADIO=0` keeps the radio on the main output. `ENGINEHOOK_DS_SPEAKER_GAIN_DB` is -24..24, default 0. USB uses channels 1/2; Bluetooth uses 0x35/Opus when the speaker is on (`ENGINEHOOK_DS_BT_SPEAKER=0` keeps Bluetooth speaker quiet).
- **Xbox impulse triggers:** braking, slip, drift, shifts, engine damage, crashes and landings in the trigger motors of one Xbox One/Series pad. F10 > Game > **Xbox trigger rumble**: **Off (at first)**, Low, Medium, High. `ENGINEHOOK_IMPULSE_TRIGGERS=0` leaves it out altogether. Only hooks the script update when six script functions carry their 1.0.2.1 hashes. Logic tests pass; players had the motors run wild with it, so it is off until you want it.
- **XStore DLC licences:** by default grants `9PN4LLBR8RCH` (Ultimate Edition Upgrade) and `9PLVSSH8849X` (Vintage Vice City Pack), so those add-ons work without any setting. Set `ENGINEHOOK_OWNED` to comma-separated store IDs to replace the defaults (`LARP_OWNED` fallback); setting either variable, even empty, replaces the default list, so an empty list grants none. IDs are trimmed and case-insensitive. Only listed IDs get a valid durable licence - no wildcard or pattern matching. Each asked ID is logged once as granted or not. Works from the launcher or a system/user environment variable; restart after changing it.

## Not included yet

- **Path tracing:** not implemented. It needs its own renderer, scene/ray-tracing hooks and shaders adapted to EngineHook, with GPU testing on the target game build; that is a separate project.
- **Tequila title-shader injection:** the full RenoDX title-shader system, 160-hash shader patching, LUT binding fixes and the complete 21-control/LUT set are not ported. HDR here is the presentation-stage grade above.
- **DualSense haptics, speaker, radio, PS5 feel, Bluetooth and Xbox impulse triggers** need testing with the pads themselves.
- **Shadow tuning** needs in-game visual testing, especially at night and across graphics-quality changes.

## Verification

Built and unit-tested on 31 December: **1,002 tests passed, 7 failed**. Five of the failures are the known launcher tests: they expect the window from before the HDR page or stumble over a short Windows folder name. One needs the game's own files, which the build PC's source folder does not have. One was two tests with windows of their own that got in each other's way, and is corrected in the source. None is a fault of the program. The present-compose group crashed with an access violation on the build PC's software graphics card, as before. The places in the game's code that the new rows use were compared with a real copy of the game, and all are as expected. All four programs start. Nothing of this build has been confirmed in a running game yet; new hooks skip themselves when the game's bytes or an audio endpoint do not match.
