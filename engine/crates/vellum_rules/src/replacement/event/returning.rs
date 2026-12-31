//! The return of the objects exiled, and the permanents phased out, until a permanent leaves the
//! battlefield, as it leaves.
//!
//! Implements: none. The second effect of a pair that `objects::one_shot` starts (see CR 610.3).

use super::{Entry, Reason, Sink, move_batch, then_sacrifice};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement;
use crate::stack::delayed_triggers::returned;
use crate::state::{ObjectMarks, State, Zone};
use crate::table::{Capability, GameTable};

/// Brings back `waiting`, what waited for a permanent that just left the battlefield: the
/// permanents phased out until it left phase in, and the objects exiled until then return
/// ([`return_exiled`]). When one of them chooses something as it enters and this run can't stop
/// for the question, as when a state-based action or a cost took the permanent, they wait instead
/// with [`ObjectMarks::RETURNING`]. The engine's loop returns them where it can ask, before it
/// checks state-based actions again and before any player gets priority ([`return_waiting`]).
#[cold]
#[inline(never)]
pub(super) fn exiler_left<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    waiting: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let phased = waiting & s.phased_out();
    if !phased.is_empty() {
        crate::objects::phasing::phase_in_released(s, t, sink, phased)?;
    }
    // What left the game with the permanent, as its owner did, returns nowhere.
    let returning = waiting.filter(|slot| s.object(slot).zone() == Zone::Exile);
    if returning.is_empty() {
        return Ok(());
    }
    let waits = t.can(Capability::ChoosesAsEnters)
        && !sink.asking.is_open()
        && return_may_ask(s, t, returning);
    if !waits {
        return return_exiled(s, t, sink, returning);
    }
    s.wait_to_return(returning)
}

/// Does what waited for a run that can stop at a question: the sacrifices owed for permanents that
/// players put onto the battlefield ([`then_sacrifice`]), and then the return of cards from exile
/// ([`exiler_left`]). A card that can't enter stays in exile and waits no longer.
pub(crate) fn return_waiting<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    then_sacrifice::settle(s, t, sink)?;
    let waiting = s.take_returning();
    if waiting.is_empty() {
        return Ok(());
    }
    return_exiled(s, t, sink, waiting)
}

/// Whether one of `cards`, each exiled until a permanent leaves the battlefield, asks its
/// controller something as it returns to the battlefield, or may be given an ability that does
/// ([`Capability::GrantsEntryChoice`]). The caller has found that the game has a card that
/// chooses as it enters.
#[inline]
pub(crate) fn return_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
) -> bool {
    !cards.is_empty() && any_asks(s, t, cards)
}

/// [`return_may_ask`], once some card is exiled that way.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in exile returns with the face it has there"
)]
fn any_asks<L: Layout>(s: &State<L>, t: &GameTable, cards: Bitboard<L::Slot>) -> bool {
    let onto_battlefield = cards
        & !s.marked(ObjectMarks::RETURNS_TO_HAND)
        & !s.marked(ObjectMarks::RETURNS_TO_GRAVEYARD);
    let asks = |slot| replacement::face_enters_choosing_or_aura(s.copiable(slot).face(t));
    !onto_battlefield.is_empty()
        && (t.can(Capability::GrantsEntryChoice)
            || replacement::enters_as_named_copy(s, t)
            || crate::replacement::entering::takers_may_ask(s, t)
            || !onto_battlefield.filter(asks).is_empty())
}

/// Returns `returning`, objects exiled until a permanent left the battlefield, each to the zone it was exiled from (see [CR 610.3]): "This second one-shot effect returns
/// the object to its previous zone." That is the battlefield, its owner's hand for a card with
/// [`ObjectMarks::RETURNS_TO_HAND`], or their graveyard for one with
/// [`ObjectMarks::RETURNS_TO_GRAVEYARD`]. See [CR 610.3c]: "An object returned to the battlefield this
/// way returns under its owner's control unless otherwise specified."
///
/// [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
/// [CR 610.3c]: https://yawgatog.com/resources/magic-rules/#R6103c
fn return_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    returning: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // Read before the first of them moves, which ends its marks.
    let to_hand = returning & s.marked(ObjectMarks::RETURNS_TO_HAND);
    let to_graveyard = returning & s.marked(ObjectMarks::RETURNS_TO_GRAVEYARD);
    let onto_battlefield = returning & !to_hand & !to_graveyard;
    // "When an exiled card enters under your control this way" is about the cards as they are now.
    let waiting = if s.delayed().is_empty() {
        Vec::new()
    } else {
        returned::waiting_for(s, t, onto_battlefield)
    };
    for (objects, zone) in [
        (onto_battlefield, Zone::Battlefield),
        (to_hand, Zone::Hand),
        (to_graveyard, Zone::Graveyard),
    ] {
        if objects.is_empty() {
            continue;
        }
        sink.together_with_last();
        let entry = Entry::default();
        let result = move_batch(s, t, sink, objects, zone, Reason::Return, entry);
        sink.apart();
        result?;
    }
    returned::fire(s, t, &waiting)
}
