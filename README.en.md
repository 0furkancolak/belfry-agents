# belfry-agents

<img src="assets/logo/logo.svg" alt="belfry-agents logo: a bell tower with its bell in view" width="128">

[Türkçe](README.md)

Shows the Claude Code and Codex processes that are running on your computer: which ones are working, which ones may be waiting for you, and how much memory, CPU and how many tokens they use. It only reads. It never shows or stores message text, and it never stops a session.

![The belfry-agents window with invented data: the list of agents and the last 7 days, and the details of the selected agent on the right](docs/ekran.png)

## Install

**macOS**, with [Homebrew](https://brew.sh). The package runs on Apple Silicon and Intel:

```sh
brew install --cask 0furkancolak/tap/belfry-agents
```

The package for **Linux** is on the Releases page.

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install belfry-agents
```

Installers are on [the page of the latest release](https://github.com/0furkancolak/belfry-agents/releases/latest): `.dmg` for Mac, `-setup.exe` for Windows, `.deb` for Debian and Ubuntu. The Windows file is not signed, so Windows warns when it is opened.

The packages can also be downloaded by hand from the [Releases](https://github.com/0furkancolak/belfry-agents/releases) page.

- **macOS 13 or newer, Apple Silicon and Intel.** Move `Belfry Agents.app` to Applications and open it. The same package has a `belfry-agents` program for the terminal. The package is signed and approved by Apple.
- **Linux, x86_64.** The packaged program needs `libxkbcommon-x11-0`, and `libvulkan1 mesa-vulkan-drivers` for the window. `belfry-agents.desktop` and `belfry-agents.svg` add it to the application menu.
- **Windows, x86_64.** Copy `belfry-agents.exe` from the package to a folder on your `PATH`. `belfry-agents --gui` opens the window. The package is not signed, so Windows warns when a copy downloaded by hand is opened.
- **From source.** Rust 1.95 or newer; the window was tried with Rust 1.101. On Debian and Ubuntu the window also needs `libfontconfig1-dev libxkbcommon-x11-dev libwayland-dev`.

  ```sh
  cargo install --path . --locked                  # terminal only
  cargo install --path . --locked --features gui   # with the window
  ```

## Examples

```sh
belfry-agents                # live terminal view, q quits
belfry-agents --once         # print the table once
belfry-agents --by-folder    # one line per folder
belfry-agents --json         # JSON for other programs
belfry-agents --csv          # CSV for spreadsheets
belfry-agents --usage        # tokens of the last 7 days
belfry-agents --gui          # open the window
belfry-agents --help         # every option and key
```

Prices for a cost estimate and alert limits go into the optional file `~/.config/belfry-agents/settings.json`, on Windows `%USERPROFILE%\.config\belfry-agents\settings.json`:

```json
{
  "currency": "USD",
  "prices_per_million_tokens": { "model-name": { "input": 1.0, "cached": 0.1, "output": 5.0 } },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

The program has no built-in prices. The numbers above are invented.

## Limits

- The terminal commands, the live view and the window were tried on macOS 27.3 (Apple M4). Mouse clicks, notifications, showing a folder in Finder, copying a path and saving a CSV file from the window were not tried there. The Intel version was tried with Rosetta and not on a real Intel Mac. The current window has not been run on Linux yet.
- On Windows the tests run with invented agents on a Windows Server 2022 machine of GitHub. The window was opened there without a graphics card and a picture of it was checked, but nobody has used the program by hand, with real sessions or together with the desktop applications.
- On Windows the small `cmd.exe` process that runs `claude.cmd` or `codex.cmd` from npm is not counted, an agent that was started as administrator may be missing unless belfry-agents runs as administrator too, and a window that was started from a terminal closes together with that terminal.
- It has not been tried with real Codex sessions.
- Working and waiting are guesses from the times in the session files and from CPU use.
- The format of the session files is not documented by their makers and can change. Values that are not known are shown as `unknown`.
- A value ending in `?` belongs to a session that was guessed by its folder.
- The cost is an estimate. Discounts and subscriptions are not considered.

The [Turkish README](README.md) describes every key, how it works, and all limits.

## License

[Apache-2.0](LICENSE). Licences of the libraries and icons are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

This is an independent project. It is not affiliated with Anthropic or OpenAI. Claude is a product of Anthropic, and Codex is a product of OpenAI.
