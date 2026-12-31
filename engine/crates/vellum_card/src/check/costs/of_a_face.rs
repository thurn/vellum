//! Which filters of a kind of spell are read of a face before it is cast.

use crate::filter::Filter;

/// Whether `kind` reads only what a face says of the spell it would be, so that it can be read
/// of a face before it is cast ([`crate::CastTerms::spell`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "a new filter is not read of a face until it is named here"
)]
pub(super) const fn of_a_face(kind: &Filter) -> bool {
    match kind {
        Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::Multicolored
        | Filter::ColorCount(_)
        // Its reader passes the card types of the objects the resolution names.
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        // Its reader compares the name the face would have with those the game noted.
        | Filter::SameNameAsSpellCastThisTurn
        // Its reader evaluates the amount as the offer is made.
        | Filter::Stat {
            stat: crate::Stat::ManaValue,
            cmp: crate::Comparison::Equal,
            value: crate::StatValue::Amount(_),
        }
        // "With mana value N or greater": the face's own cost answers it.
        | Filter::Stat {
            stat: crate::Stat::ManaValue,
            cmp: crate::Comparison::AtLeast,
            value: crate::StatValue::Number(_),
        }
        // "With mana value N or less": the face's own cost answers it.
        | Filter::Stat {
            stat: crate::Stat::ManaValue,
            cmp: crate::Comparison::AtMost,
            value: crate::StatValue::Number(_) | crate::StatValue::Amount(_),
        } => true,
        Filter::Not(inner) => of_a_face(inner),
        Filter::All(kinds) | Filter::AnyOf(kinds) => {
            let mut i = 0;
            while i < kinds.len() {
                if !of_a_face(&kinds[i]) {
                    return false;
                }
                i += 1;
            }
            true
        }
        _ => false,
    }
}
