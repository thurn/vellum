//! One-shot effects (see [CR 610](https://yawgatog.com/resources/magic-rules/#R610)): those that
//! move an object "until" an event, which a second one then undoes (CR 610.3).
//!
//! Implements: CR 610.3

use vellum_card::Objects;
use vellum_kernel::reference::Permanent;

use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::state::{Link, Memo, ObjectMarks, ObjectRef, Zone};
use crate::zones;

/// Exiles a permanent until `until`, another permanent, leaves the battlefield
/// ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): "Some one-shot effects
/// cause an object to change zones 'until' a specified event occurs. A second one-shot
/// effect is created immediately after the specified event. This second one-shot effect
/// returns the object to its previous zone." The move that takes `until` off the battlefield
/// makes that second effect ([`crate::replacement::event`]).
///
/// [CR 610.3b](https://yawgatog.com/resources/magic-rules/#R6103b): "If a resolving
/// triggered ability creates the initial one-shot effect that causes the object to change
/// zones, and the specified event has already occurred before that one-shot effect would
/// occur but after that ability triggered, the object doesn't move."
pub fn exile_until_leaves<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    until: ObjectRef<L>,
) -> Result<(), Full> {
    // A phased-out `until` has not left the battlefield (see CR 702.26d), so the event has not
    // occurred; a phased-out `object` can't be exiled (see CR 702.26b).
    let until_stays = game.state.current(until).is_some()
        && game.state.object(until.slot).zone() == Zone::Battlefield;
    if !until_stays || game.state.permanent(object.into()).is_none() {
        return Ok(());
    }
    zones::move_to(game, object.into(), Zone::Exile, Reason::Exile)?;
    if game.state.object(object.slot()).zone() == Zone::Exile {
        (game.state).remember(object.slot(), Memo::ExiledUntil(Link::to(until)))?;
    }
    Ok(())
}

/// Exiles `card`, a card in a hand, until `until`, a permanent, leaves the battlefield
/// ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)), when it returns to its owner's
/// hand: "This second one-shot effect returns the object to its previous zone." The card keeps the
/// zone as a mark ([`ObjectMarks::RETURNS_TO_HAND`]), which the return reads. As with a permanent
/// ([`exile_until_leaves`]), it doesn't move if `until` has already left.
#[cold]
#[inline(never)]
fn exile_card_until_leaves<L: Layout>(
    game: &mut Game<'_, L>,
    card: L::Slot,
    until: ObjectRef<L>,
) -> Result<(), Full> {
    let until_stays = game.state.current(until).is_some()
        && game.state.object(until.slot).zone() == Zone::Battlefield;
    if !until_stays {
        return Ok(());
    }
    let card = game.state.object_ref(card);
    zones::move_to(game, card, Zone::Exile, Reason::Exile)?;
    if game.state.object(card.slot).zone() == Zone::Exile {
        (game.state).remember(card.slot, Memo::ExiledUntil(Link::to(until)))?;
        (game.state).mark(card.slot, ObjectMarks::RETURNS_TO_HAND)?;
    }
    Ok(())
}

/// [`Effect::ExileUntilThisLeaves`](vellum_card::Effect::ExileUntilThisLeaves): "Exile
/// [objects] until this leaves the battlefield" (CR 610.3), each permanent in the order they
/// entered the battlefield, and each card in a hand, as "You may exile a nonland card from it until
/// this creature leaves the battlefield" says of a hand. The outcome is the objects exiled.
///
/// An ability with no source, such as an emblem's, does nothing here
/// ([`Resolution::needed_source`](crate::resolution::Resolution::needed_source)).
pub(crate) fn exile_until_this_leaves_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let named = run.scene().objects(objects);
    let permanents = run.state().permanents_in(named);
    let held = named.filter(|slot| run.state().object(slot).zone() == Zone::Hand);
    if !held.is_empty() {
        run.remember(named)?;
        for &slot in run.in_game_order(held)?.iter() {
            exile_card_until_leaves(run.game(), slot, source)?;
        }
        return run.now_exiled(held);
    }
    run.remember(permanents.slots())?;
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        exile_until_leaves(run.game(), object, source)?;
    }
    run.now_exiled(permanents.slots())?;
    Ok(run.left_the_battlefield(permanents.slots()))
}
