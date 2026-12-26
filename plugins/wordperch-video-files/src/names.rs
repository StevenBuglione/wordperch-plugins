const LONGEST_TITLE: usize = 300;
const FIRST_FILM: u16 = 1880;
const LAST_YEAR: u16 = 2100;
const IDENTIFIERS: [(&str, &str); 7] = [
    ("imdbid", "imdb"),
    ("imdb", "imdb"),
    ("tmdbid", "tmdb"),
    ("tmdb", "tmdb"),
    ("tvdbid", "tvdb"),
    ("tvdb", "tvdb"),
    ("wikidata", "wikidata"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Extra {
    Trailer,
    Teaser,
    Featurette,
    Interview,
    BehindTheScenes,
    DeletedScene,
    Other,
}

const EXTRA_FOLDERS: [(&str, Extra); 13] = [
    ("trailers", Extra::Trailer),
    ("trailer", Extra::Trailer),
    ("teasers", Extra::Teaser),
    ("featurettes", Extra::Featurette),
    ("interviews", Extra::Interview),
    ("behind the scenes", Extra::BehindTheScenes),
    ("deleted scenes", Extra::DeletedScene),
    ("extras", Extra::Other),
    ("other", Extra::Other),
    ("scenes", Extra::Other),
    ("shorts", Extra::Other),
    ("sample", Extra::Other),
    ("samples", Extra::Other),
];

const EXTRA_ENDINGS: [(&str, Extra); 10] = [
    ("trailer", Extra::Trailer),
    ("teaser", Extra::Teaser),
    ("featurette", Extra::Featurette),
    ("interview", Extra::Interview),
    ("behindthescenes", Extra::BehindTheScenes),
    ("deleted", Extra::DeletedScene),
    ("deletedscene", Extra::DeletedScene),
    ("scene", Extra::Other),
    ("short", Extra::Other),
    ("sample", Extra::Other),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) title: String,
    pub(crate) year: Option<u16>,
    pub(crate) identifiers: Vec<(String, String)>,
}

impl Name {
    pub(crate) fn sure(&self) -> bool {
        self.year.is_some() || !self.identifiers.is_empty()
    }

    pub(crate) fn key(&self) -> String {
        let title = self.title.to_lowercase();
        format!(
            "{title}|{}",
            self.year.map_or_else(String::new, |year| year.to_string())
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Episode {
    pub(crate) series: String,
    pub(crate) season: u32,
    pub(crate) number: u32,
    pub(crate) last: Option<u32>,
    pub(crate) title: String,
}

fn tidy(text: &str) -> String {
    let dotted = !text.contains(' ');
    let words = text.split(|letter: char| letter.is_whitespace() || letter == '_' || (dotted && letter == '.'));
    let text = words.filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ");
    let text = text.trim_matches(|letter: char| letter == '-' || letter.is_whitespace());
    text.chars().take(LONGEST_TITLE).collect()
}

pub(crate) fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

pub(crate) fn year(text: &str) -> Option<u16> {
    let year = text.trim();
    (year.len() == 4)
        .then(|| year.parse().ok())
        .flatten()
        .filter(|year| (FIRST_FILM..=LAST_YEAR).contains(year))
}

pub(crate) fn identifier(tag: &str) -> Option<(String, String)> {
    let (kind, value) = tag.split_once(['-', '='])?;
    let (_, kind) = IDENTIFIERS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(kind.trim()))?;
    let value = value.trim();
    let number = match *kind {
        "imdb" => value.strip_prefix("tt")?,
        "wikidata" => value.strip_prefix('Q')?,
        _ => value,
    };
    let good = (1..=12).contains(&number.len()) && number.bytes().all(|digit| digit.is_ascii_digit());
    good.then(|| ((*kind).to_owned(), value.to_owned()))
}

fn bracketed(text: &str, open: char, close: char) -> Vec<(usize, &str)> {
    let starts = text.match_indices(open);
    let inside = starts.filter_map(|(at, _)| {
        let rest = text.get(at + 1..)?;
        let end = rest.find(close)?;
        Some((at, rest.get(..end)?))
    });
    inside.collect()
}

pub(crate) fn name(text: &str) -> Name {
    let years = bracketed(text, '(', ')');
    let dated = years
        .into_iter()
        .rev()
        .find_map(|(at, inside)| Some((at, year(inside)?)));
    let tags = [('[', ']'), ('{', '}')].map(|(open, close)| bracketed(text, open, close));
    let mut identifiers: Vec<(String, String)> = Vec::new();
    for (_, tag) in tags.iter().flatten() {
        identifiers.extend(identifier(tag).filter(|one| !identifiers.contains(one)));
    }
    let ends = tags.iter().flatten().map(|(at, _)| *at);
    let end = ends.chain(dated.map(|(at, _)| at)).filter(|at| *at > 0).min();
    let title = tidy(end.and_then(|end| text.get(..end)).unwrap_or(text));
    Name {
        title: if title.is_empty() { tidy(text) } else { title },
        year: dated.map(|(_, year)| year),
        identifiers,
    }
}

fn number(text: &str) -> Option<(u32, &str)> {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let (number, rest) = text.split_at_checked(digits)?;
    (1..=4).contains(&digits).then_some(())?;
    Some((number.parse().ok()?, rest))
}

fn marked(text: &str, mark: char) -> Option<(u32, &str)> {
    let first = text.chars().next()?;
    first.eq_ignore_ascii_case(&mark).then_some(())?;
    number(text.get(1..)?)
}

pub(crate) fn episode(stem: &str) -> Option<Episode> {
    let starts = stem.char_indices().filter(|(at, letter)| {
        let before = stem.get(..*at).and_then(|before| before.chars().next_back());
        letter.eq_ignore_ascii_case(&'s') && !before.is_some_and(char::is_alphanumeric)
    });
    starts.into_iter().find_map(|(at, _)| {
        let (season, rest) = marked(stem.get(at..)?, 's')?;
        let (first, mut rest) = marked(rest.trim_start_matches(['.', ' ', '_']), 'e')?;
        let mut last = None;
        while let Some((next, after)) = marked(rest.trim_start_matches('-'), 'e') {
            (last, rest) = (Some(next), after);
        }
        Some(Episode {
            series: name(stem.get(..at)?).title,
            season,
            number: first,
            last: last.filter(|last| *last > first),
            title: name(rest).title,
        })
    })
}

pub(crate) fn is_season(folder: &str) -> bool {
    let folder = folder.trim().to_lowercase();
    let numbered = ["season", "series", "s"].iter().any(|word| {
        let rest = folder.strip_prefix(word).map(str::trim);
        rest.is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|digit| digit.is_ascii_digit()))
    });
    numbered || folder == "specials"
}

pub(crate) fn extra_folder(folder: &str) -> Option<Extra> {
    let found = EXTRA_FOLDERS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(folder.trim()));
    found.map(|(_, extra)| *extra)
}

pub(crate) fn extra_ending(stem: &str) -> Option<(&str, Extra)> {
    EXTRA_ENDINGS.iter().find_map(|(ending, extra)| {
        let at = stem.len().checked_sub(ending.len())?;
        let (before, end) = stem.split_at_checked(at)?;
        end.eq_ignore_ascii_case(ending).then_some(())?;
        if before.is_empty() {
            return Some(("", *extra));
        }
        let of = before.strip_suffix(['-', '.', '_'])?;
        Some((of.trim_end(), *extra))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(title: &str, year: Option<u16>, identifiers: &[(&str, &str)]) -> Name {
        let identifiers = identifiers
            .iter()
            .map(|(kind, value)| ((*kind).to_owned(), (*value).to_owned()));
        Name {
            title: title.to_owned(),
            year,
            identifiers: identifiers.collect(),
        }
    }

    #[test]
    fn a_name_gives_a_title_a_year_and_identifiers() {
        for (text, expected) in [
            ("Tide (2020)", named("Tide", Some(2020), &[])),
            (
                "Tide (2020) [imdbid-tt0000001]",
                named("Tide", Some(2020), &[("imdb", "tt0000001")]),
            ),
            (
                "Tide {tmdb-12} (2020) - 4K",
                named("Tide", Some(2020), &[("tmdb", "12")]),
            ),
            ("Tide (Part Two) (2020)", named("Tide (Part Two)", Some(2020), &[])),
            ("2020 (2019)", named("2020", Some(2019), &[])),
            ("The.Harbour_Light", named("The Harbour Light", None, &[])),
            ("Dr. Vale", named("Dr. Vale", None, &[])),
            ("Tide [imdbid-0001] [1080p]", named("Tide", None, &[])),
            ("(2020)", named("(2020)", Some(2020), &[])),
            ("Ébène (1999)", named("Ébène", Some(1999), &[])),
        ] {
            assert_eq!(name(text), expected, "{text}");
        }
    }

    #[test]
    fn an_episode_says_its_season_and_numbers() {
        let of = |series: &str, season, number, last, title: &str| {
            Some(Episode {
                series: series.to_owned(),
                season,
                number,
                last,
                title: title.to_owned(),
            })
        };
        assert_eq!(episode("Harbour S01E02 - Fog"), of("Harbour", 1, 2, None, "Fog"));
        assert_eq!(episode("harbour.s1e2e3"), of("harbour", 1, 2, Some(3), ""));
        assert_eq!(episode("S00E10-E12"), of("", 0, 10, Some(12), ""));
        assert_eq!(episode("Harbours01e02"), None);
        assert_eq!(episode("Seven Seas"), None);
        assert_eq!(episode("Île S2 E4"), of("Île", 2, 4, None, ""));
    }

    #[test]
    fn extras_are_known_by_their_folder_or_ending() {
        assert_eq!(extra_folder("Trailers"), Some(Extra::Trailer));
        assert_eq!(extra_folder("Tide (2020)"), None);
        assert_eq!(
            extra_ending("Tide (2020)-trailer"),
            Some(("Tide (2020)", Extra::Trailer))
        );
        assert_eq!(extra_ending("trailer"), Some(("", Extra::Trailer)));
        assert_eq!(extra_ending("The Trailer"), None);
        assert_eq!(extra_ending("île"), None);
        assert!(is_season("Season 01") && is_season("Specials") && is_season("S2"));
        assert!(!is_season("Seven") && !is_season("Season"));
    }
}
