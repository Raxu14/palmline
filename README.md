# Palmline

Menu modów do gry uruchamianej przez **larp** (i inne forki VIctory). Jeden plik DLL w folderze
`mods\` launchera, a w grze otwiera się klawiszem **F8**.

Based on worldsmith by worldsmithh. Licencja: GPL-3.0-or-later (`LICENSE`), z dodatkowym warunkiem uznania autorstwa z `NOTICE.md`.

## Instalacja (larp)

1. Zbuduj: `cargo build --release --locked`. W wyniku dostajesz `palmline.dll` i `palmline_core.dll`.
2. Skopiuj `palmline.dll` do `Larp\mods\`. Jeśli w `mods\` jest inne menu na F8, przenieś je gdzie
   indziej, bo inaczej F8 otworzy dwa menu.
3. Uruchom grę i naciśnij F8.

Ustawienia, zapisane pozycje i log: `%LOCALAPPDATA%\palmline\`.

## Dla kontrybutorów

Zasady w `AGENTS.md`: każdy napis menu w każdym języku (`translations/`), nazwy gry nie piszemy,
niczego z plików gry nie commitujemy.
