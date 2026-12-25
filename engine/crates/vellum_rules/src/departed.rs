//! What a filter says of a damage source that has left, from its last-known information.
//!
//! Implements: none. Reads a filter under its callers' rules.

use vellum_card::{Filter, Subtype, Words};
use vellum_kernel::filter::Evaluate as _;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{LastKnown, State};
use crate::table::GameTable;

/// Whether `filter` accepts a source that has left, in `slot` and as `row` says it last
/// existed (see [CR 608.2h]): "if it's no longer in that zone, or if the effect has moved it
/// from a public zone to a hidden zone, the effect uses the object's last known information."
/// What a row does not keep is read from the card where it is now.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn departed_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: (L::Slot, &LastKnown<L>),
    you: Seat,
    words: &Words,
) -> bool {
    let (slot, row) = source;
    let known = &row.derived;
    let each = |&f: &Filter| departed_matches(s, t, f, source, you, words);
    match filter {
        Filter::All(filters) => filters.iter().all(each),
        Filter::AnyOf(filters) => filters.iter().any(each),
        Filter::Not(filter) => !each(filter),
        Filter::EnteredThisTurn => row.entered_this_turn(),
        Filter::Token => row.is_token(),
        // The record names the source as it was when it dealt the damage.
        Filter::DealtDamageAsSourceThisTurn => s.was_damage_source(row.object()),
        // Kept only of what a cost sacrificed (`casting::parts::record_paid`).
        Filter::Modified => row.was_modified(),
        Filter::Whose(players) => crate::filter::is_for(players, known.controller, you),
        Filter::OwnedByController => {
            (s.object(slot).owner()).is_none_or(|owner| owner == known.controller)
        }
        Filter::Types(types) => known.types.intersects(types),
        Filter::Supertypes(supertypes) => known.supertypes.intersects(supertypes),
        Filter::SubtypeWord(word) => known.subtypes.contains(t.subtypes(), word.read(words)),
        Filter::Keywords(keywords) => known.keywords.matches(keywords),
        Filter::ColorWords(colors) => known.colors.intersects(colors.read(words)),
        Filter::Colorless => known.colors.is_empty(),
        Filter::Colored => !known.colors.is_empty(),
        Filter::Multicolored => known.colors.is_multicolored(),
        Filter::Historic => Filter::is_historic(known.types, known.supertypes, || {
            known.subtypes.contains(t.subtypes(), Subtype::Saga)
        }),
        Filter::Any
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::AttackedThisCombat
        | Filter::AttackedThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::WithCounter(_)
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::OneOf(_)
        | Filter::AttachedTo(_)
        | Filter::GreatestOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::Unblocked
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::Blocking
        | Filter::Blocked
        | Filter::Chosen(_)
        | Filter::Targets { .. }
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::HasAdventure
        | Filter::Modal
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::SharesColorWithThis
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::NoAbilities => filter.matches(s, t, slot, you, words),
    }
}
