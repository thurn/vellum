//! The event a cycling ability raises as it is activated, which "when you cycle this card"
//! and "whenever a player cycles a card" trigger on, and whether a card is being discarded to pay
//! for that ability, which "and it wasn't cycled" asks.
//!
//! Implements: CR 702.29c

use crate::card::Ability;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Event;
use crate::stack::trigger;
use crate::state::{StackEntry, StackItem, State};
use crate::table::GameTable;

use super::steps::top;

/// Raises [`Event::Cycled`] for the ability on top of the stack, just activated, if it is a
/// cycling ability (typecycling included) whose card was discarded to pay its cost
/// ([CR 702.29c]): "'When you cycle this card' means 'When you discard this card to pay an
/// activation cost of a cycling ability.' These abilities trigger from whatever zone the card
/// winds up in after it's cycled." The event names the card where it is now, in its owner's
/// graveyard or wherever a replacement put it, and the X paid, which the trigger keeps even if
/// the cycling ability is countered. How often the player has cycled a card of that name is noted
/// first ([`State::note_cycled`]), so an ability of the card itself counts this time too. Asked
/// only in a game with a listener for cycling, or with a card that asks how often, so others pay
/// one AND. The count can leave the layer results stale, in a game with a static ability that reads
/// a count of the turn, so they are refreshed before the triggers are matched against them.
///
/// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
#[cold]
#[inline(never)]
pub(crate) fn top_cycled<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    match cycled(s, t, top(s)) {
        Some((event, player, card)) => {
            s.note_cycled(t, player, card)?;
            if (t.tally_place(
                crate::state::Count::CardsCycled,
                vellum_card::Span::ThisTurn,
            ))
            .is_some()
            {
                s.count(t, crate::state::Count::CardsCycled, player)?;
                layers::rederive(s, t)?;
            }
            trigger::match_event(s, t, &event)
        }
        None => Ok(()),
    }
}

/// The [`Event::Cycled`] that activating `entry` raises, if it is a cycling ability of a card,
/// with who cycled it and which card of the game's table it is.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the activated ability by the card and face its stack entry recorded"
)]
fn cycled<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(Event<L>, Seat, L::Card)> {
    let StackItem::Activated { of, .. } = &entry.item else {
        return None;
    };
    let source = of.source?;
    let ability = t.def(of.card).face(of.face).ability(of.ability);
    let player = of.controller.seat();
    let event = || Event::Cycled {
        player,
        card: s.object_ref(source.slot),
        x: entry.x,
    };
    ability.is_cycling().then(|| (event(), player, of.card))
}

/// Whether the move about to put the object in `slot` somewhere is its discard to pay for its own
/// cycling ability (typecycling included): what cycling a card is ([CR 702.29c]): "'When you cycle
/// this card' means 'When you discard this card to pay an activation cost of a cycling ability.'"
/// The ability is on top of the stack while its cost is paid, and names the card as the object it
/// was in the hand. Once discarded, the card is another object (see CR 400.7), so no later move of
/// it is taken for this one. Asked only of a move that a replacement with those words could
/// change.
///
/// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
#[cold]
#[inline(never)]
pub(crate) fn is_being_cycled<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.stack().last().is_some_and(|entry| {
        matches!(&entry.item, StackItem::Activated { of, .. }
            if of.source == Some(s.object_ref(slot)))
            && entry.ability_in(t).is_some_and(Ability::is_cycling)
    })
}
