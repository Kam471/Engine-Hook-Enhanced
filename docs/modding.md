# Mods

How a player uses mods with EngineHook, and how an author makes one. The
rules are the crate `enginehook-mods`; the one hook that hands the title a
mod's data file is `crates/enginehook-adapter/src/mod_files/`.

## What works today

| Part | State |
|---|---|
| The mods folder: reading, order, switches, conflicts, zip, log, report | built |
| `enginehook --check-mod <folder or zip>` for authors | built |
| Start once without mods (`--no-mods`), mods held off after a bad start | built |
| The launcher's Mods page: the list, a switch for each mod | built |
| Data files replaced in the running game (`data/`) | built, not yet proven in a run |
| Texture packages and other whole files (`files/`) | studied, not built |
| Streamed models, textures, maps, sounds (`stream/`) | not built |
| Mods with their own code (DLL, ASI), off until the player allows each file | built |
| Programs inside a mod's folder or zip, scripts for a script host | not loaded |

A good mod with none of the kinds that are built is read, listed and named in
the log as `not_used_yet`: the game runs as without it.

## For players

1. Open **Mods** in the launcher and press **Open mods folder**. It is the
   folder `mods` of the data folder, never the game's folder: EngineHook does
   not write, rename or remove one file of the game, with or without mods.
2. Put each mod there as it came: **one folder or one zip per mod**.
3. Come back to the launcher. The page lists every mod with its version and
   author, whether the next start uses it, and if not, why, in the sentences
   the game's log has.

- **Order**: a file that two mods carry is taken from the one that comes
  later. Without a list, mods go by folder name; `mods/load_order.json` gives
  another order. The Mods page shows each mod's number in the order but does not
  change it. The log names the winner and the loser of every shared file.
- **On and off**: the switch on the Mods page. It is saved in
  `mods/load_order.json`, by the mod's `id`, and counts from the next start; a
  mod that you remove and put back keeps it. The first switch writes the present
  order down: a mod added after that comes last. Nothing in the mod is
  changed. Adding `.disabled` to the mod's folder name also turns it off, until
  the switch says otherwise.
- **A `load_order.json` that cannot be read** counts for nothing: every mod is on
  again, in the order of the folder names, and the page and the log say so. The
  next switch writes a new list and keeps the old one as `load_order.json.old1`.
- **One start without mods**: `enginehook --no-mods`. Nothing in the folder
  changes.
- **After a game that did not end in order** (a stop or a crash) with mods in
  use, the next start keeps every mod off and says so in the log. The Mods page
  then has a button **Turn mods on again**; deleting the file `held-off` in
  `mods/.enginehook/` does the same. No mod is blamed by guessing.
- **Removing a mod** is deleting its folder or zip. The game's files were
  never changed, so there is nothing to restore.
- Mods are for single-player. EngineHook has no online play.

### Mods with their own code

A `.dll` or `.asi` file is not content: it is code of other people that runs on
your computer. **It can do whatever you can**: read and delete files, take
passwords, install programs, use the internet. EngineHook cannot check it and
cannot stop it. Say yes only to files whose author and source you trust.

1. Put the file right in the mods folder, not inside a mod's folder or a zip.
2. On the Mods page turn on **Mods with their own code** and answer the
   question. This alone loads nothing.
3. Turn on the file itself. The question shows its name, size, signature and
   SHA-256.

- The answer counts for exactly that file. One that is new, renamed or changed
  (an update too) stays off until you allow it again.
- What you allowed is in `code-mods.allowed` in the data folder, sealed by
  Windows for your user on this PC. A copy from another PC, or one that came
  with a mod, allows nothing; one that cannot be read turns everything off.
  A mod whose code already runs could change it: nothing prevents that.
- Links, files on another computer and 32-bit files are never loaded, and none
  is loaded while EngineHook runs as administrator. It never asks for that.
- `enginehook --no-mods` starts without these too, and after a game that did not
  end in order they are held off with the other mods.
- The log names each file with its SHA-256 (`mods: FOREIGN CODE`), and a crash
  report says which were loaded and which were on the stack.

For authors: the file is loaded with `LoadLibraryExW` by its full path, in the
order of the file names, after EngineHook's hooks are in and before the game's
first instruction. EngineHook's own keyboard and mouse hooks go in just after
the code mods, so a mod that brings its own keyboard and mouse can hook the
title's functions first; EngineHook then leaves its hooks out and its own
keyboard and mouse stand down, as with `ENGINEHOOK_MNK=0`.

- The libraries it imports are looked for in System32 only. One that was allowed
  and loaded before it is found by its name.
- An error in `DllMain` or one that takes longer than 30 seconds ends the
  game by name (`code-mod-start-crashed`, `code-mod-start-hung`). One that answers
  `FALSE` is left out.
- Changing the game's code where EngineHook has a hook ends the game by name
  (`code-mod-over-hook`): this is looked at after each load and then each second.
  One seam is handed over instead: a mod that replaces one of EngineHook's
  prompt-icon hooks with its own takes over the prompt pictures. EngineHook's
  remaining prompt hooks pass through, and the game goes on.
- An `.asi` is a DLL with another ending. EngineHook does not call
  `InitializeASI`, does not stand in for `version.dll`, `dinput8.dll` and the like,
  and has no script hook, no hook library and no interface that says where the
  game lies in memory. `GetModuleHandle(NULL)` is `enginehook.exe`, not the game.

`mods/.enginehook/` is the program's own: unpacked zips, the last report
(`report.json`), the notes about the last start. It can be deleted at any time.

## For authors

A mod is a folder. It needs no manifest: the folder's name is the mod.

```
my-mod/
  mod.json                               optional
  data/common/data/example/values.xml    -> the title's common:/data/example/values.xml
  files/<path under the game folder>     a whole file of the game folder
  stream/<name>.<ext>                    streamed content in the title's own format
```

Three layouts that authors already use are read as they are:

- `data/ stream/ files/` with or without `mod.json` (the `openrage-mod/1`
  standard);
- the title's mount names at the top: `common/ platform/ update/ g/` and
  `stream/`;
- `loose/<name>/...`.

A zip may hold the mod's folder, or one more folder around it (also an outer
`mods/`): that is stepped over.

### `mod.json`

Every field is optional. The form is the community's `openrage-mod/1`; other
keys are kept and ignored.

```json
{
  "schema": "openrage-mod/1",
  "id": "example-values",
  "name": "Example Values",
  "version": "1.0.0",
  "author": "example-author",
  "description": "Changes two made-up values.",
  "requires": [],
  "conflicts": [],
  "load_after": [],
  "load_before": [],
  "enginehook": { "min_version": "3.1" }
}
```

- `targets` (title, platform, builds): a mod that names builds is left out on
  another build, by name. Leave it out for content that does not depend on the
  build.
- `requires`, `conflicts`, `load_after`, `load_before` name other mods by `id`.
- `enginehook.min_version` is the only key of ours.

### What is never taken

- Programs inside a mod: `.dll`, `.asi`, `.exe`, scripts for a script host. They
  are named and left out (see "Mods with their own code"); the mod's content files are still used.
- Changes to the game's archives on disk (`.rpf` files, `patch/` folders).
- A path that leaves the mod's folder, a link, a name longer than 250 bytes.
- A zip that is encrypted, split, larger than 16 GiB unpacked, with more than
  65,536 entries, or that grows more than 200 times.

### Checking a mod

```
enginehook --check-mod my-mod
enginehook --check-mod my-mod.zip
```

It reads the mod as the game start would, alone, and prints what it found:
the layout, each file that is not taken and why, and whether the mod would be
used. It writes nothing. The exit code is 0 for a mod that would be used.

### Making the files

EngineHook carries no game content, no archive key and no reader of the
game's archives, and gives out none. A mod's files are made with the tools
authors already use on their own copy of the game. What a mod carries is the
file as the title reads it by name: plain, not packed into an archive.

An example with made-up content is in `docs/examples/mods/example-values/`.

### Data files

`data/<mount>/<path>` is the title's `<mount>:/<path>`: `common`, `platform`
and the other names the title mounts. The title asks its sources for a file
from the last mounted to the first, and a mod's folder is put last, so the
mod's file is the one it reads.

- The file must lie in the mod under the name the game opens (`mod.json`
  cannot give it another name for this kind).
- Names are matched without regard to case for the letters A to Z only.
- With the mod's folder the path may be 255 bytes at most; a shorter folder
  name helps.
- A file that is a packed resource or an archive of the game is not a data
  file and is left out by name.
- A file that is left out does not count: an earlier mod's file of that name is
  used instead, and a mod of which no file is left is "Not used"
  (`no_file_left` in the log and in the report).
- A reader of the title that does not look its file up by name never sees a
  mod's file. At the end of a game the log lists, for each mod, the files the
  title asked for and those it never asked for: the second list is how an
  author sees that a file is not reached this way.

## The log

```
mods: 1 in use of 3 found
mods: use 1 id="example-values" version="1.0.0" folder="example-values" data=1 files=0 stream=0 bytes=120
mods: skip id="old-pack" folder="old-pack.disabled" status=parked
mods: shared data/common/data/example/values.xml winner="b" over="a"
```

With data files in use the log goes on with `mods: mounted` for each mount
name, `mods: served` for a file the title took, and at the end `mods: run`,
`mods: asked for` and `mods: never asked for` for each mod.

The same is in `mods/.enginehook/report.json` (`openrage-loader-report/1`).
The texts a player reads are in one file, `crates/enginehook-mods/src/texts.rs`,
each with a fixed name, so that they can be translated.
