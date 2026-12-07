# Palmline

[English](#english) · [Polski](#polski)

Based on worldsmith by worldsmithh. Licence: GPL-3.0-or-later (`LICENSE`), with the attribution
term in `NOTICE.md`.

## English

An in-game mod menu for the game run with **larp** (and other VIctory forks). One DLL in the
launcher's `mods\` folder; in the game it opens with **F8**.

### What it does

- Tabs: Quick, Player, Weapons, Vehicles, Character, People, World, Police, Teleport, Money,
  Story, Camera, Menu. Switch tabs with **Q / E** (LB / RB on a controller).
- Quick presets: **Drive**, **Chaos**, **Calm**. Hold the act key (**F6**) and press **1 / 2 / 3**
  to apply one without opening the menu.
- The footer shows the game's frame rate (read from the launcher's log) and RAM use.
- Menu languages: English, Polski, Русский, Türkçe, 中文 (Menu tab → Language, Left / Right).

### Tested on

Tested on the larp launcher (v1.1.6): <https://github.com/gamingwithhomie/larp>

### Contributing

Rules are in `AGENTS.md`: every menu string in every language (`translations/`), never write the
game's name, never commit anything from the game's files. `cargo test --release --locked` must pass.

## Polski

Menu modów do gry uruchamianej przez **larp** (i inne forki VIctory). Jeden plik DLL w folderze
`mods\` launchera, a w grze otwiera się klawiszem **F8**.

### Co potrafi

- Zakładki: Quick, Player, Weapons, Vehicles, Character, People, World, Police, Teleport, Money,
  Story, Camera, Menu. Zmiana zakładki: **Q / E** (LB / RB na padzie).
- Szybkie zestawy: **Drive**, **Chaos**, **Calm**. Przytrzymaj klawisz akcji (**F6**) i naciśnij
  **1 / 2 / 3**, żeby włączyć zestaw bez otwierania menu.
- Na dole: liczba klatek gry (z logu launchera) i zużycie RAM.
- Języki menu: English, Polski, Русский, Türkçe, 中文 (zakładka Menu → Language, lewo / prawo).

### Testowane na

Testowane na launcherze larp (v1.1.6): <https://github.com/gamingwithhomie/larp>

### Dla kontrybutorów

Zasady w `AGENTS.md`: każdy napis menu w każdym języku (`translations/`), nazwy gry nie piszemy,
niczego z plików gry nie commitujemy.
