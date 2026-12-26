use wordperch_plugin::folders::{self, Folder, FolderFailure, Problem, Progress};
use wordperch_plugin::{records, storage};

use crate::beside::Side;
use crate::files::{self, FILES, GONE};
use crate::items::{self, ITEMS};

const FOLDER: &str = "folder/";
const NOT_ARRANGED: &str = "new";

#[derive(Debug)]
pub(crate) enum Stopped {
    Folder(Problem),
    Everything(String),
}

impl From<String> for Stopped {
    fn from(reason: String) -> Self {
        Self::Everything(reason)
    }
}

impl From<FolderFailure> for Stopped {
    fn from(failure: FolderFailure) -> Self {
        Self::Folder(match failure {
            FolderFailure::TooLarge => Problem::TooLarge,
            FolderFailure::ReaderUnavailable => Problem::ReaderUnavailable,
            FolderFailure::Unavailable
            | FolderFailure::NotFound
            | FolderFailure::Changed
            | FolderFailure::Refused(_) => Problem::Unavailable,
        })
    }
}

fn forget(folder: &str) -> Result<(), String> {
    let prefix = format!("{folder}/");
    records::write(&[FILES, GONE, ITEMS].map(|list| records::clear(list, &prefix)))?;
    storage::delete(&format!("{FOLDER}{folder}"));
    Ok(())
}

fn ready(files: usize) -> u32 {
    u32::try_from(files).unwrap_or(u32::MAX)
}

fn around(beside: &[Side]) -> String {
    let mut lines: Vec<String> = beside
        .iter()
        .map(|side| format!("{}\0{}", side.path, side.stamp))
        .collect();
    lines.sort_unstable();
    files::digest(&lines.join("\n"))
}

fn one(folder: &str) -> Result<u32, Stopped> {
    let key = format!("{FOLDER}{folder}");
    let kept = storage::get(&key);
    let found = files::update(folder)?;
    let count = ready(found.files.len());
    let now = format!("{count} {}", around(&found.beside));
    if found.differs || kept.is_none_or(|kept| kept != now) {
        storage::put(&key, NOT_ARRANGED)?;
        items::arrange(folder, &found.files, found.beside)?;
        storage::put(&key, &now)?;
    }
    Ok(count)
}

fn told(folder: &Folder) -> Result<(), String> {
    let before = storage::get(&format!("{FOLDER}{}", folder.id));
    let before = before
        .and_then(|kept| kept.split(' ').next()?.parse().ok())
        .unwrap_or_default();
    let (ready, problem, failed) = match one(&folder.id) {
        Ok(ready) => (ready, None, None),
        Err(Stopped::Folder(problem)) => (before, Some(problem), None),
        Err(Stopped::Everything(reason)) => (before, Some(Problem::TooLarge), Some(reason)),
    };
    let progress = Progress {
        ready,
        waiting: 0,
        unreadable: 0,
        problem,
    };
    folders::report(&folder.id, progress);
    failed.map_or(Ok(()), Err)
}

pub(crate) fn look() -> Result<(), String> {
    let chosen = folders::chosen();
    for key in storage::keys(FOLDER) {
        let id = key.strip_prefix(FOLDER).unwrap_or(&key);
        if !chosen.iter().any(|folder| folder.id == id) {
            forget(id)?;
        }
    }
    chosen.iter().try_for_each(told)
}
