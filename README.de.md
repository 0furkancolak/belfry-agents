<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Belfry Agents Logo">

<h1>Belfry Agents</h1>

Zeigt, welche Sitzungen von Claude Code und Codex arbeiten, welche vielleicht auf Sie warten und was sie verbrauchen.

[Website](https://belfry-agents.nafru.com/en/) | [Download](https://github.com/0furkancolak/belfry-agents/releases/latest) | [Unterstützen](https://github.com/sponsors/nafrucom)

[English](README.md) | [Türkçe](README.tr.md) | Deutsch

[![Version](https://img.shields.io/github/v/release/0furkancolak/belfry-agents)](https://github.com/0furkancolak/belfry-agents/releases/latest)
[![CI](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/belfry-agents/actions/workflows/ci.yml)
[![Lizenz: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Das Fenster von Belfry Agents: eine Liste mit elf Agenten samt Zustand, Aktivität, Tokens, Speicher und CPU, darunter der Verbrauch der letzten 7 Tage, rechts die Details des ausgewählten Agenten. Die Daten sind erfunden.">
</picture>

## Wobei es hilft

Ein Agent schreibt Tests, ein anderer sucht einen Fehler, und dann vergessen Sie beide. Der eine wartet seit zwanzig Minuten auf Ihre Freigabe, der andere ist seit drei Tagen offen und belegt Speicher. Wie viele Tokens in welches Projekt geflossen sind, geht irgendwo zwischen den Fenstern verloren.

Belfry Agents listet alle Prozesse von Claude Code und Codex auf Ihrem Rechner auf, mit Zustand, letzter Aktivität, Speicher, CPU und Tokens. Es liest nur. Nachrichtentexte werden weder gezeigt noch gespeichert, und keine Sitzung wird beendet.

## Funktionen

- **Zustand jedes Agenten.** Arbeitet, wartet, untätig oder unbekannt, geschätzt aus Dateizeiten und CPU-Last.
- **Aktivität auf einer Zeitachse.** Das Fenster zeigt, wann ein Agent gearbeitet und wann er vielleicht auf Sie gewartet hat.
- **Tokens je Sitzung.** Eingabe, Eingabe aus dem Cache und Ausgabe, der Anteil der Claude-Subagenten in einer eigenen Spalte.
- **Die letzten sieben Tage.** `--usage` gibt die Tokens Tag für Tag aus, auch von geschlossenen Sitzungen.
- **Geschätzte Kosten.** Mit Ihren eigenen Preisen wird ein Betrag berechnet. Eingebaute Preise gibt es nicht.
- **Nach Ordner.** Agenten, die im selben Projekt offen sind, passen in eine Zeile.
- **Warnungen.** Es warnt bei hohem Speicherverbrauch, auf Wunsch auch bei langer Stille und vielen Tokens.
- **Terminal, Fenster und Skripte.** Eine Live-Ansicht, ein Fenster mit kleinem Begleiter sowie Ausgabe als JSON und CSV.

## Installation

**macOS** (ab Version 13, Apple Silicon und Intel) mit [Homebrew](https://brew.sh). Der Befehl für das Terminal wird mit der App installiert:

```sh
brew install --cask 0furkancolak/tap/belfry-agents
```

**Windows** (x86_64) mit [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install belfry-agents
```

**Installationsdateien** finden Sie auf der [Seite der neuesten Version](https://github.com/0furkancolak/belfry-agents/releases/latest): `.dmg` für macOS, `setup.exe` für Windows und `.deb` für Debian und Ubuntu (x86_64). Dort liegen auch ein `.tar.gz` für andere Linux-Distributionen und `SHA256SUMS`. Das Mac-Paket ist signiert und von Apple freigegeben. Die Windows-Dateien sind nicht signiert, deshalb warnt Windows beim Öffnen einer selbst heruntergeladenen Kopie.

**Aus dem Quellcode** mit Rust 1.95 oder neuer (das Fenster wurde mit 1.101 getestet):

```sh
git clone https://github.com/0furkancolak/belfry-agents
cd belfry-agents
cargo install --path . --locked                  # nur Terminal
cargo install --path . --locked --features gui   # mit Fenster
```

Unter Debian und Ubuntu braucht das Fenster zum Kompilieren `libfontconfig1-dev`, `libxkbcommon-x11-dev` und `libwayland-dev`.

## Schnellstart

```sh
belfry-agents                # Live-Ansicht im Terminal, q beendet sie
belfry-agents --gui          # Fenster öffnen
belfry-agents --by-folder    # eine Zeile je Ordner
belfry-agents --usage        # Tokens der letzten 7 Tage
belfry-agents --json         # für andere Programme, --csv für Tabellen
```

Die nützlichsten Tasten im Fenster:

| Taste | Wirkung |
| --- | --- |
| Auf, Ab, `Enter` | Agenten auswählen, Details ein- und ausblenden |
| `/` oder `Cmd+F` | Nach Ordner oder Prozess-ID suchen |
| `F`, `A` | Nach Zustand, nach Programm filtern |
| `Z` | Zeitraum ändern: 30 Minuten, 2, 8 oder 24 Stunden |
| `G` | Nach Ordner gruppieren |
| `M` | Kleines Fenster öffnen |

Unter Linux und Windows gilt `Ctrl` statt `Cmd`. Preise und Warnungen stehen in der optionalen Datei `~/.config/belfry-agents/settings.json`. Die Zahlen hier sind erfunden:

```json
{
  "currency": "USD",
  "prices_per_million_tokens": {
    "model-name": { "input": 1.0, "cached": 0.1, "output": 5.0 }
  },
  "alerts": { "idle_minutes": 30, "session_tokens": 5000000, "notifications": true }
}
```

## Grenzen

- Der Zustand ist eine Schätzung. Ein Agent, der auf eine Erlaubnis wartet, erscheint in der ersten Minute als `working`, ein langer Befehl ohne CPU-Last möglicherweise als `waiting`.
- Mit echten Codex-Sitzungen wurde es nicht getestet. Dieser Teil entstand nach öffentlichen Beschreibungen und wurde mit erfundenen Dateien geprüft.
- Das Format der Sitzungsdateien ist nicht dokumentiert und kann sich ändern. Unbekanntes erscheint als `unknown`, und ein Wert mit `?` am Ende gehört zu einer Sitzung, die anhand ihres Ordners erraten wurde.
- Die Kosten sind eine Schätzung. Rabatte und Abonnements bleiben unberücksichtigt.
- Unter Windows laufen die Tests mit erfundenen Agenten auf einem Windows Server 2022 von GitHub. Von Hand oder mit echten Sitzungen hat es dort noch niemand benutzt.
- Das heutige Fenster lief noch nicht unter Linux.
- Unter macOS wurde es auf einem Apple M4 mit macOS 27.3 getestet. Der Intel-Teil des Mac-Pakets wurde nur mit Rosetta gestartet, nie auf einem echten Intel-Mac benutzt. Mausklicks, Benachrichtigungen und das Speichern einer CSV-Datei aus dem Fenster sind ungetestet.

Die [vollständige Liste](docs/usage.md#limits) steht in der englischen Referenz. Dies ist ein unabhängiges Projekt ohne Verbindung zu Anthropic oder OpenAI. Claude ist ein Produkt von Anthropic, Codex ein Produkt von OpenAI.

## Dokumentation

- [Vollständige Referenz](docs/usage.md) (auf Englisch): alle Optionen und Tasten, Funktionsweise, Tests und sämtliche Grenzen
- [Änderungen](CHANGELOG.md)
- `belfry-agents --help` zeigt die Optionen im Terminal (auf Englisch)

## Mitwirken

Fehler und Ideen können Sie als [Issue](https://github.com/0furkancolak/belfry-agents/issues) melden. Vor einem Pull Request führt `cargo test --locked` die Tests aus. Die Tests des Fensters brauchen zusätzlich `--features gui`. Sicherheitsprobleme melden Sie bitte vertraulich, wie in [SECURITY.md](SECURITY.md) beschrieben. Für alles andere gibt es die [Kontaktseite von Nafru](https://nafru.com/de/kontakt).

## Unterstützung

Wenn Belfry Agents Ihnen Zeit spart, können Sie die Entwicklung über [GitHub Sponsors](https://github.com/sponsors/nafrucom) unterstützen. Alle Funktionen bleiben in jedem Fall kostenlos.

## Lizenz

[Apache-2.0](LICENSE). Die Lizenzen der Software von Dritten stehen in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Entwickelt von [Nafru](https://nafru.com/de).
