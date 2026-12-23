use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use music_library::{AlbumSearchEntry, AlbumShelf, AlbumSummary, HistoryEntry, Track};
use nucleo_matcher::Matcher;

use crate::fuzzy::fuzzy_scored;

pub(crate) const HISTORY_LIMIT: usize = 5000;
pub(crate) const SHELF_LIMIT: usize = 40;
/// A search has to reach past the albums a shelf shows.
pub(crate) const WHOLE_SHELF: usize = u32::MAX as usize;
pub(crate) const WINDOW_DAYS: u32 = 90;
const WINDOW_SECS: u64 = WINDOW_DAYS as u64 * 24 * 60 * 60;
const FORGOTTEN_MIN_LISTENS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShelfKind {
    RecentlyPlayed,
    RecentlyAdded,
    MostPlayed,
    Forgotten,
}

impl ShelfKind {
    const ALL: [ShelfKind; 4] = [
        ShelfKind::RecentlyPlayed,
        ShelfKind::RecentlyAdded,
        ShelfKind::MostPlayed,
        ShelfKind::Forgotten,
    ];

    fn query(self, now: u64) -> AlbumShelf {
        let window_start = now.saturating_sub(WINDOW_SECS);
        match self {
            ShelfKind::RecentlyPlayed => AlbumShelf::RecentlyPlayed,
            ShelfKind::RecentlyAdded => AlbumShelf::RecentlyAdded,
            ShelfKind::MostPlayed => AlbumShelf::MostPlayed {
                since: window_start,
            },
            ShelfKind::Forgotten => AlbumShelf::Forgotten {
                before: window_start,
                min_listens: FORGOTTEN_MIN_LISTENS,
            },
        }
    }
}

pub(crate) struct Ranked {
    pub(crate) kind: ShelfKind,
    pub(crate) albums: Vec<AlbumSummary>,
}

pub(crate) fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// All four shelves in page order, the empty ones too.
pub(crate) fn load_shelves(
    now: u64,
    mut read: impl FnMut(AlbumShelf) -> Vec<AlbumSummary>,
) -> Vec<Ranked> {
    ShelfKind::ALL
        .into_iter()
        .map(|kind| Ranked {
            kind,
            albums: read(kind.query(now)),
        })
        .collect()
}

pub(crate) fn album_scores(
    matcher: &mut Matcher,
    filter: &str,
    entries: &[AlbumSearchEntry],
) -> HashMap<i64, u32> {
    fuzzy_scored(
        matcher,
        filter,
        entries
            .iter()
            .map(|entry| (entry.album_id, entry.haystack.as_str())),
    )
    .into_iter()
    .collect()
}

/// A search puts the best match first, since a shelf shows only its first few albums;
/// equal matches keep the shelf's own order.
pub(crate) fn shelf_picks<'a>(
    albums: &'a [AlbumSummary],
    scores: Option<&HashMap<i64, u32>>,
) -> Vec<&'a AlbumSummary> {
    let mut picks: Vec<&AlbumSummary> = match scores {
        None => albums.iter().take(SHELF_LIMIT).collect(),
        Some(scores) => {
            let mut found: Vec<_> = albums
                .iter()
                .filter_map(|album| Some((*scores.get(&album.id)?, album)))
                .collect();
            found.sort_by_key(|(score, _)| Reverse(*score));
            found.into_iter().map(|(_, album)| album).collect()
        }
    };
    picks.truncate(SHELF_LIMIT);
    picks
}

pub(crate) fn queue_order(ids: &[i64], clicked: usize) -> (Vec<usize>, usize) {
    let mut seen = HashSet::with_capacity(ids.len());
    let after: Vec<usize> = (clicked..ids.len())
        .filter(|&ix| seen.insert(ids[ix]))
        .collect();
    let mut order: Vec<usize> = (0..clicked).filter(|&ix| seen.insert(ids[ix])).collect();
    let index = order.len();
    order.extend(after);
    (order, index)
}

/// The queue a remote's tap makes. The row is named by its play, not its position, which
/// moves when another play is saved. `None` when the play is gone or cannot be played.
pub(crate) fn history_queue(
    history: Vec<HistoryEntry>,
    track_id: i64,
    started_at: u64,
) -> Option<(Vec<Track>, usize)> {
    let clicked = history
        .iter()
        .position(|entry| entry.track.id == track_id && entry.started_at == started_at)
        .filter(|&ix| history[ix].track.available)?;
    let ids: Vec<i64> = history.iter().map(|entry| entry.track.id).collect();
    let (order, index) = queue_order(&ids, clicked);
    let mut tracks: Vec<Option<Track>> =
        history.into_iter().map(|entry| Some(entry.track)).collect();
    let queue = order
        .into_iter()
        .filter_map(|ix| tracks[ix].take())
        .collect();
    Some((queue, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn album(id: i64) -> AlbumSummary {
        AlbumSummary {
            id,
            title: id.to_string(),
            year: None,
            cover_art_id: None,
            artist_name: String::new(),
            artist_id: None,
        }
    }

    fn picked(albums: &[AlbumSummary], scores: Option<&HashMap<i64, u32>>) -> Vec<i64> {
        shelf_picks(albums, scores).iter().map(|a| a.id).collect()
    }

    #[test]
    fn a_search_reaches_the_whole_shelf_best_match_first_then_shelf_order() {
        let last = SHELF_LIMIT as i64 + 10;
        let albums: Vec<_> = (1..=last).map(album).collect();
        assert_eq!(
            picked(&albums, None),
            (1..=SHELF_LIMIT as i64).collect::<Vec<_>>()
        );
        let scores = HashMap::from([(5, 50), (2, 50), (last, 90), (999, 90)]);
        assert_eq!(picked(&albums, Some(&scores)), [last, 2, 5]);
        assert!(picked(&albums, Some(&HashMap::new())).is_empty());
    }

    #[test]
    fn the_windowed_shelves_split_time_at_the_same_moment() {
        let now = 100 * 24 * 60 * 60;
        let start = 10 * 24 * 60 * 60;
        assert_eq!(
            ShelfKind::MostPlayed.query(now),
            AlbumShelf::MostPlayed { since: start }
        );
        assert_eq!(
            ShelfKind::Forgotten.query(now),
            AlbumShelf::Forgotten {
                before: start,
                min_listens: 5
            }
        );
    }

    #[rstest::rstest]
    #[case::from_the_top(0, &[0, 1, 3], 0)]
    #[case::a_repeat_plays_on_from_where_it_was_clicked(2, &[1, 2, 3], 1)]
    #[case::the_oldest(3, &[0, 1, 3], 2)]
    fn the_queue_follows_the_clicked_row_and_drops_repeats(
        #[case] clicked: usize,
        #[case] order: &[usize],
        #[case] index: usize,
    ) {
        let ids = [10, 20, 10, 30];
        assert_eq!(queue_order(&ids, clicked), (order.to_vec(), index));
    }

    fn entry(id: i64, started_at: u64, available: bool) -> HistoryEntry {
        HistoryEntry {
            track: Track {
                id,
                path: format!("/m/{id}.flac"),
                title: format!("Track {id}"),
                album_id: None,
                track_number: None,
                disc_number: 1,
                duration_ms: None,
                year: None,
                cover_art_id: None,
                start_offset_ms: 0,
                liked: false,
                bitrate: None,
                is_cue: false,
                available,
            },
            started_at,
        }
    }

    #[test]
    fn a_remote_tap_names_the_play_so_newer_plays_do_not_shift_it() {
        let history = || {
            vec![
                entry(10, 500, true),
                entry(20, 400, true),
                entry(10, 300, true),
                entry(30, 200, false),
            ]
        };
        let queue = |track_id: i64, started_at: u64| {
            history_queue(history(), track_id, started_at)
                .map(|(tracks, index)| (tracks.iter().map(|t| t.id).collect::<Vec<_>>(), index))
        };
        assert_eq!(queue(10, 500), Some((vec![10, 20, 30], 0)));
        assert_eq!(queue(10, 300), Some((vec![20, 10, 30], 1)));
        assert_eq!(queue(10, 301), None, "that play is not in the history");
        assert_eq!(queue(30, 200), None, "an unavailable track keeps the queue");
    }
}
