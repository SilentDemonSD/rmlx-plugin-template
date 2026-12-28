# {{project-name}}

{{description}}. An [RMLX](https://github.com/SilentDemonSD/RMLX) `{{kind}}` plugin: a WebAssembly component
(`wasm32-wasip2`) that runs in the bot's plugin host and reaches only what `plugin.toml` asks for and the owner approved.

Made from the template with:

```sh
cargo generate SilentDemonSD/rmlx-plugin-template
```

## Files

- `plugin.toml`: name, kind, `api` (`0.3`, the major.minor of `rmlx-plugin-api`), the permissions it asks for (`net:<host-glob>`, `run:<tool>`, `fs:task`,
  `fs:plugin-data`), its commands and settings.
- `src/lib.rs`: the plugin, one world's `Guest` and its export macro from `rmlx-plugin-api`.
- `tests/plugin.rs`: builds the plugin, loads it on `rmlx-plugin-mock` with recorded answers, and runs the checks the
  bot's own adapters pass.

## Building and releasing

```sh
just check     # fmt, clippy, the wasm build and the test
just dist      # dist/: <name>.wasm, <name>.plugin.toml, SHA256SUMS
just release   # tags v<version> and publishes those files with gh
```

Install it from the bot's `/plugins` → From GitHub with `owner/repo` or `owner/repo@v<version>`; a private repository
needs `PLUGIN_GITHUB_TOKEN`. A new plugin starts disabled until the owner approves its permissions.

The RMLX crates come from the private RMLX repository by git (`.cargo/config.toml` lets cargo use the local git
credential) until they are on crates.io. The workflows run once the repository is public; until then releases are
built by hand with `just release`.
