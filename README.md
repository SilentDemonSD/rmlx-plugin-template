<div align="center">

<img src="assets/rmlx-plugin-template.png" alt="RMLX Plugin Template: Generate. Build. Publish.">

### Start your own RMLX plugin

[![Status](https://img.shields.io/badge/Status-Coming_Soon-F4511E?style=for-the-badge&labelColor=140A06)](#status) [![Rust](https://img.shields.io/badge/Built_with-Rust-F4511E?style=for-the-badge&logo=rust&logoColor=white&labelColor=140A06)](https://www.rust-lang.org) [![WebAssembly](https://img.shields.io/badge/Runs_on-WebAssembly-F4511E?style=for-the-badge&logo=webassembly&logoColor=white&labelColor=140A06)](https://webassembly.org) [![License](https://img.shields.io/badge/License-MIT_or_Apache--2.0-F4511E?style=for-the-badge&labelColor=140A06)](#license) [![Telegram](https://img.shields.io/badge/Telegram-Community-F4511E?style=for-the-badge&logo=telegram&logoColor=white&labelColor=140A06)](https://t.me/WZML_X)

</div>

[RMLX](https://github.com/SilentDemonSD/RMLX) is a Telegram bot that mirrors and leeches files. This template makes a new plugin for it: starter code, a test, and workflows that check and release it.

A plugin is a WebAssembly component. The bot runs it in a sandbox, where it reaches only what you ask for and the bot's owner approves. It works in Telegram and in the web panel with no extra code.

## Generate

You need [Rust](https://rustup.rs), [just](https://just.systems) and [cargo-generate](https://cargo-generate.github.io/cargo-generate/). On Windows, use Git Bash.

```sh
cargo install cargo-generate just
cargo generate SilentDemonSD/rmlx-plugin-template
```

It asks for a name, a kind and a one-line description. The name must be 2 to 32 of `a-z`, `0-9` and `_`, starting with a letter.

| Kind | What the plugin does |
|:--|:--|
| `command` | Adds a command, with replies and buttons |
| `resolver` | Turns a link into something the bot can download |
| `uploader` | Sends a task's files to a host |
| `search` | Adds a search source |
| `extractor` | Unpacks an archive format |
| `compressor` | Makes an archive format |
| `downloader` | Downloads a source itself |

Working with a coding agent? It reads [`AGENTS.md`](AGENTS.md) (Claude Code through `CLAUDE.md`), and every generated project has its own `AGENTS.md` with the whole plugin API. [`llms.txt`](llms.txt) lists the pages worth reading.

## Files

| File | What it is |
|:--|:--|
| `plugin.toml` | What the bot reads: name, version, kind, permissions, commands and settings |
| `src/lib.rs` | Your code. A `command` starts as a small working example. The other kinds start as an outline to fill in |
| `tests/plugin.rs` | Builds the plugin and runs it on a mock host |
| `Cargo.toml` | The Rust package |
| `justfile` | The commands below |
| `.github/workflows/` | Checks pushes to `main` and pull requests, and publishes a release for every `v<version>` tag |

## Permissions

A plugin can do nothing outside the sandbox until you list it in `permissions` in `plugin.toml`. Ask for as little as you can: the owner sees the list before approving it.

| Permission | What it allows |
|:--|:--|
| `net:example.com` | Contact that website. `net:*.example.com` is its subdomains, and `net:*` is any public website |
| `run:<tool>` | Run that one tool, such as `run:ffmpeg` |
| `fs:task` | Read and write the task's files. Not for `command` or `search` |
| `fs:plugin-data` | Read and write the plugin's own folder |
| `ai` | Ask the bot's AI. Only for `command` |

A `resolver` also lists the link hosts it takes in `domains`. Links to other hosts never reach it.

## Build and test

```sh
just check   # format, lints, the wasm build and the test
just dist    # dist/: <name>.wasm, <name>.plugin.toml and SHA256SUMS
```

The test never contacts a real site. Record what a site would answer before you call the plugin:

```rust
mock.fakes.answer("https://example.com/", "hello");
```

## Run it in the bot

1. Run `just dist`. Put `plugin.toml` and `dist/<name>.wasm` in one folder and zip it.
2. In the bot, open `/plugins`, choose **Install**, then **Upload a .zip**, and send the zip.
3. As the owner, choose **Approve**, then send `/restart`.

## Publish

1. Set the same `version` in `plugin.toml` and `Cargo.toml`.
2. Add a licence of your choice. The generated project has none.
3. Push the project to GitHub, then push a tag such as `v0.1.0`. The release workflow does the rest. To release by hand instead, run `just release`, which needs the [GitHub CLI](https://cli.github.com).

Anyone can then install it from `/plugins` → **Install** → **From GitHub** with `owner/repo`, or `owner/repo@v0.1.0` for one version. For a private repository, the bot needs a token in `PLUGIN_GITHUB_TOKEN`.

For real plugins to learn from, see [rmlx-plugins](https://github.com/SilentDemonSD/rmlx-plugins).

## Status

> [!IMPORTANT]
> You can build and test plugins today: [`rmlx-plugin-api`](https://crates.io/crates/rmlx-plugin-api) (the SDK) and [`rmlx-plugin-template`](https://crates.io/crates/rmlx-plugin-template) (the test kit) are on crates.io. The RMLX bot itself isn't released yet. **Star** ⭐ [RMLX](https://github.com/SilentDemonSD/RMLX) to follow along.

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer. What you make with it is yours, under any licence.
