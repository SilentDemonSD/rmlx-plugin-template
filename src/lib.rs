{%- if kind == "command" -%}
//! An RMLX command plugin. `invoke`: answers the command, put your code here; `press`: answers a button; `reply`:
//! builds the text and buttons. A button's data is `<plugin>:<action>[:<args>]`, at most 64 bytes, and the bot sends
//! its press back here by that name.

use rmlx_plugin_api::command::{Guest, export_command};
use rmlx_plugin_api::markup::Text;
use rmlx_plugin_api::types::{Action, Button, ButtonPress, Error, Invocation, Reply, Response};

struct Plugin;
fn reply(text: &str) -> Reply {
    let again = Button::data("Again", "{{crate_name}}:again");
    Reply { text: Text::default().bold("{{crate_name}}").push(": ").push(text).into(), buttons: vec![vec![again]], file: None, photo: None }
}

impl Guest for Plugin {
    fn invoke(invocation: Invocation) -> Result<Reply, Error> {
        Ok(reply(&invocation.args))
    }

    fn press(_: ButtonPress) -> Result<Response, Error> {
        Ok(Response { toast: Some("Again".into()), alert: false, actions: vec![Action::Edit(reply("again"))] })
    }
}

export_command!(Plugin);
{%- elsif kind == "search" -%}
//! An RMLX search plugin. `kinds`: what it can search for; `search`: put your code here, fill `hits` from the site's
//! answer, at most `query.limit` of them.

use rmlx_plugin_api::search::{Guest, export_search};
use rmlx_plugin_api::types::{Error, Hit, Query, SearchKind};

struct Plugin;

impl Guest for Plugin {
    fn kinds() -> Vec<SearchKind> {
        vec![SearchKind::Torrent]
    }
    fn search(query: Query) -> Result<Vec<Hit>, Error> {
        let hits: Vec<Hit> = Vec::new();
        Ok(hits.into_iter().take(query.limit as usize).collect())
    }
}

export_search!(Plugin);
{%- else -%}
//! An RMLX {{kind}} plugin.
{%- if kind == "resolver" %} `accepts`: the priority it claims for a link, or none to decline; `resolve`: put your code
//! here, turn the link into files to download; `release`: cleans up after a failed download, with the handle `resolve`
//! gave;
{%- elsif kind == "uploader" %} `upload`: put your code here, send each of the task's files and return their links;
{%- elsif kind == "extractor" %} `handles`: the priority it claims for a file, or none to decline; `extract`: put your
//! code here, unpack the archive and return its files;
{%- elsif kind == "compressor" %} `formats`: the archive formats it makes; `compress`: put your code here, pack the
//! task's files and return the archive;
{%- elsif kind == "downloader" %} `accepts`: the priority it claims for a source, or none to decline; `download`: put
//! your code here, save the files in the task folder and return them;
{%- endif %}
//! `check_cancelled`: stops a cancelled task, call it between long steps.

use rmlx_plugin_api::task;
{%- if kind == "resolver" %}
use rmlx_plugin_api::resolver::{Guest, export_resolver};
use rmlx_plugin_api::types::{DirectFile, Error, ErrorKind, Resolution, Resolved, Source};
{%- elsif kind == "uploader" %}
use rmlx_plugin_api::types::{Error, ErrorKind, UploadJob, Uploaded};
use rmlx_plugin_api::uploader::{Guest, export_uploader};
{%- elsif kind == "extractor" %}
use rmlx_plugin_api::extractor::{Guest, export_extractor};
use rmlx_plugin_api::types::{Error, ErrorKind, ExtractJob, TaskFile};
{%- elsif kind == "compressor" %}
use rmlx_plugin_api::compressor::{Guest, export_compressor};
use rmlx_plugin_api::types::{ArchiveFormat, CompressJob, Error, ErrorKind, TaskFile};
{%- elsif kind == "downloader" %}
use rmlx_plugin_api::downloader::{Guest, export_downloader};
use rmlx_plugin_api::types::{Error, ErrorKind, Source, TaskFile};
{%- endif %}

struct Plugin;

fn check_cancelled() -> Result<(), Error> {
    if task::cancelled() {
        return Err(Error { kind: ErrorKind::Cancelled, key: "cancelled".into(), args: Vec::new(), detail: String::new() });
    }
    Ok(())
}

impl Guest for Plugin {
{%- if kind == "resolver" %}
    fn accepts(source: Source) -> Option<u8> {
        matches!(source, Source::Url(_)).then_some(1)
    }

    fn resolve(source: Source) -> Result<Resolution, Error> {
        task::progress(0, Some(1));
        check_cancelled()?;
        let Source::Url(url) = source else { return Err(Error::failed("plugin_failed", "not a link")) };
        task::progress(1, Some(1));
        let file = DirectFile { url, headers: Vec::new(), name: None, size: None, path: None };
        Ok(Resolution { resolved: Resolved::Direct(vec![file]), release: None })
    }

    fn release(_: String) {}
{%- elsif kind == "uploader" %}
    fn upload(job: UploadJob) -> Result<Uploaded, Error> {
        let total = job.files.iter().map(|f| f.size).sum();
        let mut done = 0;
        for file in &job.files {
            check_cancelled()?;
            done += file.size;
            task::progress(done, Some(total));
        }
        Ok(Uploaded { links: Vec::new(), path: None })
    }
{%- elsif kind == "extractor" %}
    fn handles(file: TaskFile) -> Option<u8> {
        file.path.ends_with(".example").then_some(1)
    }

    fn extract(job: ExtractJob) -> Result<Vec<TaskFile>, Error> {
        task::progress(0, Some(job.archive.size));
        check_cancelled()?;
        task::progress(job.archive.size, Some(job.archive.size));
        Ok(Vec::new())
    }
{%- elsif kind == "compressor" %}
    fn formats() -> Vec<ArchiveFormat> {
        vec![ArchiveFormat::Zip]
    }

    fn compress(job: CompressJob) -> Result<Vec<TaskFile>, Error> {
        let total = job.files.iter().map(|f| f.size).sum();
        task::progress(0, Some(total));
        check_cancelled()?;
        task::progress(total, Some(total));
        Ok(Vec::new())
    }
{%- elsif kind == "downloader" %}
    fn accepts(source: Source) -> Option<u8> {
        matches!(source, Source::Url(_)).then_some(1)
    }

    fn download(_: Source) -> Result<Vec<TaskFile>, Error> {
        task::progress(0, None);
        check_cancelled()?;
        Ok(Vec::new())
    }
{%- endif %}
}

export_{{kind}}!(Plugin);
{%- endif %}
