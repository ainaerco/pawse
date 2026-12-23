use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

const DAY_SECS: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmartMatch {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextField {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Genre,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextOp {
    Is,
    IsNot,
    Contains,
    NotContains,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberField {
    Year,
    Plays,
    DurationSecs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumberOp {
    Is,
    AtLeast,
    AtMost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateField {
    Added,
    LastPlayed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DateOp {
    WithinDays,
    NotWithinDays,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SmartRule {
    Text {
        field: TextField,
        op: TextOp,
        value: String,
    },
    Number {
        field: NumberField,
        op: NumberOp,
        value: i64,
    },
    Date {
        field: DateField,
        op: DateOp,
        days: u32,
    },
    Liked(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SmartSort {
    #[default]
    Artist,
    Title,
    Year,
    Duration,
    Added,
    Plays,
    LastPlayed,
    Random {
        seed: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SmartRules {
    #[serde(rename = "match")]
    pub matching: SmartMatch,
    pub rules: Vec<SmartRule>,
    pub sort: SmartSort,
    pub descending: bool,
    pub limit: Option<u32>,
}

/// What the rules can ask about one catalog track. `genres` holds lower-case keys.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct TrackFacts {
    pub id: i64,
    pub title: String,
    pub album: Option<String>,
    pub artists: Vec<String>,
    pub album_artists: Vec<String>,
    pub genres: Vec<String>,
    pub year: Option<i32>,
    pub duration_ms: Option<i64>,
    pub liked: bool,
    pub added: i64,
    pub plays: i64,
    pub last_played: Option<i64>,
}

impl SmartRules {
    /// The ids of the matching tracks in order. `facts` come in the library's
    /// display order, which is the `Artist` sort and breaks ties in the others.
    pub(crate) fn pick(&self, facts: &[TrackFacts], now: i64) -> Vec<i64> {
        let rules = self.prepared();
        let mut picked: Vec<&TrackFacts> = facts
            .iter()
            .filter(|track| self.matches(&rules, track, now))
            .collect();
        self.order(&mut picked);
        picked
            .iter()
            .take(self.limit.map_or(usize::MAX, |limit| limit as usize))
            .map(|track| track.id)
            .collect()
    }

    pub(crate) fn count(&self, facts: &[TrackFacts], now: i64) -> i64 {
        let rules = self.prepared();
        let matching = facts
            .iter()
            .filter(|track| self.matches(&rules, track, now))
            .count() as i64;
        self.limit
            .map_or(matching, |limit| matching.min(limit.into()))
    }

    pub(crate) fn asks_for(&self, wanted: TextField) -> bool {
        self.rules
            .iter()
            .any(|rule| matches!(rule, SmartRule::Text { field, .. } if *field == wanted))
    }

    fn prepared(&self) -> Vec<SmartRule> {
        self.rules
            .iter()
            .cloned()
            .map(|mut rule| {
                if let SmartRule::Text { value, .. } = &mut rule {
                    *value = value.trim().to_lowercase();
                }
                rule
            })
            .collect()
    }

    fn matches(&self, rules: &[SmartRule], track: &TrackFacts, now: i64) -> bool {
        match self.matching {
            SmartMatch::All => rules.iter().all(|rule| rule.matches(track, now)),
            SmartMatch::Any => {
                rules.is_empty() || rules.iter().any(|rule| rule.matches(track, now))
            }
        }
    }

    fn order(&self, tracks: &mut [&TrackFacts]) {
        let desc = self.descending;
        match self.sort {
            SmartSort::Artist if desc => tracks.reverse(),
            SmartSort::Artist => {}
            SmartSort::Title => {
                let flip = |order: Ordering| if desc { order.reverse() } else { order };
                let mut keyed: Vec<(String, &TrackFacts)> = tracks
                    .iter()
                    .map(|t| (t.title.to_lowercase(), *t))
                    .collect();
                keyed.sort_by(|a, b| flip(a.0.cmp(&b.0)));
                for (slot, (_, track)) in tracks.iter_mut().zip(keyed) {
                    *slot = track;
                }
            }
            SmartSort::Year => sort_known(tracks, desc, |t| t.year.map(i64::from)),
            SmartSort::Duration => sort_known(tracks, desc, |t| t.duration_ms),
            SmartSort::Added => sort_known(tracks, desc, |t| Some(t.added)),
            SmartSort::Plays => sort_known(tracks, desc, |t| Some(t.plays)),
            SmartSort::LastPlayed => sort_known(tracks, desc, |t| t.last_played),
            SmartSort::Random { seed } => tracks.sort_by_key(|t| scatter(seed, t.id)),
        }
    }
}

impl SmartRule {
    fn matches(&self, track: &TrackFacts, now: i64) -> bool {
        match self {
            SmartRule::Text { field, op, value } => match op {
                TextOp::Is => track.any_text(*field, |text| text == value),
                TextOp::IsNot => !track.any_text(*field, |text| text == value),
                TextOp::Contains => track.any_text(*field, |text| text.contains(value)),
                TextOp::NotContains => !track.any_text(*field, |text| text.contains(value)),
            },
            SmartRule::Number { field, op, value } => {
                let known = match field {
                    NumberField::Year => track.year.map(i64::from),
                    NumberField::Plays => Some(track.plays),
                    NumberField::DurationSecs => track.duration_ms.map(|ms| ms / 1000),
                };
                known.is_some_and(|known| match op {
                    NumberOp::Is => known == *value,
                    NumberOp::AtLeast => known >= *value,
                    NumberOp::AtMost => known <= *value,
                })
            }
            SmartRule::Date { field, op, days } => {
                let at = match field {
                    DateField::Added => Some(track.added),
                    DateField::LastPlayed => track.last_played,
                };
                let within = at.is_some_and(|at| at >= now - i64::from(*days) * DAY_SECS);
                match op {
                    DateOp::WithinDays => within,
                    DateOp::NotWithinDays => !within,
                }
            }
            SmartRule::Liked(liked) => track.liked == *liked,
        }
    }
}

impl TrackFacts {
    fn any_text(&self, field: TextField, test: impl Fn(&str) -> bool) -> bool {
        let lower = |text: &String| test(text.trim().to_lowercase().as_str());
        match field {
            TextField::Title => lower(&self.title),
            TextField::Album => self.album.as_ref().is_some_and(lower),
            TextField::Artist => self.artists.iter().any(lower),
            TextField::AlbumArtist => self.album_artists.iter().any(lower),
            TextField::Genre => self.genres.iter().any(|genre| test(genre)),
        }
    }
}

/// Stable, with unknown values last in both directions.
fn sort_known(tracks: &mut [&TrackFacts], desc: bool, key: impl Fn(&TrackFacts) -> Option<i64>) {
    tracks.sort_by(|a, b| match (key(a), key(b)) {
        (Some(a), Some(b)) if desc => b.cmp(&a),
        (Some(a), Some(b)) => a.cmp(&b),
        (a, b) => b.is_some().cmp(&a.is_some()),
    });
}

/// SplitMix64: the same seed keeps the same order, and a new track only slots in.
fn scatter(seed: u64, id: i64) -> u64 {
    let mut z = seed ^ (id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    const NOW: i64 = 1_000 * DAY_SECS;

    fn track(id: i64) -> TrackFacts {
        TrackFacts {
            id,
            title: format!("Track {id}"),
            ..Default::default()
        }
    }

    fn pneuma() -> TrackFacts {
        TrackFacts {
            title: "Pneuma".into(),
            album: Some("Fear Inoculum".into()),
            artists: vec!["Tool".into(), "Guest".into()],
            album_artists: vec!["Tool".into()],
            genres: vec!["progressive metal".into(), "rock".into()],
            year: Some(2019),
            duration_ms: Some(713_900),
            liked: true,
            added: NOW - 10 * DAY_SECS,
            plays: 3,
            last_played: Some(NOW - 2 * DAY_SECS),
            ..track(1)
        }
    }

    fn text(field: TextField, op: TextOp, value: &str) -> SmartRule {
        SmartRule::Text {
            field,
            op,
            value: value.into(),
        }
    }

    fn number(field: NumberField, op: NumberOp, value: i64) -> SmartRule {
        SmartRule::Number { field, op, value }
    }

    fn date(field: DateField, op: DateOp, days: u32) -> SmartRule {
        SmartRule::Date { field, op, days }
    }

    fn ids(rules: SmartRules, facts: &[TrackFacts]) -> Vec<i64> {
        let picked = rules.pick(facts, NOW);
        assert_eq!(rules.count(facts, NOW), picked.len() as i64);
        picked
    }

    #[rstest]
    #[case::title_ignores_case(text(TextField::Title, TextOp::Is, " pNEUMA "), true)]
    #[case::title_part_is_not_the_title(text(TextField::Title, TextOp::Is, "neum"), false)]
    #[case::second_artist(text(TextField::Artist, TextOp::Is, "guest"), true)]
    #[case::is_not_looks_at_every_artist(text(TextField::Artist, TextOp::IsNot, "guest"), false)]
    #[case::guest_is_no_album_artist(text(TextField::AlbumArtist, TextOp::Is, "Guest"), false)]
    #[case::album_contains(text(TextField::Album, TextOp::Contains, "INOC"), true)]
    #[case::album_not_contains(text(TextField::Album, TextOp::NotContains, "inoc"), false)]
    #[case::genre_is_whole(text(TextField::Genre, TextOp::Is, "Metal"), false)]
    #[case::genre(text(TextField::Genre, TextOp::Is, "Rock"), true)]
    #[case::genre_contains(text(TextField::Genre, TextOp::Contains, "Metal"), true)]
    #[case::year_from(number(NumberField::Year, NumberOp::AtLeast, 2019), true)]
    #[case::year_to(number(NumberField::Year, NumberOp::AtMost, 2018), false)]
    #[case::whole_seconds(number(NumberField::DurationSecs, NumberOp::Is, 713), true)]
    #[case::plays(number(NumberField::Plays, NumberOp::AtLeast, 4), false)]
    #[case::added(date(DateField::Added, DateOp::WithinDays, 10), true)]
    #[case::added_before(date(DateField::Added, DateOp::WithinDays, 9), false)]
    #[case::played_lately(date(DateField::LastPlayed, DateOp::NotWithinDays, 30), false)]
    #[case::liked(SmartRule::Liked(true), true)]
    #[case::not_liked(SmartRule::Liked(false), false)]
    fn a_rule_reads_its_field(#[case] rule: SmartRule, #[case] matches: bool) {
        let rules = SmartRules {
            rules: vec![rule],
            ..Default::default()
        };
        assert_eq!(!ids(rules, &[pneuma()]).is_empty(), matches);
    }

    #[rstest]
    #[case::unknown_year(number(NumberField::Year, NumberOp::AtMost, 3000), false)]
    #[case::unknown_length(number(NumberField::DurationSecs, NumberOp::AtLeast, 0), false)]
    #[case::never_played_is_zero(number(NumberField::Plays, NumberOp::Is, 0), true)]
    #[case::never_played_lately(date(DateField::LastPlayed, DateOp::WithinDays, 9999), false)]
    #[case::never_played_is_forgotten(date(DateField::LastPlayed, DateOp::NotWithinDays, 1), true)]
    #[case::no_genre_is_not_rock(text(TextField::Genre, TextOp::IsNot, "rock"), true)]
    #[case::no_album_contains_nothing(text(TextField::Album, TextOp::Contains, ""), false)]
    fn a_missing_value(#[case] rule: SmartRule, #[case] matches: bool) {
        let rules = SmartRules {
            rules: vec![rule],
            ..Default::default()
        };
        assert_eq!(!ids(rules, &[track(1)]).is_empty(), matches);
    }

    #[rstest]
    #[case(SmartMatch::All, vec![1])]
    #[case(SmartMatch::Any, vec![1, 2, 3])]
    fn rules_combine(#[case] matching: SmartMatch, #[case] expected: Vec<i64>) {
        let liked = TrackFacts {
            liked: true,
            ..track(2)
        };
        let played = TrackFacts {
            plays: 9,
            ..track(3)
        };
        let rules = SmartRules {
            matching,
            rules: vec![
                SmartRule::Liked(true),
                number(NumberField::Plays, NumberOp::AtLeast, 1),
            ],
            ..Default::default()
        };
        assert_eq!(ids(rules, &[pneuma(), liked, played, track(4)]), expected);
    }

    #[rstest]
    #[case(SmartMatch::All)]
    #[case(SmartMatch::Any)]
    fn no_rules_mean_every_track(#[case] matching: SmartMatch) {
        let rules = SmartRules {
            matching,
            ..Default::default()
        };
        assert_eq!(ids(rules, &[track(2), track(1)]), vec![2, 1]);
    }

    #[rstest]
    #[case::artist(SmartSort::Artist, false, vec![1, 2, 3, 4])]
    #[case::artist_desc(SmartSort::Artist, true, vec![4, 3, 2, 1])]
    #[case::title(SmartSort::Title, false, vec![3, 2, 1, 4])]
    #[case::year(SmartSort::Year, false, vec![2, 4, 1, 3])]
    #[case::year_desc(SmartSort::Year, true, vec![1, 2, 4, 3])]
    #[case::never_played_last(SmartSort::LastPlayed, false, vec![4, 1, 2, 3])]
    #[case::never_played_last_desc(SmartSort::LastPlayed, true, vec![1, 4, 2, 3])]
    fn tracks_are_sorted_with_unknown_values_last(
        #[case] sort: SmartSort,
        #[case] descending: bool,
        #[case] expected: Vec<i64>,
    ) {
        let row = |id, title: &str, year, last_played| TrackFacts {
            title: title.into(),
            year,
            last_played,
            ..track(id)
        };
        let facts = [
            row(1, "c", Some(2000), Some(200)),
            row(2, "B", Some(1990), None),
            row(3, "a", None, None),
            row(4, "d", Some(1990), Some(100)),
        ];
        let rules = SmartRules {
            sort,
            descending,
            ..Default::default()
        };
        assert_eq!(ids(rules, &facts), expected);
    }

    #[test]
    fn the_limit_cuts_after_the_sort() {
        let facts: Vec<TrackFacts> = (1..=5)
            .map(|id| TrackFacts {
                plays: id,
                ..track(id)
            })
            .collect();
        let rules = SmartRules {
            sort: SmartSort::Plays,
            descending: true,
            limit: Some(2),
            ..Default::default()
        };
        assert_eq!(ids(rules, &facts), vec![5, 4]);
    }

    #[test]
    fn a_random_order_holds_for_its_seed_and_as_tracks_come_and_go() {
        let facts: Vec<TrackFacts> = (1..=50).map(track).collect();
        let random = |seed| SmartRules {
            sort: SmartSort::Random { seed },
            ..Default::default()
        };
        let order = ids(random(7), &facts);
        assert_eq!(ids(random(7), &facts), order);
        assert_ne!(ids(random(8), &facts), order);
        assert_ne!(order, (1..=50).collect::<Vec<i64>>());

        let fewer: Vec<TrackFacts> = facts.iter().filter(|t| t.id != 9).cloned().collect();
        let kept: Vec<i64> = order.into_iter().filter(|id| *id != 9).collect();
        assert_eq!(ids(random(7), &fewer), kept);
    }

    #[test]
    fn rules_have_a_fixed_stored_form() {
        let rules = SmartRules {
            matching: SmartMatch::Any,
            rules: vec![
                text(TextField::AlbumArtist, TextOp::NotContains, "x"),
                number(NumberField::DurationSecs, NumberOp::AtMost, 60),
                date(DateField::LastPlayed, DateOp::NotWithinDays, 30),
                SmartRule::Liked(true),
            ],
            sort: SmartSort::Random { seed: u64::MAX },
            descending: false,
            limit: Some(25),
        };
        let stored = r#"{"match":"any","rules":[{"text":{"field":"album_artist","op":"not_contains","value":"x"}},{"number":{"field":"duration_secs","op":"at_most","value":60}},{"date":{"field":"last_played","op":"not_within_days","days":30}},{"liked":true}],"sort":{"random":{"seed":18446744073709551615}},"descending":false,"limit":25}"#;
        assert_eq!(serde_json::to_string(&rules).unwrap(), stored);
        assert_eq!(serde_json::from_str::<SmartRules>(stored).unwrap(), rules);
    }

    #[rstest]
    #[case::rule(r#"{"rules":[{"mood":"calm"}]}"#)]
    #[case::setting(r#"{"limit_minutes":60}"#)]
    fn rules_from_a_newer_version_are_refused_not_widened(#[case] stored: &str) {
        assert!(serde_json::from_str::<SmartRules>(stored).is_err());
    }
}
