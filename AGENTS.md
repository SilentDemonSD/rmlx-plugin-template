# rmlx-plugin-template: guide for coding agents

A [cargo-generate](https://cargo-generate.github.io/cargo-generate/) template for [RMLX](https://github.com/SilentDemonSD/RMLX) plugins. RMLX is a Telegram bot that mirrors and leeches files. A plugin is a sandboxed WebAssembly component that adds one thing to it.

## You were asked to make a plugin

Don't copy or edit this repository. Generate a project, then follow the `AGENTS.md` inside it: it holds the whole API for the chosen kind, the rules, a complete example and the test guide.

1. Choose the kind.

   | The plugin should | `kind` |
   |:--|:--|
   | Answer a command such as `/weather` | `command` |
   | Make links from a website downloadable | `resolver` |
   | Send a task's files to a host | `uploader` |
   | Add a source to `/search` | `search` |
   | Unpack an archive format | `extractor` |
   | Make an archive format | `compressor` |
   | Download a source by itself. Rare: for a website's links, use `resolver` | `downloader` |

2. Generate it, without any question. It makes the folder `my_plugin` in the current folder:

   ```sh
   cargo generate SilentDemonSD/rmlx-plugin-template --name my_plugin --define kind=resolver --define description="Direct links from example.com" --silent
   ```

   - The name must be 2 to 32 of `a-z`, `0-9` and `_`, starting with a letter. It is the plugin's name everywhere.
   - The description is one line without `"` or `\`.
   - Add `--destination <folder>` for another parent folder, and `--vcs none` for no git repository.
   - From a local copy of this template: `cargo generate --path <template folder> --name …`.
   - It needs `cargo install cargo-generate just`.

3. Open `my_plugin/AGENTS.md` and go on from there.

> **Good to know:** the plugin crates `rmlx-plugin-api` (the SDK) and `rmlx-plugin-template` (the test kit) are on crates.io, so you can build and test a plugin today. The RMLX bot itself isn't released yet, so you can't run one in a bot yet. If cargo can't fetch the crates, stop and say so: don't write your own.

## You were asked to change the template

| File | What it is |
|:--|:--|
| `cargo-generate.toml` | The questions, the files left out (`ignore`) and the files copied as they are (`exclude`) |
| `src/lib.rs`, `tests/plugin.rs`, `plugin.toml`, `Cargo.toml` | The generated project, with one branch per kind |
| `README.md.liquid`, `AGENTS.md.liquid` | The generated project's `README.md` and `AGENTS.md`. They replace the files of this repository |
| `README.md`, `AGENTS.md`, `llms.txt` | About this repository. Not in a generated project |
| `CLAUDE.md` | One line that includes `AGENTS.md`. The same in a generated project |
| `justfile`, `.github/workflows/release.yml` | Copied as they are, so they hold no template tags |
| `.github/workflows/ci.yml.liquid` | Becomes the `ci.yml` of a generated project |
| `.github/workflows/template.yml` | Only for this repository: generates a plugin of every kind, then lints, builds and tests it |

- Tags are Liquid: `{{crate_name}}`, `{% if kind == "resolver" %}`. A new file that isn't for generated projects goes into `ignore`.
- A source file has one short `//!` paragraph at the top and no other comments.
- Facts in `AGENTS.md.liquid` come from the crates at the revision in `Cargo.toml`. When you change that revision, check them again.
- The three files under "A complete example" in `AGENTS.md.liquid` must pass `just check` when pasted into a generated project of that kind.

To check a change, generate all seven kinds into an empty folder outside this repository and run `just check` in each:

```sh
for kind in command resolver uploader search extractor compressor downloader; do
  cargo generate --path /path/to/rmlx-plugin-template --name "demo_$kind" --define kind=$kind --define description="Demo" --destination /path/to/empty --vcs none --silent
  (cd "/path/to/empty/demo_$kind" && just check) || break
done
grep -rnE '\{\{|\{%' /path/to/empty/demo_*/{AGENTS,README}.md
```

The `grep` must print nothing. Set `CARGO_TARGET_DIR` to one folder for all of them, so the crates build once.
