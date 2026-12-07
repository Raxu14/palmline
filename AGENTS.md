# Rules for contributors and AI coding agents

1. Every new menu string goes into every file in `translations/` in the same change, translated by
   meaning. `cargo test --release` rewrites `translations/en.toml` from the code and fails (test
   `every_language_has_every_string`) when a language is missing a line.
2. Never commit anything from the game's files (assets, code, text, tables, name lists, dumps,
   screenshots). Data lists the release needs are built outside this repository.
3. Never write the game's name: say "the game".
4. Keep `LICENSE`, `NOTICE.md` and the first line of every code file as they are.
5. `cargo test --release --locked` and `cargo build --release --locked` must pass.
