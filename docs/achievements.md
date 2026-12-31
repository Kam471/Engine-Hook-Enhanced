# Achievements

EngineHook answers the game's own achievement requests on this PC. Nothing is sent
anywhere and no account is asked for.

## What the player sees

- When an achievement is unlocked, a notice at the edge of the picture says so for eight
  seconds, with its name and its picture.
- What the loaded save already had is one line that counts, "28 achievements found in your
  save", and not one for each. The game reports those one at a time, about one a second.
- The launcher's page **Achievements** shows all 55 with their name and what to do: when
  each was unlocked or found, or how far it is where the game reports a part.
- The F10 menu has the same page, "Achievements": the total and the score on top, then every
  one with the day it was unlocked, how far it is, or that it is locked. Keyboard, mouse and
  gamepad go through it as on the other pages.
- Each has a picture, faint until it is unlocked. They are drawings of our own, made on purpose
  like quick ones in Paint, with no scene, logo or likeness of the platform's.
- Each has its grade (platinum, gold, silver or bronze) as a medal of our own drawing, with
  one to four dots so that the colour is not all that tells them apart, and what it adds to
  the score of 1000.
- 28 of them are hidden: their names tell some of the story. Until such a one is unlocked
  the page says only "Hidden achievement" and its grade, and all of them share one picture.
  The button "Show hidden achievements", in the launcher and in F10, uncovers them all,
  after a question; it is `show_hidden_achievements` in the settings file, off by default.
  The notice in the game always names what was unlocked.
- They are kept in `data/saves/enginehook-achievements.txt`, beside the saves of the game and
  not among them. The file of a version that kept it loose in `data` is moved there; when
  such a version is used again later, the next start of the game joins its file with this one.
  A new game, an older save or an update of EngineHook takes none away.

## Names

On this platform the names, descriptions and pictures come from the online service. The
game's program, its package files and its readable text do not hold them; encrypted entries
of the archives were not searched. So EngineHook carries

- the **names**, the game's own ones in each of the twelve languages of the menu, as facts
  from public lists: at least two that agree for every language. Those lists are in the
  order of the game's own numbers;
- the **grade**, the score and which ones are hidden, as facts from the same lists;
- **what to do**, in our own words, never the platform's text;
- no picture of the platform ([asset policy](asset-policy.md)).

The menu and the notice follow the menu's language; the launcher has English only.
They are texts like any other: `achievement-<number>` and `achievement-<number>-about` in
`crates/enginehook-text/lang/`, tied to the numbers in `enginehook_settings::achievements`.

## How the game reaches us

The game has a table of 55 rows, filled at its start: rows 1 to 54 carry the numbers 1 to 54,
the first row has the number 1000 and is reported when the others are done. A tracker for
each row evaluates its goal and reports progress. A services library linked into the game turns that into web requests, made with the
`libHttpClient.GDK.dll` that the game brings:

| When | Request |
|---|---|
| after the sign-in | `GET /users/xuid(...)/achievements?titleId=...` |
| an achievement goes on | `POST /users/xuid(...)/achievements/<service>/update` with number and percent |

The game marks an achievement as unlocked only when the second request succeeds. So the
answer is given after the file is on the disk, and a file that cannot be written is a
failed request, which is never told as a success.

Neither request needs an engine seam: both pass through a public function of the library,
`HCSetHttpCallPerformFunction`, with which a program carries out the requests itself.

A request does not say whether the player did it now or the save already had it. The game
knows: a tracker whose save was just restored carries a flag that its first evaluation
clears. The seam `policy/achievement-origin`
keeps that flag, and the store asks it when it unlocks a number.

## Design

| Part | Where |
|---|---|
| the place in the library, and the answer to every other host | `enginehook-hle/src/modules/achievements/client.rs` |
| request to answer | `achievements/service.rs` |
| the file | `achievements/store.rs` |
| unlocked now or found in the save | `enginehook-adapter/src/achievement_origin` |
| the pictures: 256 x 256 PNG files of sixteen colours, in the program | `enginehook-settings/src/achievements/pictures.rs` |
| the numbers' names | `enginehook-settings/src/achievements.rs` |
| the line in the picture | `enginehook-adapter/src/title_settings/unlocked.rs` |
| the launcher's page | `apps/enginehook/src/launcher/achievements` |
| the F10 page | `enginehook-settings/src/menu_view/achievements.rs`; what it shows comes from `apps/enginehook/src/unlocked.rs` |

- The game's thread only hands over the request. Reading, writing and answering run on a
  worker; the frame looks at one atomic number. The F10 page is read and drawn on the menu's
  worker, only while it shows: closed, it costs the frame nothing.
- The file is written whole beside the old one and renamed over it
  (`enginehook_contract::durable`).
- The file's form is 2: an unlocked line ends with `game` or `save`. Form 1, which did not
  tell them apart, is read as `game` and written as form 2 at the next change.
- A percentage only rises. A repeated unlock succeeds, keeps the first time and shows no
  second line.
- A damaged file is copied to `enginehook-achievements.damaged-<time>.txt`; its good lines
  go on. A file of a later form or of another title is left as it is, and the requests fail
  with that reason in the log.
- What the game was not seen to ask is refused by name in the log, as
  `achievements-request-...`: a number other than 1 to 54 and 1000, another player, another form. The
  answer is then always a 4xx: after a 5xx the services library tries a second route
  that does not exist here.
- Requests to any other host fail as they did before: no network.

## Tests

`cargo test -p enginehook-hle --lib achievements` covers the file, the answers and the
refusals. The ignored test `the_titles_library_brings_our_answers` does the same through
the real library of your own copy: set `ENGINEHOOK_GAME_DIR` to its folder and add
`-- --ignored`.
