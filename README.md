<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Belfry Agents logo">

<h1>Belfry Agents</h1>

Shows which Claude Code and Codex sessions are working, which may be waiting for you, and what they use.

[Website](https://belfry-agents.nafru.com/en/) | [Download](https://github.com/0furkancolak/belfry-agents/releases/latest) | [Sponsor](https://github.com/sponsors/nafrucom)

English | [Türkçe](README.tr.md) | [Deutsch](README.de.md)

[![Release](https://img.shields.io/github/v/release/0furkancolak/belfry-agents)](https://github.com/0furkancolak/belfry-agents/releases/latest)
[![CI](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml)
[![Licence: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="The Belfry Agents window: a list of eleven agents with state, activity, tokens, memory and CPU, the use of the last 7 days below it, and the details of the selected agent at the right. The data is invented.">
</picture>

## The problem it solves

One agent writes tests, another hunts a bug, and then you forget about them. One has been waiting for your approval for twenty minutes, another has been open for three days and holds on to memory. How many tokens went into which project is lost somewhere between the windows.

Belfry Agents lists every Claude Code and Codex process on your computer with its state, last activity, memory, CPU and tokens. It only reads. It never shows or stores message text, and it never stops a session.

## Features

- **State of every agent.** Working, waiting, idle or unknown, estimated from file times and CPU use.
- **Activity on a time axis.** The window shows when each agent worked and when it may have waited for you.
- **Tokens by session.** Input, cached input and output, with the share of Claude subagents in a column of its own.
- **The last seven days.** `--usage` prints the tokens day by day, closed sessions included.
- **Cost estimate.** Enter your own prices and it calculates an amount. No prices are built in.
- **By folder.** Agents that are open in the same project can share one line.
- **Alerts.** It warns about memory, and on request about long silence and high token counts.
- **Terminal, window and scripts.** A live view, a window with a small companion, and JSON and CSV output.

## Install

**macOS** (13 or later, Apple Silicon and Intel), with [Homebrew](https://brew.sh). The command for the terminal comes with the app:

```sh
brew install --cask 0furkancolak/tap/belfry-agents
```

**Windows** (x86_64), with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install belfry-agents
```

**Installers** are on the [page of the latest release](https://github.com/0furkancolak/belfry-agents/releases/latest): `.dmg` for macOS, `setup.exe` for Windows and `.deb` for Debian and Ubuntu (x86_64). A `.tar.gz` for other Linux distributions and `SHA256SUMS` are there as well. The Mac package is signed and approved by Apple. The Windows files are not signed, so Windows warns when you open a copy that you downloaded yourself.

**From source**, with Rust 1.95 or newer (the window was tried with 1.101):

```sh
git clone https://github.com/0furkancolak/belfry-agents
cd belfry-agents
cargo install --path . --locked                  # terminal only
cargo install --path . --locked --features gui   # with the window
```

On Debian and Ubuntu, building the window needs `libfontconfig1-dev`, `libxkbcommon-x11-dev` and `libwayland-dev`.

## Quick start

```sh
belfry-agents                # live view in the terminal, q quits
belfry-agents --gui          # open the window
belfry-agents --by-folder    # one line per folder
belfry-agents --usage        # tokens of the last 7 days
belfry-agents --json         # for other programs, --csv for spreadsheets
```

The most useful keys of the window:

| Key | What it does |
| --- | --- |
| Up, Down, `Enter` | Select an agent, show or hide its details |
| `/` or `Cmd+F` | Search by folder or process ID |
| `F`, `A` | Filter by state, by program |
| `Z` | Change the time range: 30 minutes, 2, 8 or 24 hours |
| `G` | Group by folder |
| `M` | Open the small window |

On Linux and Windows it is `Ctrl` instead of `Cmd`. Prices and alerts go into the optional file `~/.config/belfry-agents/settings.json`. The numbers here are invented:

```json
{
  "currency": "USD",
  "prices_per_million_tokens": {
    "model-name": { "input": 1.0, "cached": 0.1, "output": 5.0 }
  },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

## Limits

- The state is a guess. An agent that waits for permission looks like `working` for the first minute, and a long command without CPU use can look like `waiting`.
- It has not been tried with real Codex sessions. That part was written from public descriptions and tested with invented files.
- The format of the session files is not documented and can change. What is not known is shown as `unknown`, and a value ending in `?` belongs to a session that was guessed by its folder.
- The cost is an estimate. Discounts and subscriptions are not considered.
- On Windows the tests run with invented agents on a Windows Server 2022 machine of GitHub. Nobody has used it there by hand or with real sessions.
- The present window has not been run on Linux yet.
- On macOS it was tried on an Apple M4 with macOS 27.3. The Intel half of the Mac package was only started with Rosetta, never used on a real Intel Mac. Mouse clicks, notifications and saving a CSV file from the window are untried.

The [full list](docs/usage.md#limits) is in the reference. This is an independent project, not affiliated with Anthropic or OpenAI. Claude is a product of Anthropic, and Codex is a product of OpenAI.

## Documentation

- [Full reference](docs/usage.md): every option and key, how it works, how it was checked, all limits
- [Changelog](CHANGELOG.md)
- `belfry-agents --help` shows the options in the terminal

## Contributing

Bug reports and ideas are welcome as an [issue](https://github.com/0furkancolak/belfry-agents/issues). Before a pull request, please run `cargo test --locked`. The tests of the window also need `--features gui`. Please report security problems privately, as described in [SECURITY.md](SECURITY.md). For everything else there is the [Nafru contact page](https://nafru.com/en/contact).

## Support

If Belfry Agents saves you time, you can support its development through [GitHub Sponsors](https://github.com/sponsors/nafrucom). Every feature stays free either way.

## Licence

[Apache-2.0](LICENSE). The licences of third party software are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Made by [Nafru](https://nafru.com/en).
