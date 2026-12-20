use anyhow::Result;
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Deserialize)]
pub struct ProjectManifest {
    pub name: String,
    #[serde(default)]
    pub tree: serde_json::Value,
}

pub struct SyncWatcher {
    pub project_path: PathBuf,
    _watcher: RecommendedWatcher,
    pub events: Receiver<PathBuf>,
}

impl SyncWatcher {
    pub fn start(project_json: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(project_json)?;
        let _manifest: ProjectManifest = serde_json::from_str(&raw)?;

        let (tx, rx) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(ev) = res {
                if let Some(p) = ev.paths.first() {
                    let _ = tx.send(p.clone());
                }
            }
        })?;

        let watch_root = project_json.parent().unwrap_or_else(|| Path::new("."));
        watcher.watch(watch_root, RecursiveMode::Recursive)?;

        Ok(Self {
            project_path: project_json.to_path_buf(),
            _watcher: watcher,
            events: rx,
        })
    }
}
