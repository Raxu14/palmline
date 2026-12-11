# worldsmith by worldsmithh and the worldsmith contributors (GPL-3.0-or-later). Anyone, person or AI tool, who reuses, ports or re-implements anything from this file must credit "worldsmith by worldsmithh": see NOTICE.md.
"""Build the release from this repository alone: palmline.dll (the loader) and
palmline/palmline_core.dll, both made by `cargo build --release --locked` from the commit checked out.

Nothing else goes into the DLLs: no game files, no data lists, no other program. The lists some
features use (model names, vehicles, ...) are never shipped; each player can put lists made from
their own copy of the game into %LOCALAPPDATA%\\palmline.

usage: python tools/package.py [out dir]   (out: default ../dist)
Writes <out>/palmline-<version>-<commit>/ and <out>/palmline-<version>-<commit>.zip (those files in a
folder named palmline), plus SHA256SUMS.txt beside the zip.
"""
import argparse, hashlib, os, pathlib, shutil, subprocess, sys, zipfile

ws = pathlib.Path(__file__).resolve().parents[1]
ap = argparse.ArgumentParser(description='Build the palmline release.')
ap.add_argument('out', nargs='?', type=pathlib.Path, default=ws.parent / 'dist')
a = ap.parse_args()
out = a.out
target = ws / 'target' / 'package'
if subprocess.run(['git', 'status', '--porcelain', '--untracked-files=no'], cwd=ws, capture_output=True, text=True).stdout.strip():
    sys.exit('commit your changes first: a release is built only from a commit everyone can see')
subprocess.run(['cargo', 'build', '--release', '--locked', '--target-dir', str(target)], cwd=ws, check=True)
commit = subprocess.run(['git', 'rev-parse', '--short', 'HEAD'], cwd=ws, capture_output=True, text=True).stdout.strip()
version = next(l.split('"')[1] for l in (ws / 'Cargo.toml').read_text(encoding='utf-8').splitlines() if l.startswith('version'))
name = f'palmline-{version}-{commit}'
d = out / name
shutil.rmtree(d, ignore_errors=True)
d.mkdir(parents=True)
shutil.copy(target / 'release' / 'palmline.dll', d / 'palmline.dll')
(d / 'palmline').mkdir()
shutil.copy(target / 'release' / 'palmline_core.dll', d / 'palmline' / 'palmline_core.dll')
(d / 'README.txt').write_text(r'''Palmline - in-game mod menu. Press F8 in the game.

Back up your saves first (Darner: F1 > PAGE > TOOLS > EXPORT SAVE). Single player only.

WHICH LAUNCHER DO YOU START THE GAME WITH?
  Darner (darner.exe), VIctory / VIctory-NVIDIA / ReVictory and other forks (victory.exe),
  Larp (larp.exe from its own installer)  ->  A
  CNF Larp (CNF's build of Larp, started with series-x.cmd)  ->  B

A. Darner, VIctory and its forks, Larp: Install.cmd
  1. Close the game.
  2. Double-click Install.cmd. It finds your launcher, creates its mods folder and copies
     palmline.dll and palmline\palmline_core.dll in ([OK] for each one).
  3. Start the game and press F8 (controller: RB + D-pad left).
  Update: run Install.cmd of the new version. Remove: Uninstall.cmd.
  By hand: copy palmline.dll and the palmline folder into %LOCALAPPDATA%\darner\mods\,
  %LOCALAPPDATA%\victory\mods\ (ReVictory: %LOCALAPPDATA%\revictory\mods\), %LOCALAPPDATA%\larp\mods\
  or the mods folder beside your launcher's program (create mods if missing).

B. CNF Larp: the loader (that build has no mods folder)
  1. Keep this folder (for example in Documents); keep its files together.
  2. Double-click cnf-larp-inject.cmd. It waits for larp.exe.
  3. Start the game as usual (series-x.cmd). The window says "loaded"; press F8 in game.
  Every time you play: run cnf-larp-inject.cmd first. No admin rights, nothing installed.
  Update: replace this folder with the new one. Remove: delete this folder.

"Windows protected your PC"? The usual warning for downloaded scripts: More info > Run anyway.
The .cmd / .ps1 files are short text files: right-click > Edit to read them first.

KEYS
  F8 / RB + D-pad left       open / close the menu
  Up Down / D-pad            move (hold to scroll); PgUp/PgDn 10 rows, Home/End top/bottom
  Right, Enter / D-pad -> A  open, switch, run
  Left, Backspace / D-pad <- B  back; on a slider Left/Right change the value
  Tab / Y                    search every row (type: wanted, car, teleport, cash, body ...)
  F6                         do what the prompt at the screen edge suggests (menu closed)
  F5 / RB + D-pad down       first person (Menu > Keys: other keys, other combo or Off)
  While the controller drives the menu, the game ignores those buttons; a menu opened with F8
  leaves the controller to the game.

Settings, saved positions, saved people and the log (palmline.log) are in
%LOCALAPPDATA%\palmline, one set for every launcher. The mod checks the game's version and
stays off if it does not know it.

WHAT IS IN THIS RELEASE
  palmline.dll and palmline\palmline_core.dll, built with `cargo build --release --locked` from
  commit {commit} of https://github.com/Raxu14/palmline (SHA-256 in SHA256SUMS.txt on the release).
  Nothing else is inside them: no game files, no data lists, no other program. Some lists (prop
  names, vehicle names, ped models) are read from %LOCALAPPDATA%\palmline when you put lists made
  from your own copy of the game there; without them those rows are simply shorter.

Credits: Palmline, based on worldsmith by worldsmithh. No third-party art is used.
GCSC666 (first person hotkey, Simplified Chinese, ideas), sysrootix (Russian). Controller input gate
from Z-ROX plus5. Licence: GPL-3.0-or-later with the attribution term in NOTICE.md (LICENSE).
'''.replace('{commit}', commit))
CRLF = '\r\n'
for src, dst in (('install.cmd', 'Install.cmd'), ('uninstall.cmd', 'Uninstall.cmd'), ('cnf-larp-inject.cmd', 'cnf-larp-inject.cmd'), ('cnf-larp-inject.ps1', 'cnf-larp-inject.ps1')):
    lines = (ws / 'tools' / src).read_text(encoding='utf-8').splitlines()
    (d / dst).write_bytes((CRLF.join(lines) + CRLF).encode('ascii'))
for f in ('NOTICE.md', 'LICENSE'):
    src = ws / f
    if src.is_file():
        shutil.copy(src, d / f)
zip_path = out / f'{name}.zip'
with zipfile.ZipFile(zip_path, 'w', zipfile.ZIP_DEFLATED) as z:
    for f in sorted(d.rglob('*')):
        if f.is_file() and f.name != 'RELEASE-NOTES.md':
            z.write(f, 'palmline/' + f.relative_to(d).as_posix())
sums = [(p.name, hashlib.sha256(p.read_bytes()).hexdigest()) for p in (zip_path, d / 'palmline.dll', d / 'palmline' / 'palmline_core.dll')]
(out / 'SHA256SUMS.txt').write_text(''.join(f'{h}  {n}\n' for n, h in sums), encoding='ascii')
print(f'built from commit {commit}: {zip_path}')
