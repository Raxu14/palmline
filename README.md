<p align="center">
  <img src="images/hero.png" alt="Palmline menu: Quick, Player and Vehicles tabs" width="100%">
</p>

<p align="center">
  <img alt="Licence: GPL-3.0-or-later" src="https://img.shields.io/badge/licence-GPL--3.0--or--later-d4537e">
  <img alt="Written in Rust" src="https://img.shields.io/badge/Rust-1f1f1f?logo=rust">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1d9e75">
  <img alt="Menu languages: EN, PL, RU, TR, ZH" src="https://img.shields.io/badge/menu-EN%20%C2%B7%20PL%20%C2%B7%20RU%20%C2%B7%20TR%20%C2%B7%20ZH-f4a261">
</p>

<p align="center"><a href="#english">English</a> · <a href="#polski">Polski</a> · <a href="#русский">Русский</a></p>

## English

**Palmline** is an in-game mod menu for the game run with the **larp** launcher. One DLL in the
launcher's `mods\` folder; in the game it opens with **F8**.

### Features

- **Tabs:** Quick, Player, Weapons, Vehicles, Character, People, World, Police, Teleport, Money,
  Story, Camera, Menu. Switch with **Q / E** (LB / RB on a controller).
- **Presets:** Drive, Chaos, Calm. Hold **F6** and press **1 / 2 / 3** to apply one without
  opening the menu.
- **Search:** press **Tab** on any page and type a few letters to find any option.
- **Footer:** the game's frame rate (read from the launcher's log) and RAM use.
- **Five languages:** English, Polski, Русский, Türkçe, 中文 (Menu tab → Language).

<table>
  <tr>
    <td align="center"><img src="images/menu-clothes.png" alt="Character / Clothes page" width="100%"><br><sub>Character → Clothes</sub></td>
    <td align="center"><img src="images/menu-people.png" alt="People tab" width="100%"><br><sub>People</sub></td>
    <td align="center"><img src="images/menu-world-slider.png" alt="World tab with a slider" width="100%"><br><sub>World, with a slider</sub></td>
  </tr>
</table>

<p align="center">
  <img src="images/languages.png" alt="The Menu tab in English, Polish and Russian" width="100%">
</p>

### Tested on

Tested on the larp launcher (v1.1.6): <https://github.com/gamingwithhomie/larp>

### Contributing

Rules are in `AGENTS.md`: every menu string in every language (`translations/`), never write the
game's name, never commit anything from the game's files. `cargo test --release --locked` must pass.

## Polski

**Palmline** to menu modów do gry uruchamianej przez launcher **larp**. Jeden plik DLL w folderze
`mods\` launchera, a w grze otwiera się klawiszem **F8**.

### Co potrafi

- **Zakładki:** Quick, Player, Weapons, Vehicles, Character, People, World, Police, Teleport, Money,
  Story, Camera, Menu. Zmiana zakładki: **Q / E** (LB / RB na padzie).
- **Zestawy:** Drive, Chaos, Calm. Przytrzymaj **F6** i naciśnij **1 / 2 / 3**, żeby włączyć zestaw
  bez otwierania menu.
- **Szukanie:** **Tab** na dowolnej stronie i kilka liter znajdzie każdą opcję.
- **Na dole:** liczba klatek gry (z logu launchera) i zużycie RAM.
- **Pięć języków:** English, Polski, Русский, Türkçe, 中文 (zakładka Menu → Language).

Zrzuty ekranu są powyżej, w części angielskiej.

### Testowane na

Testowane na launcherze larp (v1.1.6): <https://github.com/gamingwithhomie/larp>

### Dla kontrybutorów

Zasady w `AGENTS.md`: każdy napis menu w każdym języku (`translations/`), nazwy gry nie piszemy,
niczego z plików gry nie commitujemy.

## Русский

**Palmline** — внутриигровое мод-меню для игры, запущенной через лаунчер **larp**. Один DLL в папке
`mods\` лаунчера; в игре меню открывается клавишей **F8**.

### Возможности

- **Вкладки:** Quick, Player, Weapons, Vehicles, Character, People, World, Police, Teleport, Money,
  Story, Camera, Menu. Переключение — **Q / E** (LB / RB на геймпаде).
- **Наборы:** Drive, Chaos, Calm. Удерживайте **F6** и нажмите **1 / 2 / 3**, чтобы включить набор,
  не открывая меню.
- **Поиск:** нажмите **Tab** на любой странице и введите несколько букв, чтобы найти любую опцию.
- **Внизу:** частота кадров игры (из лога лаунчера) и расход RAM.
- **Пять языков:** English, Polski, Русский, Türkçe, 中文 (вкладка Menu → Language).

Скриншоты — выше, в английской части.

### Проверено на

Проверено на лаунчере larp (v1.1.6): <https://github.com/gamingwithhomie/larp>

### Для участников

Правила — в `AGENTS.md`: каждая строка меню на всех языках (`translations/`), название игры не
пишем, ничего из файлов игры не коммитим.

---

Based on worldsmith by worldsmithh. Licence: GPL-3.0-or-later (`LICENSE`), with the attribution
term in `NOTICE.md`.
