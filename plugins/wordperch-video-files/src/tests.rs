use wordperch_plugin::draft::video::{ClipKind, Item, Kind, PictureKind, PicturePlace, VideoFailure};
use wordperch_plugin::folders::{FolderFailure, Problem, Progress};
use wordperch_plugin::test_host::{TestFolder, TestHost};

use super::{LOOK, VideoFiles};

const FOLDER: &str = "f-1";

fn empty() -> TestFolder {
    TestFolder::new(FOLDER, "Films")
}

fn folder() -> TestFolder {
    empty()
        .with_file("Tide (2020) [imdbid-tt0000001]/Tide (2020).mp4", "1:1:3/9", b"a film")
        .with_file("Tide (2020) [imdbid-tt0000001]/trailer.mp4", "1:2:3/9", b"a trailer")
        .with_file("Tide (2020) [imdbid-tt0000001]/cover.jpg", "1:3:3/9", b"a cover")
        .with_file("Harbour (2019)/Season 1/Harbour S01E01 - Fog.mkv", "1:4:3/9", b"one")
        .with_file("Harbour (2019)/Season 1/Harbour S01E02-E03.mkv", "1:5:3/9", b"two")
        .with_file("Harbour (2019)/trailers/First look.webm", "1:6:3/9", b"a look")
        .with_file("The Lamp Room (2021)-trailer.mp4", "1:7:3/9", b"another trailer")
        .with_file(".hidden/Secret (2001).mp4", "1:8:3/9", b"hidden")
}

fn with(folder: TestFolder) -> TestHost<VideoFiles> {
    let host = TestHost::new(include_str!("../plugin.json")).with_folder(folder);
    host.tick(LOOK).expect("a look at the folder");
    host
}

fn host() -> TestHost<VideoFiles> {
    with(folder())
}

fn told() -> TestHost<VideoFiles> {
    with(decorated())
}

wordperch_plugin::video_contract!(told, file, details, artwork);

fn later(host: &TestHost<VideoFiles>, folder: TestFolder) {
    host.set_folder(folder);
    host.tick(LOOK).expect("another look");
}

fn all(host: &TestHost<VideoFiles>) -> Vec<Item> {
    let (mut ids, mut after) = (Vec::new(), None);
    loop {
        let page = host.catalogue(after.as_deref()).expect("a list");
        ids.extend(page.rows.into_iter().map(|row| row.id));
        after = page.after;
        if after.is_none() {
            return host.items(&ids).expect("the items");
        }
    }
}

fn of(host: &TestHost<VideoFiles>, kind: Kind) -> Vec<Item> {
    let mut items: Vec<Item> = all(host).into_iter().filter(|item| item.kind == kind).collect();
    items.sort_by(|one, other| (&one.title, one.number).cmp(&(&other.title, other.number)));
    items
}

fn film(host: &TestHost<VideoFiles>, title: &str) -> Item {
    let mut films = of(host, Kind::Film).into_iter();
    films.find(|film| film.title == title).expect("the film")
}

fn trailers(host: &TestHost<VideoFiles>, parent: &Item) -> Vec<Item> {
    let mut clips = of(host, Kind::Clip);
    clips.retain(|clip| clip.parent.as_ref() == Some(&parent.id) && clip.clip == Some(ClipKind::Trailer));
    clips
}

#[test]
fn a_folder_becomes_films_series_and_trailers() {
    let host = host();
    let films = of(&host, Kind::Film);
    let names: Vec<_> = films.iter().map(|film| (film.title.as_str(), film.year)).collect();
    assert_eq!(names, [("The Lamp Room", Some(2021)), ("Tide", Some(2020))]);
    let tide = film(&host, "Tide");
    let identifiers: Vec<_> = tide
        .identifiers
        .iter()
        .map(|one| (one.kind.as_str(), one.value.as_str()))
        .collect();
    assert_eq!(identifiers, [("imdb", "tt0000001")]);
    assert_eq!((tide.versions.len(), tide.section.as_deref()), (1, Some(FOLDER)));
    let series = of(&host, Kind::Series).pop().expect("the series");
    assert_eq!((series.title.as_str(), series.year), ("Harbour", Some(2019)));
    let season = of(&host, Kind::Season).pop().expect("the season");
    assert_eq!((season.parent.as_ref(), season.number), (Some(&series.id), Some(1)));
    let episodes = of(&host, Kind::Episode);
    let numbers: Vec<_> = episodes
        .iter()
        .map(|one| (one.title.as_str(), one.number, one.number_end, one.parent.as_ref()))
        .collect();
    assert_eq!(
        numbers,
        [
            ("Fog", Some(1), None, Some(&season.id)),
            ("Harbour", Some(2), Some(3), Some(&season.id)),
        ]
    );
    assert_eq!(trailers(&host, &tide).len(), 1);
    assert_eq!(trailers(&host, &series).len(), 1);
    let done = Progress {
        ready: 6,
        waiting: 0,
        unreadable: 0,
        problem: None,
    };
    assert_eq!(host.progress(FOLDER), Some(done));
}

#[test]
fn a_trailer_without_its_film_makes_a_film_that_cannot_be_played() {
    let host = host();
    let lamp = film(&host, "The Lamp Room");
    assert_eq!(lamp.versions.len(), 0);
    let trailer = trailers(&host, &lamp).pop().expect("its trailer");
    let version = trailer.versions.first().expect("a file");
    let place = host.file(&trailer.id, &version.id).expect("its place");
    assert_eq!(place.path, "The Lamp Room (2021)-trailer.mp4");
    assert_eq!(host.file(&lamp.id, &version.id).err(), Some(VideoFailure::NotFound));
}

#[test]
fn a_moved_and_renamed_film_keeps_its_ids_and_says_it_changed() {
    let host = host();
    let (film_before, clip_before) = {
        let tide = film(&host, "Tide");
        let clip = trailers(&host, &tide).pop().expect("its trailer");
        (tide, clip)
    };
    let moved = empty()
        .with_file("Old/High Tide (2020)/High Tide (2020).mp4", "1:1:3/9", b"a film")
        .with_file("Old/High Tide (2020)/trailer.mp4", "1:2:3/9", b"a trailer");
    later(&host, moved);
    let film_after = film(&host, "High Tide");
    let clip_after = trailers(&host, &film_after).pop().expect("its trailer");
    assert_eq!((&film_after.id, &clip_after.id), (&film_before.id, &clip_before.id));
    assert_ne!(clip_after.revision, clip_before.revision);
    let version = clip_after.versions.first().expect("a file");
    let place = host.file(&clip_after.id, &version.id).expect("its place");
    assert_eq!(place.path, "Old/High Tide (2020)/trailer.mp4");
}

#[test]
fn a_film_that_left_and_came_back_is_the_same_film() {
    let host = host();
    let before = film(&host, "Tide");
    let clip = trailers(&host, &before).pop().expect("its trailer");
    let away = folder()
        .without_file("Tide (2020) [imdbid-tt0000001]/Tide (2020).mp4")
        .without_file("Tide (2020) [imdbid-tt0000001]/trailer.mp4");
    later(&host, away);
    assert!(of(&host, Kind::Film).iter().all(|film| film.title != "Tide"));
    later(&host, folder());
    let after = film(&host, "Tide");
    assert_eq!(after, before);
    assert_eq!(trailers(&host, &after), [clip]);
}

#[test]
fn a_film_joining_its_trailer_keeps_the_trailers_film() {
    let host = with(empty().with_file("Tide (2020)/trailer.mp4", "1:2:3/9", b"a trailer"));
    let before = film(&host, "Tide");
    let both = empty()
        .with_file("Tide (2020)/trailer.mp4", "1:2:3/9", b"a trailer")
        .with_file("Tide (2020)/Tide (2020).mp4", "1:1:3/9", b"a film");
    later(&host, both);
    let after = film(&host, "Tide");
    assert_eq!((&after.id, after.versions.len()), (&before.id, 1));
    assert_eq!(of(&host, Kind::Film).len(), 1);
}

#[test]
fn a_clip_that_could_belong_to_two_films_is_left_out() {
    let two = empty()
        .with_file("Tide (2020).mp4", "1:1:3/9", b"a film")
        .with_file("Vale (2018).mp4", "1:2:3/9", b"another film")
        .with_file("trailer.mp4", "1:3:3/9", b"whose")
        .with_file("Vale (2018)-trailer.mp4", "1:4:3/9", b"clear");
    let host = with(two);
    assert_eq!(of(&host, Kind::Clip).len(), 1);
    assert_eq!(trailers(&host, &film(&host, "Vale")).len(), 1);
}

#[test]
fn a_disk_that_is_away_keeps_the_list() {
    let host = host();
    let before = all(&host);
    for (away, problem) in [
        (empty(), Problem::Empty),
        (empty().failing(FolderFailure::Unavailable), Problem::Unavailable),
    ] {
        later(&host, away);
        assert_eq!(all(&host), before);
        let told = host.progress(FOLDER).expect("told");
        assert_eq!((told.ready, told.problem), (6, Some(problem)));
    }
}

#[test]
fn a_folder_no_longer_chosen_is_forgotten() {
    let host = host();
    host.remove_folder(FOLDER);
    host.tick(LOOK).expect("another look");
    assert_eq!(all(&host), []);
    assert_eq!(host.storage().len(), 0);
    for list in ["files", "gone", "items"] {
        assert_eq!(host.records(list).len(), 0, "{list}");
    }
}

#[test]
fn a_long_list_is_read_a_page_at_a_time() {
    let many = (0..700).fold(empty(), |folder, number| {
        folder.with_file(&format!("Film {number} (2020).mp4"), &format!("{number}/1"), b"a film")
    });
    let host = with(many);
    let films = of(&host, Kind::Film);
    assert_eq!(films.len(), 700);
}

fn pictures(host: &TestHost<VideoFiles>, item: &Item) -> Vec<(PictureKind, String)> {
    let drawn = host.artwork(std::slice::from_ref(&item.id)).expect("its pictures");
    let pictures = drawn.into_iter().flat_map(|drawn| drawn.pictures);
    pictures
        .map(|picture| {
            let PicturePlace::File(place) = picture.place;
            (picture.kind, place.path)
        })
        .collect()
}

fn decorated() -> TestFolder {
    let story = "<movie><title>Tide</title><plot>A keeper waits.</plot><genre>Drama</genre><mpaa>PG-13</mpaa>\
                 <uniqueid type=\"imdb\">tt0000001</uniqueid></movie>";
    empty()
        .with_file("Tide (2020)/Tide (2020).mp4", "1:1:3/9", b"a film")
        .with_file("Tide (2020)/Tide (2020).nfo", "2:1:3/9", story.as_bytes())
        .with_file("Tide (2020)/poster.jpg", "2:2:3/9", b"a poster")
        .with_file("Tide (2020)/Fanart.PNG", "2:3:3/9", b"a scene")
        .with_file("Harbour/tvshow.nfo", "2:4:3/9", b"<tvshow><plot>Fog.</plot></tvshow>")
        .with_file("Harbour/season01-poster.jpg", "2:5:3/9", b"a season")
        .with_file("Harbour/folder.jpg", "2:6:3/9", b"a series")
        .with_file("Harbour/Season 1/Harbour S01E01.mkv", "1:2:3/9", b"one")
        .with_file("Harbour/Season 1/Harbour S01E01-thumb.jpg", "2:7:3/9", b"a still")
        .with_file("Mixed/Vale (2018).mp4", "1:3:3/9", b"a film")
        .with_file("Mixed/Vale (2018).jpg", "2:8:3/9", b"its poster")
        .with_file("Mixed/Loft (2017).mp4", "1:4:3/9", b"a film")
        .with_file("Mixed/poster.jpg", "2:9:3/9", b"whose")
}

#[test]
fn pictures_and_stories_beside_a_film_are_its_own() {
    let host = told();
    let tide = film(&host, "Tide");
    let backdrop = (PictureKind::Backdrop, "Tide (2020)/Fanart.PNG".to_owned());
    let poster = (PictureKind::Poster, "Tide (2020)/poster.jpg".to_owned());
    assert_eq!(pictures(&host, &tide), [poster, backdrop]);
    assert_eq!((tide.minimum_age, tide.identifiers.len()), (Some(13), 1));
    let told = host.details(std::slice::from_ref(&tide.id)).expect("its story");
    let story = told.first().expect("a story");
    assert_eq!(
        (story.summary.as_deref(), story.genres.len()),
        (Some("A keeper waits."), 1)
    );

    let only = |kind, path: &str| vec![(kind, path.to_owned())];
    let one = |kind| of(&host, kind).pop().expect("it is there");
    let series = one(Kind::Series);
    assert_eq!(
        pictures(&host, &series),
        only(PictureKind::Poster, "Harbour/folder.jpg")
    );
    let season = one(Kind::Season);
    assert_eq!(
        pictures(&host, &season),
        only(PictureKind::Poster, "Harbour/season01-poster.jpg")
    );
    let still = only(PictureKind::Still, "Harbour/Season 1/Harbour S01E01-thumb.jpg");
    assert_eq!(pictures(&host, &one(Kind::Episode)), still);
    let vale = only(PictureKind::Poster, "Mixed/Vale (2018).jpg");
    assert_eq!(pictures(&host, &film(&host, "Vale")), vale);
    assert_eq!(
        pictures(&host, &film(&host, "Loft")),
        [],
        "a picture of nobody in particular"
    );
}

#[test]
fn a_new_picture_changes_only_its_film() {
    let host = told();
    let (tide, vale) = (film(&host, "Tide"), film(&host, "Vale"));
    later(
        &host,
        decorated().with_file("Tide (2020)/poster.jpg", "3:2:3/9", b"another"),
    );
    assert_ne!(film(&host, "Tide").revision, tide.revision);
    assert_eq!(film(&host, "Vale").revision, vale.revision);
    later(&host, decorated().without_file("Tide (2020)/poster.jpg"));
    assert_eq!(pictures(&host, &film(&host, "Tide")).len(), 1);
}
