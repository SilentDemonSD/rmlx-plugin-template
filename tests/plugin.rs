//! Builds the plugin for `wasm32-wasip2`, loads it on the mock host and runs the checks the bot's own adapters pass.
//! Record a site's answers with `mock.fakes.answer(url, body)` before a call.

#![cfg(test)]

use std::path::Path;

use rmlx_plugin_mock::{Mock, build};
{%- if kind == "command" %}
use rmlx_plugin_mock::types::Invocation;
{%- elsif kind == "search" %}
use rmlx_plugin_mock::types::{Query, SearchKind};
{%- elsif kind == "compressor" %}
use rmlx_plugin_mock::types::ArchiveFormat;
{%- elsif kind == "resolver" or kind == "downloader" %}
use rmlx_plugin_mock::types::Source;
{%- endif %}

fn load() -> Mock {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wasm = build(&dir.join("Cargo.toml"), "{{crate_name}}").unwrap();
    Mock::load(&wasm, &std::fs::read_to_string(dir.join("plugin.toml")).unwrap()).unwrap()
}

#[tokio::test]
async fn passes_the_hosts_checks() {
    let mut mock = load();
{%- if kind == "command" %}
    let invocation = Invocation { command: "{{crate_name}}".into(), args: "hi".into(), user: 1, attachment: None };
    let reply = mock.invoke(&invocation, None).await.unwrap().unwrap();
    assert_eq!(reply.text, "<b>{{crate_name}}</b>: hi");
    mock.check_command(&invocation).await.unwrap();
{%- elsif kind == "resolver" %}
    mock.check_resolver(&Source::Url("https://example.com/file.bin".into())).await.unwrap();
{%- elsif kind == "uploader" %}
    std::fs::write(mock.fakes.task_folder.join("a.txt"), "hello").unwrap();
    mock.check_uploader(&["a.txt"], None).await.unwrap();
{%- elsif kind == "search" %}
    let query = Query { text: "ubuntu".into(), kind: SearchKind::Torrent, site: None, limit: 10 };
    mock.check_search(&query).await.unwrap();
{%- elsif kind == "extractor" %}
    std::fs::write(mock.fakes.task_folder.join("a.example"), "hello").unwrap();
    mock.check_extractor("a.example", None).await.unwrap();
{%- elsif kind == "compressor" %}
    std::fs::write(mock.fakes.task_folder.join("a.txt"), "hello").unwrap();
    mock.check_compressor(&["a.txt"], "a.txt", ArchiveFormat::Zip).await.unwrap();
{%- elsif kind == "downloader" %}
    mock.check_downloader(&Source::Url("https://example.com/file.bin".into())).await.unwrap();
{%- endif %}
}
