use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::names;

pub(crate) const PICTURES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];
pub(crate) const ABOUT: &str = "nfo";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Shows {
    Poster,
    Backdrop,
    Still,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Side {
    pub(crate) path: String,
    pub(crate) stamp: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Looks {
    pub(crate) pictures: Vec<(Shows, Side)>,
    pub(crate) about: Option<Side>,
}

#[derive(Debug, Default)]
pub(crate) struct Beside {
    pictures: BTreeMap<String, Side>,
    about: BTreeMap<String, Side>,
}

const POSTERS: [&str; 4] = ["poster", "folder", "cover", "movie"];
const BACKDROPS: [&str; 4] = ["fanart", "backdrop", "background", "landscape"];
const STILLS: [&str; 2] = ["thumb", "still"];

fn key(folder: &str, name: &str) -> String {
    format!("{}/{}", folder.to_lowercase(), name.to_lowercase())
}

pub(crate) fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn endings<'a>(stem: &'a str, words: &'a [&'a str]) -> impl Iterator<Item = String> + 'a {
    words.iter().map(move |word| format!("{stem}-{word}"))
}

fn plain<'a>(words: &'a [&'a str]) -> impl Iterator<Item = String> + 'a {
    words.iter().map(|word| (*word).to_owned())
}

impl Beside {
    pub(crate) fn new(sides: Vec<Side>) -> Self {
        let mut found = Self::default();
        for side in sides {
            let about = side.path.to_lowercase().ends_with(".nfo");
            let list = if about { &mut found.about } else { &mut found.pictures };
            let key = key(folder(&side.path), names::stem(&side.path));
            list.entry(key).or_insert(side);
        }
        found
    }

    fn picture(&self, folder: &str, names: impl Iterator<Item = String>) -> Option<Side> {
        let mut found = names.filter_map(|name| self.pictures.get(&key(folder, &name)));
        found.next().cloned()
    }

    fn told(&self, folder: &str, name: &str) -> Option<Side> {
        self.about.get(&key(folder, name)).cloned()
    }

    fn looks(&self, folder: &str, stem: Option<&str>, own: bool) -> Looks {
        let mut looks = Looks::default();
        for (shows, words) in [(Shows::Poster, &POSTERS), (Shows::Backdrop, &BACKDROPS)] {
            let named = stem.and_then(|stem| self.picture(folder, endings(stem, words)));
            let same = stem
                .filter(|_| shows == Shows::Poster)
                .and_then(|stem| self.picture(folder, std::iter::once(stem.to_owned())));
            let shared = || own.then(|| self.picture(folder, plain(words))).flatten();
            let found = named.or(same).or_else(shared);
            looks.pictures.extend(found.map(|side| (shows, side)));
        }
        looks
    }

    pub(crate) fn film<'a>(&self, files: impl Iterator<Item = &'a str>, folder: &str, alone: bool) -> Looks {
        let mut looks = Looks::default();
        for path in files {
            let (around, stem) = (self::folder(path), names::stem(path));
            looks.fill(self.looks(around, Some(stem), alone));
            looks.about = looks.about.or_else(|| self.told(around, stem));
        }
        if alone {
            looks.fill(self.looks(folder, None, true));
            looks.about = looks.about.or_else(|| self.told(folder, "movie"));
        }
        looks
    }

    pub(crate) fn series(&self, folder: &str) -> Looks {
        if folder.is_empty() {
            return Looks::default();
        }
        Looks {
            about: self.told(folder, "tvshow"),
            ..self.looks(folder, None, true)
        }
    }

    pub(crate) fn season(&self, series: &str, folder: &str, number: u32) -> Looks {
        let mut looks = Looks::default();
        if !series.is_empty() {
            let name = if number == 0 {
                "season-specials".to_owned()
            } else {
                format!("season{number:02}")
            };
            looks.fill(self.looks(series, Some(&name), false));
        }
        if folder != series {
            looks.fill(self.looks(folder, None, true));
            looks.about = self.told(folder, "season");
        }
        looks
    }

    pub(crate) fn episode<'a>(&self, files: impl Iterator<Item = &'a str>) -> Looks {
        let mut looks = Looks::default();
        for path in files {
            let (around, stem) = (folder(path), names::stem(path));
            let still = self.picture(around, endings(stem, &STILLS).chain(std::iter::once(stem.to_owned())));
            looks.fill(Looks {
                pictures: still.map(|side| (Shows::Still, side)).into_iter().collect(),
                about: self.told(around, stem),
            });
        }
        looks
    }
}

impl Looks {
    fn fill(&mut self, other: Self) {
        for (shows, side) in other.pictures {
            if self.pictures.iter().all(|(known, _)| *known != shows) {
                self.pictures.push((shows, side));
            }
        }
        self.about = self.about.take().or(other.about);
    }
}
