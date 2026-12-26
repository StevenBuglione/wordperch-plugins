use wordperch_plugin::draft::video::{
    ClipKind, FILE, FilePlace, Identifier, Item, Kind, Listed, Listing, MOST_LISTED, Section, Version, VideoFailure,
};
use wordperch_plugin::folders;
use wordperch_plugin::records::{self, Entry};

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

fn item(entry: &Entry) -> Option<Item> {
    let Listed { id, revision } = listed(entry);
    let kept: Kept = items::read(entry)?;
    let (kind, clip) = kinds(kept.what);
    let identifiers = kept.identifiers.into_iter();
    let versions = kept.files.into_iter();
    Some(Item {
        id,
        revision,
        kind,
        title: kept.title,
        sort_title: None,
        parent: kept.parent,
        number: kept.number,
        number_end: kept.last,
        clip,
        year: kept.year,
        added_at: None,
        section: entry.order.split_once('/').map(|(folder, _)| folder.to_owned()),
        identifiers: identifiers.map(|(kind, value)| Identifier { kind, value }).collect(),
        minimum_age: None,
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
