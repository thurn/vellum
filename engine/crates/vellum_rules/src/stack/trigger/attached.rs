//! How many permanents were attached to one that dies, for "whenever an enchanted creature dies,
//! draw a card for each Aura you controlled that was attached to it"
//! ([`vellum_card::Amount::WereAttached`]).
//!
//! Implements: none. The trigger module declares the rules of triggers that look back (CR 603.10).

use vellum_kernel::Number as _;

use super::ability;
use crate::card::Words;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AbilityRef, State, TriggeredAbility};
use crate::table::GameTable;

/// The number `of`, an ability that triggers on the permanent in `left` dying, keeps of what is
/// attached to it, or of the permanents on the battlefield ([`vellum_card::Amount::WerePermanents`]), or `None` if it asks for none. Nothing has left the battlefield yet, so an Aura
/// that dies in the same event counts, and each is what it was and under whose control it was just
/// before the event (see [CR 603.10]): "the game “looks back in time” to determine if those
/// abilities trigger, using the existence of those abilities and the appearance of objects
/// immediately prior to the event."
///
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
#[cold]
#[inline(never)]
pub(super) fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    left: L::Slot,
    words: &Words,
) -> Result<Option<L::Count>, Full> {
    let Some((filter, attached)) = ability(t, of).counts_as_it_left() else {
        return Ok(None);
    };
    let you = of.controller.seat();
    let count = (s.battlefield().iter())
        .filter(|&&slot| {
            (!attached || s.object(slot).attached_to() == Some(left))
                && filter.matches(s, t, slot, you, words)
        })
        .count();
    let count = i64::try_from(count).ok().and_then(L::Count::try_from_i64);
    count.map(Some).ok_or_else(Full::here)
}
