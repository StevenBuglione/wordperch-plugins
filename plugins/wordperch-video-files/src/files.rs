use std::cmp::Ordering;

use wordperch_plugin::folders::{self, Problem};
use wordperch_plugin::records::{self, Change, Entry, Position};
use wordperch_plugin::sha256;

use crate::beside::{ABOUT, PICTURES, Side};
use crate::look::Stopped;

pub(crate) const FILES: &str = "files";
pub(crate) const GONE: &str = "gone";
const ENDINGS: [&str; 5] = ["mp4", "m4v", "mov", "webm", "mkv"];
const MOST_FILES: usize = 10_000;
const MOST_BESIDE: usize = 50_000;
const MOST_GONE: usize = 2_000;
const PAGE: u32 = 500;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct File {
    pub(crate) id: String,
    pub(crate) folder: String,
    pub(crate) path: String,
    pub(crate) stamp: String,
}

pub(crate) fn digest(text: &str) -> String {
    sha256::hex(text.as_bytes()).chars().take(32).collect()
}

fn same_file(stamp: &str) -> &str {
    stamp.split_once('/').map_or(stamp, |(same, _)| same)
}

impl File {
    pub(crate) fn read(entry: Entry) -> Option<Self> {
        let (folder, path) = entry.order.split_once('/')?;
        Some(Self {
            folder: folder.to_owned(),
            path: path.to_owned(),
            stamp: entry.value,
            id: entry.id,
        })
    }

    fn entry(&self) -> Entry {
        Entry {
            id: self.id.clone(),
            order: format!("{}/{}", self.folder, self.path),
            words: String::new(),
            value: self.stamp.clone(),
        }
    }

    fn when_gone(&self) -> Entry {
        Entry {
            order: format!("{}/{}/{}", self.folder, same_file(&self.stamp), self.id),
            ..self.entry()
        }
    }
}

#[derive(Debug)]
pub(crate) struct Pages {
    list: &'static str,
    prefix: String,
    after: Option<Position>,
    page: std::vec::IntoIter<Entry>,
    ended: bool,
}

pub(crate) fn every(list: &'static str, prefix: &str) -> Pages {
    Pages {
        list,
        prefix: prefix.to_owned(),
        after: None,
        page: Vec::new().into_iter(),
        ended: false,
    }
}

impl Iterator for Pages {
    type Item = Entry;

    fn next(&mut self) -> Option<Entry> {
        if self.page.len() == 0 && !self.ended {
            let page = records::page(self.list, &self.prefix, self.after.as_ref(), PAGE);
            self.ended = page.len() < usize::try_from(PAGE).unwrap_or(usize::MAX);
            self.after = page.last().map(Entry::position);
            self.page = page.into_iter();
        }
        self.page.next()
    }
}

pub(crate) fn write(changes: &[Change]) -> Result<(), String> {
    changes.chunks(records::MOST_CHANGES).try_for_each(records::write)
}

fn hidden(path: &str) -> bool {
    path.split('/').any(|part| part.starts_with('.'))
}

type Walked = (Vec<(String, String)>, Vec<Side>);

fn is_video(path: &str) -> bool {
    let ending = path.rsplit_once('.').map_or("", |(_, ending)| ending);
    ENDINGS.iter().any(|known| ending.eq_ignore_ascii_case(known))
}

fn walked(folder: &str) -> Result<Walked, Stopped> {
    let endings = [ENDINGS.as_slice(), PICTURES.as_slice(), &[ABOUT]].concat();
    let mut walk = folders::walk(folder, &endings)?;
    let (mut found, mut beside) = (Vec::new(), Vec::new());
    loop {
        let page = walk.next_files()?;
        if page.is_empty() {
            return Ok((found, beside));
        }
        for file in page.into_iter().filter(|file| !hidden(&file.path)) {
            if is_video(&file.path) {
                found.push((file.path, file.stamp));
            } else if beside.len() < MOST_BESIDE {
                beside.push(Side {
                    path: file.path,
                    stamp: file.stamp,
                });
            }
        }
        if found.len() > MOST_FILES {
            return Err(Stopped::Folder(Problem::TooLarge));
        }
    }
}

fn known_before(folder: &str, stamp: &str, lost: &mut Vec<File>) -> Option<String> {
    if let Some(at) = lost.iter().position(|file| same_file(&file.stamp) == same_file(stamp)) {
        return Some(lost.swap_remove(at).id);
    }
    let prefix = format!("{folder}/{}/", same_file(stamp));
    records::page(GONE, &prefix, None, 1).pop().map(|entry| entry.id)
}

#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) files: Vec<File>,
    pub(crate) beside: Vec<Side>,
    pub(crate) differs: bool,
}

pub(crate) fn update(folder: &str) -> Result<Found, Stopped> {
    let prefix = format!("{folder}/");
    let before: Vec<File> = every(FILES, &prefix).filter_map(File::read).collect();
    let (found, beside) = walked(folder)?;
    if found.is_empty() && !before.is_empty() {
        return Err(Stopped::Folder(Problem::Empty));
    }
    let (mut now, mut new, mut lost) = (Vec::with_capacity(found.len()), Vec::new(), Vec::new());
    let (mut found, mut before) = (found.into_iter().peekable(), before.into_iter().peekable());
    let mut changes = Vec::new();
    loop {
        let order = match (found.peek(), before.peek()) {
            (None, None) => break,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some((path, _)), Some(file)) => path.cmp(&file.path),
        };
        let one = found.next_if(|_| order.is_le());
        let kept = before.next_if(|_| order.is_ge());
        match (one, kept) {
            (Some((_, stamp)), Some(kept)) if stamp == kept.stamp => now.push(kept),
            (Some((_, stamp)), Some(kept)) => {
                let kept = File { stamp, ..kept };
                changes.push(records::put(FILES, kept.entry()));
                now.push(kept);
            }
            (Some(one), None) => new.push(one),
            (None, Some(gone)) => lost.push(gone),
            (None, None) => break,
        }
    }
    let differs = !changes.is_empty() || !new.is_empty() || !lost.is_empty();
    let mut fresh = Vec::new();
    for (path, stamp) in new {
        let back = known_before(folder, &stamp, &mut lost);
        changes.extend(back.iter().map(|id| records::delete(GONE, id)));
        let id = back.unwrap_or_else(|| digest(&format!("{folder}\0{path}\0{stamp}")));
        let file = File {
            id,
            folder: folder.to_owned(),
            path,
            stamp,
        };
        fresh.push(records::put(FILES, file.entry()));
        now.push(file);
    }
    for file in &lost {
        changes.extend([records::delete(FILES, &file.id), records::put(GONE, file.when_gone())]);
    }
    changes.extend(fresh);
    write(&changes)?;
    let past: Vec<Change> = every(GONE, &prefix)
        .skip(MOST_GONE)
        .map(|entry| records::delete(GONE, &entry.id))
        .collect();
    write(&past)?;
    now.sort_unstable_by(|one, other| one.path.cmp(&other.path));
    Ok(Found {
        files: now,
        beside,
        differs,
    })
}

pub(crate) fn with(ids: &[String]) -> Vec<File> {
    let found = ids.chunks(records::MOST_IDS).flat_map(|ids| records::get(FILES, ids));
    found.filter_map(File::read).collect()
}
