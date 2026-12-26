use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use wordperch_plugin::records::{self, Change, Entry};

use crate::beside::{self, Beside, Looks, Shows, Side};
use crate::files::{File, digest, every, write};
use crate::names::{self, Extra, Name};

pub(crate) const ITEMS: &str = "items";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum What {
    Film,
    Series,
    Season,
    Episode,
    Trailer,
    Teaser,
    Featurette,
    Interview,
    BehindTheScenes,
    DeletedScene,
    Other,
}

impl From<Extra> for What {
    fn from(extra: Extra) -> Self {
        match extra {
            Extra::Trailer => Self::Trailer,
            Extra::Teaser => Self::Teaser,
            Extra::Featurette => Self::Featurette,
            Extra::Interview => Self::Interview,
            Extra::BehindTheScenes => Self::BehindTheScenes,
            Extra::DeletedScene => Self::DeletedScene,
            Extra::Other => Self::Other,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Kept {
    pub(crate) what: What,
    pub(crate) title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) year: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) number: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) last: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) identifiers: Vec<(String, String)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) by: Vec<String>,
    #[serde(default)]
    pub(crate) places: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) pictures: Vec<(Shows, Side)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) about: Option<Side>,
}

impl Kept {
    fn new(what: What, name: Name) -> Self {
        Self {
            what,
            title: name.title,
            year: name.year,
            parent: None,
            number: None,
            last: None,
            identifiers: name.identifiers,
            files: Vec::new(),
            by: Vec::new(),
            places: String::new(),
            pictures: Vec::new(),
            about: None,
        }
    }

    fn looking(self, looks: Looks) -> Self {
        Self {
            pictures: looks.pictures,
            about: looks.about,
            ..self
        }
    }
}

struct Group<'a> {
    name: Name,
    around: String,
    files: Vec<&'a File>,
    extras: Vec<(&'a File, Extra)>,
    seasons: BTreeMap<u32, Vec<(&'a File, names::Episode)>>,
}

impl Group<'_> {
    const fn new(name: Name, around: String) -> Self {
        Self {
            name,
            around,
            files: Vec::new(),
            extras: Vec::new(),
            seasons: BTreeMap::new(),
        }
    }

    fn learn(&mut self, name: &Name) {
        if self.name.identifiers.is_empty() {
            self.name.identifiers.clone_from(&name.identifiers);
        }
    }
}

fn split(path: &str) -> (Vec<&str>, &str) {
    let mut folders: Vec<&str> = path.split('/').collect();
    folders.pop();
    (folders, names::stem(path))
}

fn film_name(folders: &[&str], stem: &str) -> Name {
    let own = names::name(stem);
    let around = folders.last().map(|folder| names::name(folder)).filter(Name::sure);
    match around {
        Some(around) if !own.sure() || own.key() == around.key() || own.title.starts_with(&around.title) => around,
        _ => own,
    }
}

fn series_folders<'a>(folders: &'a [&'a str]) -> &'a [&'a str] {
    let mut folders = folders;
    while let Some((last, before)) = folders.split_last() {
        if !names::is_season(last) {
            break;
        }
        folders = before;
    }
    folders
}

type Groups<'a> = BTreeMap<String, Group<'a>>;

fn extra<'a>(folders: &[&'a str], stem: &'a str) -> Option<(Vec<&'a str>, &'a str, Extra)> {
    if let Some((last, before)) = folders.split_last()
        && let Some(extra) = names::extra_folder(last)
    {
        return Some((before.to_vec(), "", extra));
    }
    let (of, extra) = names::extra_ending(stem)?;
    Some((folders.to_vec(), of, extra))
}

fn series_key(folders: &[&str], title: &str) -> String {
    let around = series_folders(folders).join("/");
    let named = if around.is_empty() {
        title.to_lowercase()
    } else {
        String::new()
    };
    format!("series\0{around}\0{named}")
}

fn grouped(files: &[File]) -> Groups<'_> {
    let mut groups = Groups::new();
    let mut inside: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut extras = Vec::new();
    for file in files {
        let (folders, stem) = split(&file.path);
        if let Some((folders, of, extra)) = extra(&folders, stem) {
            extras.push((file, folders, of, extra));
            continue;
        }
        let (key, around) = if let Some(episode) = names::episode(stem) {
            let around = series_folders(&folders);
            let key = series_key(&folders, &episode.series);
            let name = around
                .last()
                .map_or_else(|| names::name(&episode.series), |folder| names::name(folder));
            let group = groups
                .entry(key.clone())
                .or_insert_with(|| Group::new(name, around.join("/")));
            group.seasons.entry(episode.season).or_default().push((file, episode));
            (key, around.join("/"))
        } else {
            let name = film_name(&folders, stem);
            let around = folders.join("/");
            let key = format!("film\0{around}\0{}", name.key());
            let group = groups
                .entry(key.clone())
                .or_insert_with(|| Group::new(name.clone(), around.clone()));
            group.learn(&name);
            group.learn(&names::name(stem));
            group.files.push(file);
            (key, around)
        };
        inside.entry(around).or_default().insert(key);
    }
    for (file, folders, of, extra) in extras {
        let around = series_folders(&folders).join("/");
        let near = inside
            .get(&around)
            .into_iter()
            .flatten()
            .chain(inside.get(&folders.join("/")).into_iter().flatten());
        let near: BTreeSet<&String> = near.collect();
        let named = (!of.is_empty()).then(|| film_name(&folders, of));
        let owner = near.iter().find(|key| {
            let group = groups.get(**key);
            let same = |name: &Name| group.is_some_and(|group| group.name.key() == name.key());
            named.as_ref().is_some_and(same)
        });
        let only = near
            .first()
            .filter(|_| near.len() == 1 && named.as_ref().is_none_or(|name| !name.sure()));
        let key = if let Some(key) = owner.or(only) {
            (**key).clone()
        } else {
            let folder = folders.last().map(|folder| names::name(folder));
            let Some(name) = named.or(folder.filter(|_| near.is_empty())) else {
                continue;
            };
            let key = format!("film\0{}\0{}", folders.join("/"), name.key());
            let around = folders.join("/");
            groups.entry(key.clone()).or_insert_with(|| Group::new(name, around));
            key
        };
        if let Some(group) = groups.get_mut(&key) {
            group.extras.push((file, extra));
        }
    }
    groups
}

struct Ids {
    before: BTreeMap<(What, String), String>,
    used: BTreeSet<String>,
}

impl Ids {
    fn of(&mut self, what: What, by: &[String]) -> String {
        let known = by.iter().filter_map(|file| self.before.get(&(what, file.clone())));
        let known = known.filter(|id| !self.used.contains(*id)).min().cloned();
        let id = known.unwrap_or_else(|| digest(&format!("{what:?}\0{}", by.first().map_or("", String::as_str))));
        self.used.insert(id.clone());
        id
    }
}

struct Made {
    ids: Ids,
    beside: Beside,
    items: BTreeMap<String, Kept>,
}

impl Made {
    fn add(&mut self, mut kept: Kept, by: &[&File], files: &[&File]) -> String {
        kept.by = by.iter().map(|file| file.id.clone()).collect();
        kept.files = files.iter().map(|file| file.id.clone()).collect();
        let places = files.iter().map(|file| format!("{}\0{}", file.path, file.stamp));
        kept.places = digest(&places.collect::<Vec<_>>().join("\0"));
        let id = self.ids.of(kept.what, &kept.by);
        self.items.insert(id.clone(), kept);
        id
    }

    fn series(&mut self, group: &Group<'_>) -> String {
        let all: Vec<&File> = group.seasons.values().flatten().map(|(file, _)| *file).collect();
        let looks = self.beside.series(&group.around);
        let series = self.add(Kept::new(What::Series, group.name.clone()).looking(looks), &all, &[]);
        for (season, episodes) in &group.seasons {
            let by: Vec<&File> = episodes.iter().map(|(file, _)| *file).collect();
            let kept = Kept {
                parent: Some(series.clone()),
                number: Some(*season),
                ..Kept::new(What::Season, group.name.clone())
            };
            let within = by.first().map_or("", |file| beside::folder(&file.path));
            let looks = self.beside.season(&group.around, within, *season);
            let season = self.add(without_identifiers(kept).looking(looks), &by, &[]);
            let mut numbered: BTreeMap<u32, Vec<&(&File, names::Episode)>> = BTreeMap::new();
            for one in episodes {
                numbered.entry(one.1.number).or_default().push(one);
            }
            for (number, copies) in numbered {
                let title = copies
                    .iter()
                    .map(|(_, episode)| &episode.title)
                    .find(|title| !title.is_empty());
                let name = Name {
                    title: title.unwrap_or(&group.name.title).clone(),
                    ..Name::default()
                };
                let kept = Kept {
                    parent: Some(season.clone()),
                    number: Some(number),
                    last: copies.iter().find_map(|(_, episode)| episode.last),
                    ..Kept::new(What::Episode, name)
                };
                let files: Vec<&File> = copies.iter().map(|(file, _)| *file).collect();
                let looks = self.beside.episode(files.iter().map(|file| file.path.as_str()));
                self.add(kept.looking(looks), &files, &files);
            }
        }
        series
    }
}

fn without_identifiers(kept: Kept) -> Kept {
    Kept {
        identifiers: Vec::new(),
        ..kept
    }
}

fn made(files: &[File], beside: Beside, before: BTreeMap<(What, String), String>) -> BTreeMap<String, Kept> {
    let mut made = Made {
        ids: Ids {
            before,
            used: BTreeSet::new(),
        },
        beside,
        items: BTreeMap::new(),
    };
    let groups = grouped(files);
    let mut inside: BTreeMap<&str, usize> = BTreeMap::new();
    for group in groups.values() {
        *inside.entry(&group.around).or_default() += 1;
    }
    for group in groups.values() {
        let owner = if group.seasons.is_empty() {
            let extras = group.extras.iter().map(|(file, _)| *file);
            let by: Vec<&File> = group.files.iter().copied().chain(extras).collect();
            let alone = inside.get(group.around.as_str()) == Some(&1);
            let paths = by.iter().map(|file| file.path.as_str());
            let looks = made.beside.film(paths, &group.around, alone);
            made.add(
                Kept::new(What::Film, group.name.clone()).looking(looks),
                &by,
                &group.files,
            )
        } else {
            made.series(group)
        };
        for (file, extra) in &group.extras {
            let title = names::name(names::stem(&file.path)).title;
            let name = Name {
                title,
                ..Name::default()
            };
            let kept = Kept {
                parent: Some(owner.clone()),
                ..Kept::new(What::from(*extra), name)
            };
            made.add(kept, &[*file], &[*file]);
        }
    }
    made.items
}

pub(crate) fn read(entry: &Entry) -> Option<Kept> {
    serde_json::from_str(&entry.value).ok()
}

pub(crate) fn arrange(folder: &str, files: &[File], beside: Vec<Side>) -> Result<(), String> {
    let prefix = format!("{folder}/");
    let held: BTreeMap<String, String> = every(ITEMS, &prefix).map(|entry| (entry.id, entry.value)).collect();
    let mut before = BTreeMap::new();
    for (id, value) in &held {
        let kept: Option<Kept> = serde_json::from_str(value).ok();
        let kept = kept
            .into_iter()
            .flat_map(|kept| kept.by.into_iter().map(move |file| (kept.what, file)));
        before.extend(kept.map(|key| (key, id.clone())));
    }
    let now = made(files, Beside::new(beside), before);
    let mut changes: Vec<Change> = held
        .keys()
        .filter(|id| !now.contains_key(*id))
        .map(|id| records::delete(ITEMS, id))
        .collect();
    for (id, kept) in &now {
        let value = serde_json::to_string(kept).map_err(|error| error.to_string())?;
        if held.get(id) != Some(&value) {
            let entry = Entry {
                order: format!("{prefix}{id}"),
                id: id.clone(),
                words: String::new(),
                value,
            };
            changes.push(records::put(ITEMS, entry));
        }
    }
    write(&changes)
}
