# Belfry Agents: full reference

[Back to the README](../README.md) | English | [Türkçe](usage.tr.md)

## Installing a package by hand

The [Releases](https://github.com/0furkancolak/belfry-agents/releases) page has a `.dmg` for macOS, a `-setup.exe` for Windows, and a `.deb` and a `.tar.gz` for 64 bit Linux.

- **macOS 13 or later.** Open the `.dmg`, drag `Belfry Agents.app` to the Applications folder and double-click it to open the window. `brew install --cask 0furkancolak/tap/belfry-agents` installs the same app and also puts the command `belfry-agents` on your `PATH`. The app runs on Apple Silicon and Intel, and is signed and approved by Apple.
- **Linux.** The packaged program needs `libxkbcommon-x11-0` (the name on Debian and Ubuntu), and the window also needs `libvulkan1 mesa-vulkan-drivers` and a font. To add the program from the `.tar.gz` to the application menu, in the unpacked folder:

  ```sh
  install -Dm755 belfry-agents ~/.local/bin/belfry-agents
  install -Dm644 belfry-agents.desktop ~/.local/share/applications/belfry-agents.desktop
  install -Dm644 belfry-agents.svg ~/.local/share/icons/hicolor/scalable/apps/belfry-agents.svg
  ```

  `~/.local/bin` has to be on the `PATH` of your session.
- **Windows (x86_64).** Install with the `-setup.exe` or with Scoop. `belfry-agents --gui` opens the window. The package is not signed, so Windows warns when a copy that was downloaded by hand is opened for the first time.

`packaging/package.sh` creates the package.

## Running it

```sh
belfry-agents                # live terminal screen, q quits
belfry-agents --once         # prints the table once
belfry-agents --by-folder    # prints one line for each folder
belfry-agents --json         # prints JSON for other programs
belfry-agents --csv          # prints CSV for spreadsheets
belfry-agents --usage        # prints the tokens of the last 7 days
belfry-agents --gui          # opens the window
```

The window is built with the `gui` feature, which is off by default. On Debian and Ubuntu it needs these packages: `libvulkan1 mesa-vulkan-drivers libfontconfig1-dev libxkbcommon-x11-dev libwayland-dev`.

Sample output (paths and numbers are invented):

```text
AGENT   PID   MEMORY    CPU  RUNNING    INPUT   CACHED   OUTPUT  SUBAGENTS  STATUS    LAST ACTIVITY  SESSION    FOLDER
claude  372  612 MiB  12.3%   2h 05m   102.1k     1.2M    57.6k     138.2k  working          4s ago  exact      ~/projects/site
claude  990  301 MiB   0.0%   3d 04h  unknown  unknown  unknown    unknown  unknown         unknown  unknown    ~/projects/api
codex   981  148 MiB   0.4%  16m 40s    2.0k?    3.0k?     654?    unknown  waiting?    1m 10s ago?  by folder  ~/projects/api

Total 1.0 GiB of 16.0 GiB (6.5%)
```

| Option | Meaning |
| --- | --- |
| `--once` | Prints the table once and exits. Chosen by itself when the output is not a terminal. |
| `--by-folder` | Adds up the agents that run in the same folder and prints them once. The column `KNOWN` says how many agents the token sum includes. |
| `--json` | Prints the agents and the folder sums once as JSON. Unknown values are `null`. |
| `--csv` | Prints the agents once as CSV. Unknown values stay empty. |
| `--usage` | Prints the tokens of the last 7 days day by day, closed sessions included. |
| `--gui` | Opens the window. |
| `--interval <SECONDS>` | How often the live screen and the window refresh, 1 to 3600. Default 2. |
| `--warn-percent <N>` | Warns when all agents together reach N percent of the physical memory, 1 to 100. Default 50. |

Values can also be written as `--interval=3`. The exit code is 0 for success, 1 for a failure and 2 for a wrong argument.

**Live screen.** Columns that do not fit into a narrow terminal are hidden, and the last line says how many. Numbers are never shown in part. Long folder names are shortened with `…`. If the terminal is closed, the program ends too. The selection stays with the same process when the order changes, and moves to a neighbouring row when the process ends.

| Key | On the live screen |
| --- | --- |
| Up and Down, or `k` and `j` | Selects a row |
| Right and Left, or `s` and `S` | Changes the column to sort by |
| `r` | Reverses the order |
| `/` | Searches. `Enter` keeps the search, `Esc` clears it. |
| `f` | Shows only one state: waiting, working, idle, unknown, all |
| `q`, `Esc` or `Ctrl+C` | Quits |

**Window.** The search is at the top, and the filters below it: the states with their number of agents, the programs, and the time range of the activity. The row below the filters shows the totals of all agents: memory (the mark on the bar is the warning threshold), CPU, new tokens per minute, all tokens and, if you entered prices, the estimated amount.

- **List:** Each row is an agent: project folder, program, state, activity, tokens, memory, CPU and running time. A click on a column heading sorts by it. On the activity line, grey blocks are the times it worked, the yellow block is the time it may be waiting for you, and the blue bars are new tokens. The bars have the same scale in all rows.
- **Details:** The state of the selected agent, charts for CPU and memory, its tokens, its models and the buttons for its folder are at the right. The button in the toolbar or `Enter` hides and shows the panel.
- **Last 7 days:** New tokens day by day, below the list. The grey part is the share of Codex.
- **Menu:** The button with three dots at the top right has commands such as saving CSV, grouping, the small window and the colours. On macOS the File and View menus of the menu bar have the same commands.

In a narrow window the details move below the list, and in one that is narrow and low they take its place. As space gets scarce, some columns, the totals and the 7 day summary are hidden. Hidden filters are still available in the menu and with keys. The colours follow the light or dark theme of the system and can also be chosen in the menu. That choice is not saved.

![The Belfry Agents window in dark colours, with invented data](ekran-koyu.png)

**Small window.** `M` opens a small window with the number of working and waiting agents, the names of those that wait, and the memory. It stays open when the large window is closed and can open it again. On macOS it opens above other windows. On Linux it only stays above the large window of the program itself. On Windows this behaviour is untried.

| Key | In the window |
| --- | --- |
| Up and Down, or `K` and `J` | Selects a row |
| `Enter` or `Cmd+I` | Shows and hides the details |
| Left, Right | Changes the order: state, memory, CPU, running time, last activity, folder |
| `R` | Reverses the order |
| `F`, `A`, `D` | Filters by state, by program, by the selected folder (`Cmd+P` also works for `A`, `Cmd+D` for `D`) |
| `Esc` | Removes all filters |
| `Z` or `Cmd+R` | Changes the time range: 30 minutes, 2, 8 and 24 hours |
| `G` or `Cmd+G` | Groups by folder |
| `C`, `O` or `Shift+Cmd+C`, `Shift+Cmd+R` | Copies the path of the selected folder, shows the folder in the file manager (Finder on macOS) |
| `E` or `Cmd+E` | Saves the visible agents as CSV |
| `M` or `Shift+Cmd+M` | Opens and closes the small window |
| `T` or `Cmd+T` | Changes the colours: system, light, dark |
| `/` or `Cmd+F` | Goes to the search. `Enter` returns to the list, `Esc` clears the search. Selecting, copying, cutting and pasting work. |
| `Tab`, `Enter` | Moves between the buttons, presses one |
| `Cmd+W` | Closes the active window. The program ends with its last window. |
| `Cmd+Q` | Quits |

On Linux and Windows it is `Ctrl` instead of `Cmd`.

## Settings

The settings file is optional, and the program only reads it: `$XDG_CONFIG_HOME/belfry-agents/settings.json`, otherwise `~/.config/belfry-agents/settings.json` (on macOS too, on Windows `%USERPROFILE%\.config\belfry-agents\settings.json`). Every field is optional. A misspelled field is not skipped in silence: the commands name the error and stop, and the window shows it at the top and opens without the settings.

```json
{
  "currency": "USD",
  "prices_per_million_tokens": {
    "model-name": { "input": 1.0, "cached": 0.1, "output": 5.0 }
  },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

- **Prices.** The program has no built-in prices, and the numbers in the example are invented. The name can be the full name of a model or its beginning, and the longest match is used. If a model that was used has no price, a `+` stands beside the amount, which means that the real amount is higher.
- **Alerts.** The memory alert of `--warn-percent` is always on. `idle_minutes` warns about sessions that stay silent for long, `session_tokens` about those that reach this many tokens. Alerts appear in the first line of the live screen and in the window. With `notifications` the window sends one system notification for each new alert.

## How it works

**Processes.** The list of processes is read with `sysinfo`. Programs that were started as `claude` or `codex` are listed, and their versions that run with `node`. Shell wrappers and launchers get no row of their own and are added to the row of the agent that they started. On Windows the ending `.exe` is not part of the name, and the Claude desktop application, which has the same name (`claude.exe`), is recognised by the folder it is installed in and left out. A command line can contain the text of a prompt, so arguments are used only to recognise the program and are never shown.

**Memory and CPU.** Each row includes all child processes. For the CPU, 100 percent is one whole core. If an agent runs inside another agent, both have a row, but each process counts once in the total.

**Tokens.** `INPUT` is input that did not come from the cache (including what was written to it), `CACHED` is input read from the cache, and `OUTPUT` is the output.
- Claude Code: `$CLAUDE_CONFIG_DIR/projects/*/*.jsonl` (default `~/.claude`). The same answer is repeated on several lines, so it is counted once by the ID of the message.
- Claude subagents: the files below `<session>/subagents/`. Their share is shown in the column `SUBAGENTS` and is part of the total of the session. An answer that appears in several files counts once.
- Codex: `$CODEX_HOME/sessions` (default `~/.codex`). The last cumulative total in the file is taken.

Files are read step by step: each refresh looks only at the lines that were added. If a file gets shorter, is replaced or is written again, it is read from the beginning. Unknown lines and lines longer than 16 MiB are skipped.

**Interfaces.** The terminal screen, the plain output, JSON and the window use the same measurement. On the live screen and in the window it runs in a thread of its own, so the interface does not freeze while large files are read. The window keeps at most 600 measurements for each process and forgets processes that ended.

**State.** Working and waiting are guesses, made from the times and types of the lines in the session file. The text of messages is not looked at.
- `working`: The last answer is not finished, and a line was written in the last minute or the CPU is at 10 percent or more.
- `waiting`: The last answer is finished, or nothing has happened for a while. The agent may be waiting for you or for a permission.
- `idle`: No line was written for 15 minutes, and nothing suggests that it works.
- `unknown`: The session is not known.

On the time line, gaps of up to 5 minutes during an answer count as work.

**Token rate, models and days.** New tokens are the sum of the input that did not come from the cache and the output. The rate per minute is the average of the last 5 minutes. The name of the model is read from the session file. The 7 day summary is calculated from all session files that changed in the last 7 days, by the local calendar day, and the window refreshes it once a minute. The program keeps no file of its own for this.

**Double click.** If the program runs from inside a macOS application bundle (`.app/Contents/MacOS/`) without an option for the output, it opens the window instead of the terminal screen.

**Matching processes and sessions.** The column `SESSION` says how certain the match is:
- `exact`: The process record of Claude Code itself (`~/.claude/sessions/<pid>.json`) names the session.
- `by folder`: There is no record. The folder has a single process, and this is the only session file that changed after the process started. That is a guess. Its values end in `?`, so that you can tell even when a narrow screen hides the column `SESSION`.
- `unknown`: There is no match or more than one candidate. Nothing is guessed, and tokens and last activity are `unknown` too.

## Limits

- **Tried on macOS** (macOS 27.3, Apple M4): all modes of the command line, the live screen and the window. The list of processes, the memory with child processes and the running time were compared with `ps`, the folders with `lsof`. Session files that are being written, damaged, unreadable or 280 MB large, 3000 files, and a limit of 256 open files were tried with invented data. Closing the terminal, signals, and ignoring SIGHUP as `nohup` does were tried. In the window, light and dark colours, a Retina display, small sizes, the menu bar, the `Cmd` shortcuts and the small window were tried. The program ended with its last window.
- **Untried on macOS:** a real Intel Mac (the Intel half of the package was only started with Rosetta), clicking and dragging with the mouse, system notifications, showing a folder in Finder, copying a path, saving the CSV file (the dialog was seen to open), full screen, and a change of the system theme while the program is open.
- **On Windows** the tests run with invented agents on a Windows Server 2022 machine of GitHub. The window was opened there without a graphics card and a picture of it was checked. Nobody has used the program there by hand. It is untried with real Claude Code or Codex, with notifications and together with the desktop application.
- On Windows the `cmd.exe` process that runs `claude.cmd` or `codex.cmd` from npm is not added to the memory of the agent. An agent that was started as administrator may be invisible to a belfry-agents that was not.
- On Windows a window that was started from a terminal closes together with that terminal.
- **It has not been tried with real Codex.** The reader for Codex follows the format in public descriptions and was tested with invented files. The part for Claude Code was tried with real processes.
- The format of the session files and of the process record is not documented. If it changes, values can become `unknown`, or be too low because of lines that are not recognised.
- `by folder` can be wrong: if the file of another session that closed shortly before in the same folder is the only candidate, that one is shown.
- Codex has no process record that could be used, so several Codex processes or active files in one folder give `unknown`. Subagents of Codex can write files of their own and cause this too.
- The share of Codex subagents cannot be separated, so `SUBAGENTS` is `unknown` for Codex. Compressed files of Codex (`.jsonl.zst`) are not counted.
- The state is a guess. An agent that waits for a permission appears as `working` for the first minute, and a long command that uses no CPU can appear as `waiting`. The state of Codex was tried only with invented files.
- The amount is an estimate. Input that is written to the cache is calculated at the price of input. Discounts and subscriptions are not considered.
- If old session files were deleted, their use is missing from the 7 day summary. With many files the first calculation takes time. If branched sessions of Codex carry the same use in two files, it can count twice.
- The terminal screen has no time line, amounts or models. These are in the window and in the output of `--csv` and `--json` (JSON has no amounts).
- System notifications, showing a folder in the file manager and the dialog for saving CSV are untried on Linux too, because the test environment had no desktop services. macOS accepts notifications only from an application bundle (`.app`), so they may not appear in a program that was installed with `cargo`. If the file dialog cannot open, the program suggests the option `--csv`.
- In the search field the cursor cannot move word by word, and there is no undo.
- The history of CPU and memory in the window builds up while the program is open and is not saved.
- The earlier look of the window was tried on Linux with X11 (Xvfb). The present look, and the message when no display can be reached, have not been run on Linux yet. The tests of that message run in CI. Wayland and a real graphics card are untried.
- Token counts belong to the whole session file. In a session that was resumed, use from before the start of the process is visible too.
- `CLAUDE_CONFIG_DIR` and `CODEX_HOME` are read from the environment of this program and not from that of the observed process. A program that was opened with a double click does not see the values in your shell settings and looks in the default folders.
- Memory is the sum of the RSS values of the processes. Shared pages can count more than once.
- That a file was written again is recognised by its size, its time of change, its first 4 KiB and the last 4 KiB that were read. A file that grows while only its middle changes goes unnoticed.
- Agents that were started under another name, for example through a symbolic link, are not listed.
- The folder of processes of other users may be unreadable. It then appears as `unknown`.
- If the program is ended with `kill -9`, the terminal is not restored. The command `reset` repairs it.

## Icons

The icons of the window come from the [Lucide](https://lucide.dev) project (ISC, some of them MIT). The text of the licence is in `assets/icons/LICENSE`.
