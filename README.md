# yes

A Rust implementation of the Unix `yes` command for Windows.

Repeatedly outputs a string (default: `y`) until killed. Useful for piping into commands that require confirmation.

## Installation

Download `yes.exe` from the [latest release](https://github.com/danieljose/yes/releases/latest) and place it in a directory in your `PATH`.

## Usage

```
yes [STRING]...
```

### Examples

```bash
# Output "y" repeatedly
yes

# Output a custom string
yes hello

# Output multiple words joined with spaces
yes hello world

# Pipe into a command that asks for confirmation
yes | some-command
```

### Options

| Option      | Description                        |
|-------------|------------------------------------|
| `--help`    | Display help and exit              |
| `--version` | Output version information and exit|

## Building from source

```bash
cargo build --release
```

The binary will be at `target/release/yes.exe`.

## License

MIT

---

*Live-coded with [Claude Code](https://claude.ai/claude-code)*
