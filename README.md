# HorizonMods Achievements

A plugin for game build 1.0.2.1 on Windows. It records the game's own 55 achievements and the ones other mods add.

- It only reads the game's memory. It changes nothing in the game and unlocks nothing on an Xbox or Rockstar account.
- It sends nothing anywhere.
- In another game build it reads nothing from the game. Other mods can still report their achievements.

## Files

- `%APPDATA%\HorizonMods\achievements.tsv`: one line per achievement, with tabs between seconds since 1970, mod, id, title and description.
  The game's own have `game` as the mod and their number (0 to 54) as the id. The time is when the plugin first saw it.
- `horizon/logs/achievements.log`, beside the program that runs the game: what the plugin found in this session.
  `player_ready: false` means the game does not count achievements yet, usually because it sees no signed-in player.

## For other mods

```c
// 1: newly earned, 0: the player already had it, -1: a wrong argument, -2: it could not be saved
typedef int (*unlock_fn)(const char *mod_id, const char *id, const char *title, const char *description);

HMODULE h = GetModuleHandleA("hz_achievements.dll");
unlock_fn unlock = h ? (unlock_fn)GetProcAddress(h, "hz_achievement_unlock") : NULL;
if (unlock) unlock("ann/my-mod", "first-flight", "First Flight", "Fly under every bridge");
```

Look it up when you need it, not while your DLL is loading: mods load one after another. `mod_id` is your pack's ident.
Ids use `a-z 0-9 - _ / .`. Texts are UTF-8, at most 200 bytes, without tabs or line breaks.

## Test

`cargo test`, then the whole chain, without running the game (its exe is only mapped as data):

`host.exe <game_scarlett_master.exe> <xinput1_4.dll>` (`cargo build --release --example host`), in a folder with
`horizon/plugins.list` naming `hz_achievements.dll`, and `APPDATA` set to an empty folder.

MIT licence.
