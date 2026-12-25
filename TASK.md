# belfry-agents

Açık Claude ve Codex oturumlarını izler.

## Requirements

- A `ratatui` table of running Claude Code and Codex processes with PID, working folder, memory including child processes, CPU and running time, plus the total against physical memory with a warning threshold.
- Read token totals and last activity from local session files: `$CLAUDE_CONFIG_DIR/projects/*/*.jsonl` (default `~/.claude`) and `$CODEX_HOME/sessions` (default `~/.codex`). These formats are undocumented and change: skip unknown lines and show "unknown" rather than a guess.
- Read only, and never show or store message content. It does not stop sessions.
- Session files can be hundreds of megabytes: read them incrementally.
- A plain mode prints the table once. Test with small invented fixtures, never with real transcripts. Matching a process to a session file is not always possible; describe the limits in the README.
- An optional GPUI window behind the `gui` feature, which is off by default. It should look like a proper modern desktop application.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
