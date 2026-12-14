use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::api::GifItem;

const SAVED_LIMIT: usize = 120;
const HISTORY_LIMIT: usize = 120;
static PREFS_LOCK: Mutex<()> = Mutex::new(());

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Preferences {
    pub saved: Vec<GifItem>,
    // Media identifiers only. Drafts and conversation identifiers stay out of this file.
    recent: Vec<String>,
    topics: HashMap<String, u32>,
}

impl Preferences {
    pub fn preferred_topic(&self) -> Option<&str> {
        self.topics
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
            .map(|(topic, _)| topic.as_str())
    }

    fn rank(&self, gif: &GifItem) -> (bool, usize) {
        (
            self.saved.iter().any(|saved| saved.url == gif.url),
            self.recent.iter().filter(|url| **url == gif.url).count(),
        )
    }
}

pub(super) fn mix(
    preferences: &Preferences,
    mut sources: Vec<Vec<GifItem>>,
    limit: usize,
) -> Vec<GifItem> {
    for source in &mut sources {
        source.sort_by_cached_key(|gif| std::cmp::Reverse(preferences.rank(gif)));
    }
    let mut sources: Vec<_> = sources.into_iter().map(Vec::into_iter).collect();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    while out.len() < limit {
        let before = out.len();
        for source in &mut sources {
            if let Some(gif) =
                source.find(|gif| !gif.url.is_empty() && seen.insert(gif.url.clone()))
            {
                out.push(gif);
            }
            if out.len() == limit {
                break;
            }
        }
        if out.len() == before {
            break;
        }
    }
    out
}

fn path_for(uid: &str) -> io::Result<PathBuf> {
    if uid.is_empty() || !uid.bytes().all(|b| b.is_ascii_digit()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid account ID",
        ));
    }
    Ok(crate::system::window_state::shell_data_dir()
        .join("memes")
        .join(format!("{uid}.json")))
}

fn read(path: &Path) -> io::Result<Preferences> {
    match std::fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(err) => Err(err),
    }
}

pub(super) async fn load(uid: String) -> Preferences {
    tokio::task::spawn_blocking(move || path_for(&uid).and_then(|path| read(&path)))
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default()
}

async fn update(
    uid: String,
    edit: impl FnOnce(&mut Preferences) + Send + 'static,
) -> Result<Preferences, String> {
    tokio::task::spawn_blocking(move || -> io::Result<Preferences> {
        let path = path_for(&uid)?;
        let _guard = PREFS_LOCK
            .lock()
            .map_err(|_| io::Error::other("Meme preferences lock poisoned"))?;
        let mut prefs = read(&path)?;
        edit(&mut prefs);
        std::fs::create_dir_all(path.parent().expect("preferences have a parent"))?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(&prefs)?)?;
        std::fs::rename(tmp, path)?;
        Ok(prefs)
    })
    .await
    .map_err(|err| err.to_string())?
    .map_err(|err| err.to_string())
}

pub(super) async fn set_saved(
    uid: String,
    gif: GifItem,
    save: bool,
) -> Result<Preferences, String> {
    update(uid, move |prefs| {
        prefs.saved.retain(|item| item.url != gif.url);
        if save {
            prefs.saved.insert(0, gif);
            prefs.saved.truncate(SAVED_LIMIT);
        }
    })
    .await
}

pub(super) async fn note_sent(uid: String, url: String, topic: Option<&'static str>) {
    let _ = update(uid, move |prefs| {
        prefs.recent.insert(0, url);
        prefs.recent.truncate(HISTORY_LIMIT);
        if let Some(topic) = topic {
            let count = prefs.topics.entry(topic.into()).or_default();
            *count = count.saturating_add(1);
        }
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gif(url: &str) -> GifItem {
        GifItem {
            url: url.into(),
            ..GifItem::default()
        }
    }

    #[test]
    fn mixes_sources_without_duplicates_and_promotes_saved_items() {
        let prefs = Preferences {
            saved: vec![gif("saved")],
            ..Preferences::default()
        };
        let mixed = mix(
            &prefs,
            vec![
                vec![gif("cat"), gif("saved")],
                vec![gif("saved"), gif("dramatic"), gif("cat")],
            ],
            3,
        );
        assert_eq!(
            mixed.into_iter().map(|item| item.url).collect::<Vec<_>>(),
            ["saved", "dramatic", "cat"]
        );
    }
}
