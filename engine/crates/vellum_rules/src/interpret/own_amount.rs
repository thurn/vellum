//! Amounts that a condition reads without an interpreter scene.
//!
//! Implements: none. Reads printed numbers and the sizes of a player's own zones.

use vellum_card::{Amount, Objects, Players, Zone};

use crate::filter::Filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, ZoneKey};

/// The value of `amount` for the player `you`, where it is a printed number or the number
/// of cards in a zone of their own; none for any other. Counts have the same width as in
/// `Scene::value`.
#[inline]
pub(super) fn own_amount<L: Layout>(s: &State<L>, you: Seat, amount: Amount) -> Option<i64> {
    match amount {
        Amount::Fixed(n) => Some(i64::from(n)),
        Amount::Count(&Objects::All {
            zone: zone @ (Zone::Library | Zone::Hand | Zone::Graveyard),
            filter: Filter::Whose(&Players::You),
        }) => {
            let cards = s.zone(ZoneKey::Of(you, zone));
            Some(vellum_kernel::Number::to_i64(s.count_objects(cards)))
        }
        Amount::X
        | Amount::ThatMany
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::Count(_)
        | Amount::Times(..)
        | Amount::DividedBy { .. }
        | Amount::Half { .. }
        | Amount::Plus(..)
        | Amount::Difference(..)
        | Amount::Sum(..)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::Blockers { .. }
        | Amount::Divided { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::ManaValue(_)
        | Amount::ColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::AtMost(..)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::StartingLife(_)
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::ModesChosen
        | Amount::TimesReplicated
        | Amount::TimesKicked
        | Amount::ColorsSpent
        | Amount::ManaSpent(_)
        | Amount::Greatest(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => None,
    }
}
