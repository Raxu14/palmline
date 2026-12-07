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

### Install (larp)

1. Build: `cargo build --release --locked`. This gives `palmline.dll` and `palmline_core.dll`.
2. Copy `palmline.dll` to `Larp\mods\`. If `mods\` has another menu on F8, move it somewhere
   else, or F8 opens two menus.
3. Start the game and press F8.

Settings, saved positions and the log: `%LOCALAPPDATA%\palmline\`.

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

### Instalacja (larp)

1. Zbuduj: `cargo build --release --locked`. W wyniku dostajesz `palmline.dll` i `palmline_core.dll`.
2. Skopiuj `palmline.dll` do `Larp\mods\`. Jeśli w `mods\` jest inne menu na F8, przenieś je gdzie
   indziej, bo inaczej F8 otworzy dwa menu.
3. Uruchom grę i naciśnij F8.

Ustawienia, zapisane pozycje i log: `%LOCALAPPDATA%\palmline\`.

### Dla kontrybutorów

Zasady w `AGENTS.md`: każdy napis menu w każdym języku (`translations/`), nazwy gry nie piszemy,
niczego z plików gry nie commitujemy.
