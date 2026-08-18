

# Claw Code Fork

This repository is a fork of Claw Code with local changes for simpler setup and usage.

I am Chirag Bisht. I am not the owner of Claude Code or Claw Code. The code in this repository is related to the original Claw Code project, plus the changes I made in this fork.

## Quickstart

Clone the repo:

```bash
git clone https://github.com/Chiragbisht/claude-code-python.git
cd claude-code-python
```

Create `.env` from the example:

```bash
cp .env.example .env
```

Put your key in `.env`:

```bash
ANTHROPIC_API_KEY=sk-ant-...
```

Run the CLI:

```bash
cargo run -p rusty-claude-cli --bin claw --manifest-path rust/Cargo.toml
```

## `pyclaude-code` Shortcut

To install the shortcut:

```bash
bash scripts/install-pyclaude-code.sh
```

Then run the CLI from anywhere:

```bash
pyclaude-code
```

You can also run one prompt directly:

```bash
pyclaude-code -p "who are you"
```

The installer creates `~/.local/bin/pyclaude-code`. If that directory is not on your `PATH`, add it first:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

## Notes

- The CLI reads `ANTHROPIC_API_KEY` from the root `.env`.
- The shortcut builds the Rust CLI once, then runs the compiled binary directly.
- The Python `src/` workspace is still in the repo for related tooling and inspection.

## Ownership / Affiliation Disclaimer

- This repository does **not** claim ownership of the original Claude Code source material.
- This repository is **not affiliated with, endorsed by, or maintained by Anthropic**.
