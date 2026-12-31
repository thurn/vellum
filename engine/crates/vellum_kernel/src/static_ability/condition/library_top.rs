//! "As long as the top card of your library is black": a static ability's condition on the top
//! card of a library.
//!
//! Implements: none. Says which such conditions the layers read.

use vellum_card::{Amount, Condition, Filter, Objects, Players};

use crate::static_ability::reads_printed;

/// What `condition` asks of the top card of the library of the controller of the permanent with
/// the ability, if that is what it asks and the layers can read it.
///
/// The condition is read of the card that is on top now, whether or not anyone has seen it (see
/// CR 611.3a). An empty library has no top card, so nothing is true of it. Every change of which
/// card is on top marks the layer results stale while a permanent reads it
/// ([`Inputs::LIBRARY`](crate::static_ability::Inputs::LIBRARY)), and so does a reveal, since the
/// identity of a card no player knew is settled as it is revealed ([`crate::chance`]).
pub(super) fn asked_of_top(condition: &Condition) -> Option<Filter> {
    if let Condition::CardIs(
        Objects::LibraryTop {
            players: Players::You,
            count: Amount::Fixed(1),
        },
        filter,
    ) = condition
        && reads_card(*filter)
    {
        Some(*filter)
    } else {
        None
    }
}

/// Whether `filter` asks a card in a library only for its type line or its colors, which nothing
/// but the card and the effects that reach every zone settle.
fn reads_card(filter: Filter) -> bool {
    if let Filter::Not(filter) = filter {
        reads_card(*filter)
    } else if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().all(|&filter| reads_card(filter))
    } else {
        reads_printed(filter)
            || matches!(
                filter,
                Filter::ColorWords(_)
                    | Filter::Colorless
                    | Filter::Colored
                    | Filter::ColorNotedInDraft(_)
                    | Filter::CreatureTypeNotedInDraft(_)
                    | Filter::CreatureTypeCountAtLeast(_)
                    | Filter::Multicolored
                    | Filter::ColorCount(_)
            )
    }
}

#[cfg(test)]
mod tests {
    use super::super::{inputs_read, reads_only_controller, reads_results, supported};
    use super::*;
    use crate::static_ability::Inputs;
    use vellum_card::{Colors, Types};

    const fn top(players: &'static Players, count: &'static Amount) -> Objects {
        Objects::LibraryTop { players, count }
    }

    /// The layers read the color or the type of the top card of your own library, under "not"
    /// and "and" too, and a change of that library marks their results stale.
    #[test]
    fn a_condition_on_your_top_card_is_read_and_watched() {
        const TOP: Objects = top(&Players::You, &Amount::Fixed(1));
        const BLACK: Condition = Condition::CardIs(TOP, Filter::Colors(Colors::BLACK));
        for condition in [
            BLACK,
            Condition::CardIs(TOP, Filter::Types(Types::CREATURE)),
            Condition::Not(&BLACK),
            Condition::All(&[BLACK]),
        ] {
            assert!(!condition.needs_a_resolution(), "{condition:?}");
            assert!(supported(&condition), "{condition:?}");
            assert!(reads_results(&condition), "{condition:?}");
            assert_eq!(inputs_read(&condition), Inputs::LIBRARY, "{condition:?}");
        }
        assert!(reads_only_controller(&BLACK));
    }

    /// The layers read neither another player's library, nor several cards, nor a filter that
    /// asks for more than the card says.
    #[test]
    fn other_conditions_on_a_library_are_refused() {
        const BLACK: Filter = Filter::Colors(Colors::BLACK);
        for (objects, filter) in [
            (top(&Players::EachOpponent, &Amount::Fixed(1)), BLACK),
            (top(&Players::You, &Amount::Fixed(2)), BLACK),
            (top(&Players::You, &Amount::Fixed(1)), Filter::Tapped),
        ] {
            assert!(!supported(&Condition::CardIs(objects, filter)));
        }
    }
}
