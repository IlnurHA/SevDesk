# SevDesk — guide for Claude

Windows-only Rust console app: several "desktops", each a folder. Switching a desktop
rewrites the `Desktop` value under
`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders` and restarts
`explorer.exe`. Crate name: `several_desktops`. Edition 2021.

At session start, if present, read `NOTE.md` (local, untracked session notes: current
branches, open issues, next steps) and `CLAUDE.local.md` (personal preferences). NOTE.md can
be out of date, so also check `gh issue list`, `gh pr list` and `git status`.

## Repository rules

- `main` is protected (ruleset "main protection"): PR required (0 approvals), both CI checks
  must pass, no bypass. Never push to `main` directly.
- Branch names: `fix/<topic>`, `refactor/<topic>`, `feat/<topic>`, `docs/<topic>`, `chore/<topic>`.
- Commit messages: conventional style, issue reference at the end, e.g.
  `fix: create desktop dir on every startup (Fixes #3)`.
- CI (`.github/workflows/`, windows-latest, runs on PRs to `main` and pushes to `main`):
  - "Build and Test Rust project": `cargo build`, `cargo test`
  - "Lint Rust project": `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`
- Before proposing a PR, run locally: `cargo fmt --all`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`.
- Git hooks in `.githooks/` (enable once per clone: `git config core.hooksPath .githooks`):
  - `pre-commit`: `cargo fmt --check` when Rust files are staged
  - `pre-push`: clippy and tests, same as CI
  - Don't bypass them with `--no-verify` unless the user asks.

## Running it — careful

Running the binary **changes the real Windows Desktop and kills explorer.exe**. Don't run
`cargo run` or commands like `cd`/`change_desk`/`remove_desk` without asking.
`remove_desk` on a common desktop permanently deletes its folder (issue #4).
If the repo lives under `<base>\desktops`, its parent folder counts as a common desktop and
`remove_desk` could delete the repo — use a separate test base folder.
Recovery steps are in README ("Restoring the default Desktop").

## Architecture

```text
src/
  main.rs             startup: base path prompt, creates base layout, loads data,
                      offers to register the current desktop, then hands off to AppManager
  shortcuts.rs        AppManager: runs CLI args (";"-separated commands), then the main loop.
                      Threads: rdev keyboard listener (LCtrl+LShift+Alt+<digit> -> bind "<digit>")
                      and stdin reader push into Arc<Mutex<Vec<String>>>; main thread drains it
                      (busy-wait, issue #12). Also KeyBoardState.
  command_handler.rs  CommandHandler { specific_desktops, base_path, desktops_path, binds }.
                      parse_command(String) parses AND executes (issue #17); handle(Action)
                      executes. help text lives here. reboot_explorer().
  model.rs            Action enum, SpecificDesktop { name, path }, file/dir name constants
  logic.rs            create/change/remove common & specific desktops, get_current_desktop,
                      files_of, get_common_desktop (reads dir each call)
  data_manager.rs     data files: read/write/create/exists checks, load_info
  regchange.rs        winreg: Desktop shell folder value, autostart (HKCU\...\Run "SevDesk")
  fs_lib.rs           read_dir wrapper, remove file/dir
  tools.rs            find / find_with_index (clone-heavy, issue #16)
```

Data model:

| Item | Location | Format |
| --- | --- | --- |
| `base_data_file.txt` | **process CWD** (issue #7) | base path (may be relative, issue #6) |
| `specific_desktops_data_file.txt` | `<base>` | `name>>path` per line |
| `binds.txt` | `<base>` | `bind desk` per line |
| `desktops\<name>\` | `<base>` | common desktops (one folder each) |

- Common desktop = folder under `<base>\desktops`. Specific desktop = any existing folder,
  registered by name. `blank` is a common desktop auto-created on first `cd blank`.
- Any unknown command word is treated as a bind name.
- Errors are `Result<_, String>` throughout; many `map_err(|_| ...)` and `expect` (issues #13, #14).
- Dependencies: `winreg`, `rdev` (global hotkeys), `clearscreen`, `process_path`.
- No tests exist yet; #17 (split parsing from execution) is the planned way to make parsing testable.
