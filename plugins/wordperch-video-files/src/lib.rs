mod about;
mod beside;
mod files;
mod items;
mod look;
mod names;
mod shelf;
#[cfg(test)]
mod tests;

use wordperch_plugin::draft::video::{
    Description, Drawn, FilePlace, Item, Listing, Section, Video, VideoArtwork, VideoDetails, VideoFailure, VideoFile,
};
use wordperch_plugin::{Contributions, Plugin, Schedule};

const LOOK: &str = "look";
const EVERY_SECONDS: u32 = 60;

#[derive(Default)]
struct VideoFiles;

impl Plugin for VideoFiles {
    fn start(&self) -> Result<Contributions, String> {
        Ok(Contributions {
            schedules: vec![Schedule {
                name: LOOK.to_owned(),
                every_seconds: EVERY_SECONDS,
            }],
            ..Contributions::default()
        })
    }

    fn tick(&self, _schedule: &str) -> Result<(), String> {
        look::look()
    }
}

impl Video for VideoFiles {
    fn sections(&self) -> Result<Vec<Section>, VideoFailure> {
        Ok(shelf::sections())
    }

    fn catalogue(&self, after: Option<&str>) -> Result<Listing, VideoFailure> {
        Ok(shelf::catalogue(after))
    }

    fn items(&self, ids: &[String]) -> Result<Vec<Item>, VideoFailure> {
        Ok(shelf::items(ids))
    }
}

impl VideoFile for VideoFiles {
    fn file(&self, item: &str, version: &str) -> Result<FilePlace, VideoFailure> {
        shelf::file(item, version)
    }
}

impl VideoDetails for VideoFiles {
    fn details(&self, ids: &[String]) -> Result<Vec<Description>, VideoFailure> {
        Ok(shelf::details(ids))
    }
}

impl VideoArtwork for VideoFiles {
    fn artwork(&self, ids: &[String]) -> Result<Vec<Drawn>, VideoFailure> {
        Ok(shelf::artwork(ids))
    }
}

wordperch_plugin::export!(VideoFiles, video, file, details, artwork);
