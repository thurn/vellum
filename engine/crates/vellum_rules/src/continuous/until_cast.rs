//! "Until this card is cast from exile" ([`Duration::UntilCastFromExile`]): the ability's own card,
//! exiled as its cost was paid, holds the effect while it stays in exile.
//!
//! "Until a player casts a creature spell" ([`Duration::UntilPlayerCasts`]): any player's spell of the
//! type named ends the effect as it becomes cast ([`ended_by_cast`]).
//!
//! "Until end of turn, or until any player rolls a 1" ([`Duration::EndOfTurnOrRolled`]): any player's
//! die with that result ends the effect as it is rolled ([`ended_by_roll`]).
//!
//! Implements: none. Finds what a duration follows (see CR 611.2a).

use vellum_card::Objects;

use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Duration, State, Zone};
use crate::table::{Capability, GameTable};

use super::layers;

/// The duration an effect of `duration` begins with, and for one until the card of the resolving
/// ability is cast from exile that card with the timestamp the effect's own is not before
/// ([`crate::state::State::hold_until_cast`]). A card that has left exile since the ability was
/// activated will never be cast from there as the same object (see CR 400.7), so the effect then has
/// no end.
#[inline]
pub(super) fn begins<L: Layout>(
    run: &Run<'_, '_, L>,
    duration: Duration,
) -> (Duration, Option<(L::Slot, u16)>) {
    if duration == Duration::UntilCastFromExile {
        held_by(run)
    } else {
        (duration, None)
    }
}

#[cold]
#[inline(never)]
fn held_by<L: Layout>(run: &Run<'_, '_, L>) -> (Duration, Option<(L::Slot, u16)>) {
    let card = (run.scene()).objects(Objects::ThisIn(Zone::Exile)).sole();
    card.map_or((Duration::Indefinite, None), |card| {
        let since = run.state().next_timestamp();
        (Duration::UntilCastFromExile, Some((card, since)))
    })
}

/// Ends what lasts "until a player casts a creature spell", or a spell of another card type, as the
/// spell on top of the stack becomes cast (see [CR 601.2i]): "Once the steps described in 601.2a–h are
/// completed, effects that modify the characteristics of the spell as it's cast are applied, then
/// the spell becomes cast. Any abilities that trigger when a spell is cast or put onto the stack
/// trigger at this time." The types are those of the spell and not of its card, so a creature card
/// cast as an Aura for its bestow cost ends nothing. What gets its abilities back here has them as
/// the cast triggers abilities. One test in a game with no such effect.
///
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
#[inline]
pub(crate) fn ended_by_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::UntilPlayerCasts) && s.awaits_a_cast() {
        end_awaited(s, t, sink)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn end_awaited<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    let Some(spell) = s.stack().last().and_then(crate::state::StackEntry::spell) else {
        return Ok(());
    };
    let types = s.types(t, spell.slot);
    if s.end_until_player_casts(t, types) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Ends what lasts "until any player rolls a 1", or another number, as a die is rolled with that
/// `result`. Drop Tower's ruling: "No player may take any actions between the result of die roll
/// coming up 1 and the flying effect ending." One test in a game with no such effect.
#[inline]
pub(crate) fn ended_by_roll<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    result: i64,
) -> Result<(), Full> {
    if t.can(Capability::UntilDieRolled) && s.end_until_rolled(t, result) {
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}
