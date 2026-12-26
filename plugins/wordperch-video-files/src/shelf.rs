use wordperch_plugin::draft::video::{
    ClipKind, Description, Drawn, FILE, FilePlace, Identifier, Item, Kind, Listed, Listing, MOST_LISTED, Picture,
    PictureKind, PicturePlace, Section, Version, VideoFailure,
};
use wordperch_plugin::folders;
use wordperch_plugin::records::{self, Entry};

use crate::about::{self, About};
use crate::beside::{Shows, Side};
use crate::files::{self, digest};
use crate::items::{self, ITEMS, Kept, What};

pub(crate) fn sections() -> Vec<Section> {
    let chosen = folders::chosen().into_iter();
    chosen
        .map(|folder| Section {
            id: folder.id,
            name: folder.name,
        })
        .collect()
}

fn listed(entry: &Entry) -> Listed {
    Listed {
        id: entry.id.clone(),
        revision: digest(&entry.value),
    }
}

pub(crate) fn catalogue(after: Option<&str>) -> Listing {
    let after = after.map(|order| records::Position {
        id: order.rsplit('/').next().unwrap_or_default().to_owned(),
        order: order.to_owned(),
    });
    let most = u32::try_from(MOST_LISTED).unwrap_or(records::LONGEST_PAGE);
    let entries = records::page(ITEMS, "", after.as_ref(), most);
    Listing {
        after: entries
            .last()
            .filter(|_| entries.len() == MOST_LISTED)
            .map(|entry| entry.order.clone()),
        rows: entries.iter().map(listed).collect(),
    }
}

const fn kinds(what: What) -> (Kind, Option<ClipKind>) {
    match what {
        What::Film => (Kind::Film, None),
        What::Series => (Kind::Series, None),
        What::Season => (Kind::Season, None),
        What::Episode => (Kind::Episode, None),
        What::Trailer => (Kind::Clip, Some(ClipKind::Trailer)),
        What::Teaser => (Kind::Clip, Some(ClipKind::Teaser)),
        What::Featurette => (Kind::Clip, Some(ClipKind::Featurette)),
        What::Interview => (Kind::Clip, Some(ClipKind::Interview)),
        What::BehindTheScenes => (Kind::Clip, Some(ClipKind::BehindTheScenes)),
        What::DeletedScene => (Kind::Clip, Some(ClipKind::DeletedScene)),
        What::Other => (Kind::Clip, Some(ClipKind::Other)),
    }
}

fn joined(own: Vec<(String, String)>, told: Vec<(String, String)>) -> Vec<Identifier> {
    let mut out: Vec<Identifier> = Vec::new();
    for (kind, value) in own.into_iter().chain(told) {
        if out.iter().all(|known| known.kind != kind) {
            out.push(Identifier { kind, value });
        }
    }
    out
}

fn item(entry: &Entry) -> Option<Item> {
    let Listed { id, revision } = listed(entry);
    let kept: Kept = items::read(entry)?;
    let (kind, clip) = kinds(kept.what);
    let (folder, _) = entry.order.split_once('/')?;
    let about = kept
        .about
        .as_ref()
        .map_or_else(About::default, |side| about::read(folder, side));
    let identifiers = joined(kept.identifiers, about.identifiers);
    let versions = kept.files.into_iter();
    Some(Item {
        id,
        revision,
        kind,
        title: about.title.unwrap_or(kept.title),
        sort_title: None,
        parent: kept.parent,
        number: kept.number,
        number_end: kept.last,
        clip,
        year: kept.year.or(about.year),
        added_at: None,
        section: Some(folder.to_owned()),
        identifiers,
        minimum_age: about.minimum_age,
        versions: versions
            .map(|id| Version {
                id,
                name: None,
                way: FILE.to_owned(),
            })
            .collect(),
    })
}

pub(crate) fn items(ids: &[String]) -> Vec<Item> {
    let found = ids.chunks(records::MOST_IDS).flat_map(|ids| records::get(ITEMS, ids));
    found.filter_map(|entry| item(&entry)).collect()
}

pub(crate) fn file(id: &str, version: &str) -> Result<FilePlace, VideoFailure> {
    let entry = records::get(ITEMS, &[id.to_owned()]).pop();
    let kept = entry.as_ref().and_then(items::read).ok_or(VideoFailure::NotFound)?;
    let wanted = kept.files.into_iter().find(|file| file == version);
    let file = files::with(&[wanted.ok_or(VideoFailure::NotFound)?]).pop();
    let file = file.ok_or(VideoFailure::NotFound)?;
    Ok(FilePlace {
        folder: file.folder,
        path: file.path,
        stamp: file.stamp,
    })
}

fn kept(ids: &[String]) -> Vec<(Entry, Kept)> {
    let found = ids.chunks(records::MOST_IDS).flat_map(|ids| records::get(ITEMS, ids));
    found
        .filter_map(|entry| items::read(&entry).map(|kept| (entry, kept)))
        .collect()
}

pub(crate) fn details(ids: &[String]) -> Vec<Description> {
    let told = kept(ids).into_iter().filter_map(|(entry, kept)| {
        let (folder, _) = entry.order.split_once('/')?;
        let about = about::read(folder, &kept.about?);
        (about.summary.is_some() || !about.genres.is_empty()).then(|| Description {
            id: entry.id.clone(),
            summary: about.summary,
            genres: about.genres,
        })
    });
    told.collect()
}

fn picture(folder: &str, (shows, side): (Shows, Side)) -> Picture {
    Picture {
        kind: match shows {
            Shows::Poster => PictureKind::Poster,
            Shows::Backdrop => PictureKind::Backdrop,
            Shows::Still => PictureKind::Still,
        },
        place: PicturePlace::File(FilePlace {
            folder: folder.to_owned(),
            path: side.path,
            stamp: side.stamp,
        }),
    }
}

pub(crate) fn artwork(ids: &[String]) -> Vec<Drawn> {
    let drawn = kept(ids).into_iter().filter_map(|(entry, kept)| {
        let (folder, _) = entry.order.split_once('/')?;
        let pictures = kept.pictures.into_iter().map(|one| picture(folder, one));
        let pictures: Vec<Picture> = pictures.collect();
        (!pictures.is_empty()).then(|| Drawn {
            id: entry.id.clone(),
            pictures,
        })
    });
    drawn.collect()
}
