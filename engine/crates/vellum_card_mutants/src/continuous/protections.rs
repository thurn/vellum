//! Neighbours of what a permanent has protection from ([`Protection`]).

use vellum_card::{Comparison, Filter, Governed, Protection, Stat, StatValue, Types};

use super::super::{Neighbours, leak};

/// The same neighbours of the protection that a rule change gives a player.
pub(super) fn of_player(from: Protection) -> Neighbours<Governed> {
    (other_qualities(from).into_iter())
        .map(|from| {
            (
                format!("protection {from:?}"),
                Governed::PlayerProtection(from),
            )
        })
        .collect()
}

/// The other qualities a card could have named in the place of `from`. The quality "creatures" or
/// "Goblins" has none: that no protection at all is told apart from it is what shows it.
pub(super) fn other_qualities(from: Protection) -> Vec<Protection> {
    match from {
        Protection::MULTICOLORED => vec![Protection::MONOCOLORED],
        Protection::MONOCOLORED => {
            vec![Protection::MULTICOLORED, Protection::From(&Filter::Colored)]
        }
        Protection::From(&Filter::Stat {
            stat: Stat::ManaValue,
            cmp: cmp @ (Comparison::AtLeast | Comparison::AtMost | Comparison::Equal),
            value: StatValue::Number(n),
        }) => [n.checked_sub(1), n.checked_add(1)]
            .into_iter()
            .flatten()
            .map(|n| {
                Protection::From(leak(Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp,
                    value: StatValue::Number(n),
                }))
            })
            .collect(),
        // From everything, whoever controls it and whatever its card types.
        Protection::YOUR_OPPONENTS
        | Protection::CHOSEN_PLAYER
        | Protection::TARGET_PLAYER
        | Protection::THAT_PLAYER
        | Protection::CardTypesOf(_)
        | Protection::ManaValuesOf(_) => {
            vec![Protection::EVERYTHING]
        }
        Protection::SourceChosenColor => vec![Protection::ChosenColor],
        Protection::OutsideCommanderIdentity => vec![Protection::EVERYTHING],
        // Colorless alone, and a color alone.
        Protection::ColorlessOrChosenColor => {
            vec![Protection::COLORLESS, Protection::ChosenColor]
        }
        // Artifacts alone, and a color alone.
        Protection::ArtifactOrChosenColor => vec![
            Protection::From(&Filter::Types(Types::ARTIFACT)),
            Protection::ChosenColor,
        ],
        // From everything with a color.
        Protection::ColorsOf(_) => vec![Protection::From(&Filter::Colored)],
        // The Aura that gives it is put into its owner's graveyard where it has the quality.
        Protection::Sparing(from, _) => vec![*from],
        Protection::From(_)
        | Protection::ColorWords(_)
        | Protection::ChosenColor
        | Protection::ChosenName
        | Protection::PermanentsCastThisTurn => Vec::new(),
    }
}
