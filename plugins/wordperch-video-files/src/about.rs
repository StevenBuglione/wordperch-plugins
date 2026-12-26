use wordperch_plugin::folders;

use crate::beside::Side;
use crate::names;

const LONGEST_FILE: usize = 256 << 10;
const MOST_GENRES: usize = 10;
const APART: [&str; 6] = ["actor", "set", "fileinfo", "art", "ratings", "resume"];
const AGES: [(&str, u8); 14] = [
    ("TV-MA", 17),
    ("TV-14", 14),
    ("TV-PG", 8),
    ("TV-Y7", 7),
    ("TV-Y", 0),
    ("TV-G", 0),
    ("NC-17", 18),
    ("PG-13", 13),
    ("PG", 8),
    ("R", 17),
    ("G", 0),
    ("U", 0),
    ("AL", 0),
    ("X", 18),
];
const OLDEST: u8 = 21;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct About {
    pub(crate) title: Option<String>,
    pub(crate) year: Option<u16>,
    pub(crate) summary: Option<String>,
    pub(crate) genres: Vec<String>,
    pub(crate) identifiers: Vec<(String, String)>,
    pub(crate) minimum_age: Option<u8>,
}

struct Tag<'a> {
    words: &'a str,
    text: &'a str,
    ends: usize,
}

fn tag<'a>(text: &'a str, name: &str, from: usize) -> Option<Tag<'a>> {
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let mut at = from;
    loop {
        let start = at + text.get(at..)?.find(&open)? + open.len();
        let rest = text.get(start..)?;
        if !rest.starts_with(['>', ' ', '\t', '\r', '\n']) {
            at = start;
            continue;
        }
        let end = rest.find('>')?;
        let words = rest.get(..end)?;
        if words.ends_with('/') {
            at = start + end;
            continue;
        }
        let inside = rest.get(end + 1..)?;
        let length = inside.find(&close)?;
        return Some(Tag {
            words,
            text: inside.get(..length)?,
            ends: start + end + 1 + length + close.len(),
        });
    }
}

fn tags<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = Tag<'a>> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let found = tag(text, name, from)?;
        from = found.ends;
        Some(found)
    })
}

fn top(text: &str) -> String {
    let mut kept = text.to_owned();
    for name in APART {
        let mut out = String::with_capacity(kept.len());
        let mut from = 0;
        for block in tags(&kept, name) {
            let whole = kept.get(from..block.ends).unwrap_or_default();
            let before = whole.rfind(&format!("<{name}")).unwrap_or(whole.len());
            out.push_str(whole.get(..before).unwrap_or_default());
            from = block.ends;
        }
        out.push_str(kept.get(from..).unwrap_or_default());
        kept = out;
    }
    kept
}

fn letter(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let code = number
                .strip_prefix(['x', 'X'])
                .map_or_else(|| number.parse().ok(), |hex| u32::from_str_radix(hex, 16).ok())?;
            char::from_u32(code)
        }
    }
}

fn plain(text: &str) -> Option<String> {
    let text = text.trim();
    let whole = text.strip_prefix("<![CDATA[").and_then(|text| text.strip_suffix("]]>"));
    if let Some(whole) = whole {
        return Some(whole.trim().to_owned()).filter(|text| !text.is_empty());
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let named = after.split_once(';').filter(|(name, _)| name.len() <= 8);
        if let Some((letter, after)) = named.and_then(|(name, after)| Some((letter(name)?, after))) {
            out.push(letter);
            rest = after;
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    let out = out.trim();
    (!out.is_empty()).then(|| out.to_owned())
}

fn age(text: &str) -> Option<u8> {
    let said = text.trim().trim_start_matches("Rated ").trim();
    let said = said.rsplit(':').next().unwrap_or(said).trim();
    let said = said.split_whitespace().last().unwrap_or(said);
    if let Some((_, age)) = AGES.iter().find(|(name, _)| said.eq_ignore_ascii_case(name)) {
        return Some(*age);
    }
    let digits: String = said.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok().filter(|age| *age <= OLDEST)
}

fn identifiers(text: &str) -> Vec<(String, String)> {
    let typed = tags(text, "uniqueid").filter_map(|tag| {
        let kind = tag.words.split(['"', '\'']).nth(1 + 2 * position(tag.words)?)?;
        names::identifier(&format!("{kind}-{}", tag.text.trim()))
    });
    let named = ["imdbid", "tmdbid", "tvdbid"].into_iter().filter_map(|name| {
        let found = tag(text, name, 0)?;
        names::identifier(&format!("{name}-{}", found.text.trim()))
    });
    let old = tag(text, "id", 0).and_then(|found| names::identifier(&format!("imdb-{}", found.text.trim())));
    let mut out: Vec<(String, String)> = Vec::new();
    for one in typed.chain(named).chain(old) {
        if out.iter().all(|(kind, _)| *kind != one.0) {
            out.push(one);
        }
    }
    out
}

fn position(words: &str) -> Option<usize> {
    let before = words.split_once("type=")?.0;
    Some(before.matches(['"', '\'']).count() / 2)
}

pub(crate) fn parsed(text: &str) -> About {
    let text = &top(text);
    let one = |name: &str| tag(text, name, 0).and_then(|found| plain(found.text));
    let mut genres: Vec<String> = Vec::new();
    for found in tags(text, "genre") {
        let said = plain(found.text).unwrap_or_default();
        for genre in said.split(['/', ',']).map(str::trim).filter(|genre| !genre.is_empty()) {
            if genres.len() < MOST_GENRES && genres.iter().all(|known| known != genre) {
                genres.push(genre.to_owned());
            }
        }
    }
    let year = one("year").or_else(|| one("premiered")).or_else(|| one("aired"));
    About {
        title: one("title"),
        year: year.and_then(|year| names::year(year.get(..4)?)),
        summary: one("plot").or_else(|| one("outline")),
        genres,
        identifiers: identifiers(text),
        minimum_age: one("mpaa").or_else(|| one("certification")).and_then(|said| age(&said)),
    }
}

pub(crate) fn read(folder: &str, side: &Side) -> About {
    let bytes = folders::open(folder, &side.path, &side.stamp, 0).and_then(|mut file| file.all(LONGEST_FILE));
    bytes.map_or_else(|_| About::default(), |bytes| parsed(&String::from_utf8_lossy(&bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILM: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<movie>
  <set><name>The Tides</name><overview>All of them.</overview></set>
  <title>Tide &amp; Time</title>
  <plot>A keeper waits.
Nobody comes &#8212; &lt;yet&gt; &unknown;</plot>
  <mpaa>Rated PG-13</mpaa>
  <uniqueid default="true" type="imdb">tt0000001</uniqueid>
  <uniqueid type='tmdb'>12</uniqueid>
  <uniqueid type="somewhere">x</uniqueid>
  <genre>Drama</genre><genre>Mystery / Sea</genre><genre/>
  <year>2020</year>
  <actor><name>Mara Ellison</name><title>Keeper</title></actor>
</movie>"#;

    #[test]
    fn a_film_is_told_as_its_file_says() {
        let about = parsed(FILM);
        assert_eq!((about.title.as_deref(), about.year), (Some("Tide & Time"), Some(2020)));
        assert_eq!(
            about.summary.as_deref(),
            Some("A keeper waits.\nNobody comes \u{2014} <yet> &unknown;")
        );
        assert_eq!(about.genres, ["Drama", "Mystery", "Sea"]);
        assert_eq!(about.minimum_age, Some(13));
        let known: Vec<_> = about
            .identifiers
            .iter()
            .map(|(kind, value)| (kind.as_str(), value.as_str()))
            .collect();
        assert_eq!(known, [("imdb", "tt0000001"), ("tmdb", "12")]);
    }

    #[test]
    fn older_and_broken_files_tell_what_they_can() {
        let old = parsed(
            "<movie><plot><![CDATA[Fog & rain]]></plot><id>tt0000002</id><premiered>1999-05-01</premiered></movie>",
        );
        assert_eq!((old.summary.as_deref(), old.year), (Some("Fog & rain"), Some(1999)));
        assert_eq!(old.identifiers, [("imdb".to_owned(), "tt0000002".to_owned())]);
        for broken in [
            "",
            "<title>",
            "<plot",
            "<plot>never ends",
            "https://films.example/title/1",
            "<actor><actor></actor>",
        ] {
            assert_eq!(parsed(broken), About::default(), "{broken}");
        }
    }

    #[test]
    fn an_age_is_read_in_many_countries_and_never_guessed() {
        for (said, expected) in [
            ("Rated R", Some(17)),
            ("US:TV-14", Some(14)),
            ("DE:FSK 12", Some(12)),
            ("12A", Some(12)),
            ("18", Some(18)),
            ("Not Rated", None),
            ("Unrated", None),
            ("NR", None),
            ("1999", None),
        ] {
            assert_eq!(age(said), expected, "{said}");
        }
    }
}
