//! The form's side of a rule: what a row holds while it is typed, to and from `SmartRule`.

use music_library::{
    DateField, DateOp, NumberField, NumberOp, SmartMatch, SmartRule, SmartRules, SmartSort,
    TextField, TextOp,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Text(TextField),
    Number(NumberField),
    Date(DateField),
    Liked,
}

impl Field {
    pub const ALL: [Field; 11] = [
        Field::Text(TextField::Title),
        Field::Text(TextField::Artist),
        Field::Text(TextField::Album),
        Field::Text(TextField::AlbumArtist),
        Field::Text(TextField::Genre),
        Field::Number(NumberField::Year),
        Field::Number(NumberField::DurationSecs),
        Field::Number(NumberField::Plays),
        Field::Date(DateField::LastPlayed),
        Field::Date(DateField::Added),
        Field::Liked,
    ];

    pub fn ops(self) -> &'static [Op] {
        match self {
            Field::Text(_) => &[
                Op::Text(TextOp::Is),
                Op::Text(TextOp::IsNot),
                Op::Text(TextOp::Contains),
                Op::Text(TextOp::NotContains),
            ],
            Field::Number(_) => &[
                Op::Number(NumberOp::AtLeast),
                Op::Number(NumberOp::AtMost),
                Op::Number(NumberOp::Is),
            ],
            Field::Date(_) => &[
                Op::Date(DateOp::WithinDays),
                Op::Date(DateOp::NotWithinDays),
            ],
            Field::Liked => &[Op::Liked(true), Op::Liked(false)],
        }
    }

    pub fn has_value(self) -> bool {
        self != Field::Liked
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            Field::Text(_) | Field::Liked => "",
            Field::Number(NumberField::Year) => "2000",
            Field::Number(NumberField::DurationSecs) => "3:30",
            Field::Number(NumberField::Plays) => "10",
            Field::Date(_) => "30",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Text(TextOp),
    Number(NumberOp),
    Date(DateOp),
    Liked(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDraft {
    pub field: Field,
    pub op: Op,
    pub value: String,
}

impl RuleDraft {
    pub fn of(rule: &SmartRule) -> Self {
        let (field, op, value) = match rule {
            SmartRule::Text { field, op, value } => {
                (Field::Text(*field), Op::Text(*op), value.clone())
            }
            SmartRule::Number { field, op, value } => {
                let shown = match field {
                    NumberField::DurationSecs => show_duration(*value),
                    NumberField::Year | NumberField::Plays => value.to_string(),
                };
                (Field::Number(*field), Op::Number(*op), shown)
            }
            SmartRule::Date { field, op, days } => {
                (Field::Date(*field), Op::Date(*op), days.to_string())
            }
            SmartRule::Liked(liked) => (Field::Liked, Op::Liked(*liked), String::new()),
        };
        Self { field, op, value }
    }

    /// `None` while the row is incomplete.
    pub fn rule(&self) -> Option<SmartRule> {
        let value = self.value.trim();
        match (self.field, self.op) {
            (Field::Text(field), Op::Text(op)) => (!value.is_empty()).then(|| SmartRule::Text {
                field,
                op,
                value: value.to_string(),
            }),
            (Field::Number(field), Op::Number(op)) => {
                let value = match field {
                    NumberField::DurationSecs => read_duration(value)?,
                    NumberField::Year | NumberField::Plays => value.parse::<u32>().ok()?.into(),
                };
                Some(SmartRule::Number { field, op, value })
            }
            (Field::Date(field), Op::Date(op)) => Some(SmartRule::Date {
                field,
                op,
                days: value.parse().ok().filter(|days| *days > 0)?,
            }),
            (Field::Liked, Op::Liked(liked)) => Some(SmartRule::Liked(liked)),
            _ => None,
        }
    }
}

/// Minutes, or minutes and seconds: `4`, `3:30`.
fn read_duration(text: &str) -> Option<i64> {
    let (minutes, seconds) = match text.split_once(':') {
        Some((minutes, seconds)) => (minutes, seconds.parse::<u32>().ok().filter(|s| *s < 60)?),
        None => (text, 0),
    };
    Some(i64::from(minutes.parse::<u32>().ok()?) * 60 + i64::from(seconds))
}

fn show_duration(seconds: i64) -> String {
    match seconds % 60 {
        0 => (seconds / 60).to_string(),
        rest => format!("{}:{rest:02}", seconds / 60),
    }
}

/// `None` for text that is no limit, `Some(None)` for an empty field.
pub fn read_limit(text: &str) -> Option<Option<u32>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    text.parse().ok().filter(|limit| *limit > 0).map(Some)
}

/// The direction a sort starts in: dates, years and plays with the most recent or most
/// played first.
pub fn starts_descending(sort: SmartSort) -> bool {
    matches!(
        sort,
        SmartSort::Year | SmartSort::Added | SmartSort::Plays | SmartSort::LastPlayed
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    RecentlyAdded,
    MostPlayed,
    Forgotten,
    NeverPlayed,
}

impl Template {
    pub const ALL: [Template; 4] = [
        Template::RecentlyAdded,
        Template::MostPlayed,
        Template::Forgotten,
        Template::NeverPlayed,
    ];

    pub fn rules(self) -> SmartRules {
        let plays = |op, value| SmartRule::Number {
            field: NumberField::Plays,
            op,
            value,
        };
        let (rules, sort, descending, limit) = match self {
            Template::RecentlyAdded => (
                vec![SmartRule::Date {
                    field: DateField::Added,
                    op: DateOp::WithinDays,
                    days: 30,
                }],
                SmartSort::Added,
                true,
                None,
            ),
            Template::MostPlayed => (
                vec![plays(NumberOp::AtLeast, 1)],
                SmartSort::Plays,
                true,
                Some(100),
            ),
            Template::Forgotten => (
                vec![
                    SmartRule::Liked(true),
                    SmartRule::Date {
                        field: DateField::LastPlayed,
                        op: DateOp::NotWithinDays,
                        days: 90,
                    },
                ],
                SmartSort::LastPlayed,
                false,
                None,
            ),
            Template::NeverPlayed => (
                vec![plays(NumberOp::AtMost, 0)],
                SmartSort::Artist,
                false,
                None,
            ),
        };
        SmartRules {
            matching: SmartMatch::All,
            rules,
            sort,
            descending,
            limit,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    fn draft(field: Field, value: &str) -> RuleDraft {
        RuleDraft {
            field,
            op: field.ops()[0],
            value: value.into(),
        }
    }

    #[test]
    fn every_field_and_comparison_survives_the_form() {
        for field in Field::ALL {
            for &op in field.ops() {
                let typed = RuleDraft {
                    field,
                    op,
                    value: if field.has_value() { "12" } else { "" }.into(),
                };
                let rule = typed.rule().expect("the row is complete");
                assert_eq!(RuleDraft::of(&rule), typed);
            }
        }
    }

    #[test]
    fn the_templates_survive_the_form() {
        for template in Template::ALL {
            for rule in template.rules().rules {
                assert_eq!(RuleDraft::of(&rule).rule(), Some(rule));
            }
        }
    }

    #[rstest]
    #[case::blank_text(Field::Text(TextField::Genre), "  ")]
    #[case::blank_number(Field::Number(NumberField::Plays), "")]
    #[case::words(Field::Number(NumberField::Year), "nineties")]
    #[case::negative(Field::Number(NumberField::Plays), "-1")]
    #[case::no_days(Field::Date(DateField::Added), "0")]
    #[case::seconds_past_a_minute(Field::Number(NumberField::DurationSecs), "3:75")]
    fn an_unfinished_row_is_no_rule(#[case] field: Field, #[case] value: &str) {
        assert_eq!(draft(field, value).rule(), None);
    }

    #[rstest]
    #[case("4", 240, "4")]
    #[case("3:30", 210, "3:30")]
    #[case("0:05", 5, "0:05")]
    #[case("4:00", 240, "4")]
    fn a_length_is_minutes_and_seconds(
        #[case] typed: &str,
        #[case] seconds: i64,
        #[case] shown: &str,
    ) {
        assert_eq!(read_duration(typed), Some(seconds));
        assert_eq!(show_duration(seconds), shown);
    }

    #[rstest]
    #[case("", Some(None))]
    #[case(" 25 ", Some(Some(25)))]
    #[case("0", None)]
    #[case("many", None)]
    fn a_limit_is_a_count_or_nothing(#[case] typed: &str, #[case] limit: Option<Option<u32>>) {
        assert_eq!(read_limit(typed), limit);
    }
}
