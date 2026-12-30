//! A permanent that a lasting effect exiles instead of its being put into a graveyard, and that
//! returns at the next end step ([`vellum_card::Rewrite::ExileUntilNextEndStep`]): "If a permanent
//! you control would be put into a graveyard from the battlefield this turn, exile it instead. Return
//! it to the battlefield under its owner's control at the beginning of the next end step."
//!
//! Implements: none. Finishes the moves its parent module replaces.

use vellum_card::Rewrite;
use vellum_kernel::event::ReturnedLater;

use super::{Destination, Then, lasting};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AbilityRef, LastingReplacementAt, State, TriggeredAbility, Zone};
use crate::table::GameTable;

/// Whether `offered` has the exile of another effect of the same instruction and player as `at`, two
/// copies of one spell: whichever applies, the permanent returns at the same time to the same
/// player, so there is nothing to choose (see CR 616.1).
pub(super) fn offered<L: Layout>(
    s: &State<L>,
    at: &LastingReplacementAt<L>,
    offered: &[Option<Destination<L::Slot>>],
) -> bool {
    offered.iter().flatten().any(|destination| {
        let Some(Then::Return(since)) = destination.then else {
            return false;
        };
        s.lasting_replacements().any(|other| {
            other.timestamp == since
                && other.timestamp != at.timestamp
                && other.source == at.source
                && other.player == at.player
                && (other.effect.face, other.effect.ability, other.effect.part)
                    == (at.effect.face, at.effect.ability, at.effect.part)
        })
    })
}

/// Notes that the lasting effect that began at `since` exiles the permanent in `slot`, before
/// anything of the batch moves: every card that represents it returns, those under a merged permanent
/// too, and a token does not (see CR 111.7).
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    since: u16,
) {
    let at = (s.lasting_replacements())
        .find(|at| at.timestamp == since)
        .expect("the effect was offered while it lasted");
    let Some(Rewrite::ExileUntilNextEndStep(then)) =
        lasting::replacement_of(t, &at).map(|replacement| replacement.rewrite)
    else {
        unreachable!("only this rewrite returns what it exiles");
    };
    let cards: Bitboard<L::Slot> = crate::stack::trigger::cards_of(s, slot).collect();
    if cards.is_empty() {
        return;
    }
    let returns = AbilityRef {
        source: None,
        card: at.source,
        face: at.effect.face,
        ability: TriggeredAbility::own(then),
        controller: at.player.into(),
    };
    sink.returned_later.push(ReturnedLater { cards, returns });
}

/// Once the batch has moved, has the delayed ability of each permanent exiled this way wait for the
/// next end step (see [CR 603.7b]): "A delayed triggered ability will trigger only once", so each has
/// its own. One that is exiled as an end step begins waits for the end step after it.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>) -> Result<(), Full> {
    for ReturnedLater { cards, returns } in std::mem::take(&mut sink.returned_later) {
        let exiled = cards.filter(|slot| s.object(slot).zone() == Zone::Exile);
        if !exiled.is_empty() {
            s.delay_trigger(sink, returns, L::Count::default(), exiled, None)?;
        }
    }
    Ok(())
}
