# belfry-agents

<img src="assets/logo/logo.svg" alt="belfry-agents logo: a bell tower with its bell in view" width="128">

[Türkçe](README.md)

Shows the Claude Code and Codex processes that are running on your computer: which ones are working, which ones may be waiting for you, and how much memory, CPU and how many tokens they use. It only reads. It never shows or stores message text, and it never stops a session.

![The belfry-agents window with invented data: the list of agents and the last 7 days, and the details of the selected agent on the right](docs/ekran.png)

## Install

Packages are on the [Releases](https://github.com/0furkancolak/belfry-agents/releases) page once a version is published.

- **macOS 13 or newer, Apple Silicon.** Move `belfry-agents.app` to Applications and open it. The same package has a `belfry-agents` program for the terminal. If Apple has not notarized the package, macOS blocks the first start; allow it under System Settings → Privacy & Security.
- **Linux, x86_64.** The packaged program needs `libxkbcommon-x11-0`, and `libvulkan1 mesa-vulkan-drivers` for the window. `belfry-agents.desktop` and `belfry-agents.svg` add it to the application menu.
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

Prices for a cost estimate and alert limits go into the optional file `~/.config/belfry-agents/settings.json`:

```json
{
  "currency": "USD",
  "prices_per_million_tokens": { "model-name": { "input": 1.0, "cached": 0.1, "output": 5.0 } },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

The program has no built-in prices. The numbers above are invented.

## Limits

- The terminal commands, the live view and the window were tried on macOS 27.3 (Apple M4). Mouse clicks, notifications, showing a folder in Finder, copying a path and saving a CSV file from the window were not tried there. The current window has not been run on Linux yet.
- It has not been tried with real Codex sessions.
- Working and waiting are guesses from the times in the session files and from CPU use.
- The format of the session files is not documented by their makers and can change. Values that are not known are shown as `unknown`.
- A value ending in `?` belongs to a session that was guessed by its folder.
- The cost is an estimate. Discounts and subscriptions are not considered.

The [Turkish README](README.md) describes every key, how it works, and all limits.

## License

[MIT](LICENSE). Licences of the libraries and icons are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

This is an independent project. It is not affiliated with Anthropic or OpenAI. Claude is a product of Anthropic, and Codex is a product of OpenAI.
