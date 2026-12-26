//! Adapt ([CR 701.46](https://yawgatog.com/resources/magic-rules/#R70146)).
//!
//! Implements: CR 701.46

use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::Objects;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Number};
use crate::state::CounterKind;
use crate::zones::counters::{self, Putter};

/// Adapts `permanent` ([CR 701.46a]): "'Adapt N' means 'If this permanent has no +1/+1
/// counters on it, put N +1/+1 counters on it.'" A permanent with a +1/+1 counter gets none,
/// so nothing triggers; one whose counters were removed can adapt again. `player`, whom the
/// instruction is to, puts them. An effect may have it adapt this time "as though it had no +1/+1
/// counters on it", which is used up either way ([`adapts_as_bare`](crate::state::State::adapts_as_bare)). Returns whether it
/// was given counters.
///
/// [CR 701.46a]: https://yawgatog.com/resources/magic-rules/#R70146a
pub fn adapt<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
    n: u8,
    player: Seat,
) -> Result<bool, Full> {
    let Some(permanent) = game.state.permanent(permanent.into()) else {
        return Ok(false);
    };
    let bare = game.state.adapts_as_bare(permanent.slot());
    if !bare
        && !game
            .state
            .counters_of(permanent.slot(), CounterKind::PlusOne)
            .is_zero()
    {
        return Ok(false);
    }
    // Adapt is an effect's instruction, so an effect puts the counters.
    counters::add(
        game,
        permanent,
        CounterKind::PlusOne,
        n.into(),
        Putter::effect(player),
    )?;
    Ok(true)
}

/// [`crate::card::Effect::Adapt`]: the ability's source adapts. The outcome is the permanent
/// if it was given counters.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>, n: u8) -> Result<Outcome<L>, Full> {
    let mut source = run.permanents(Objects::This);
    let Some(permanent) = run.state().next_permanent(&mut source) else {
        return Ok(Outcome::acted_on(run.state(), Bitboard::EMPTY));
    };
    let mut adapted = Bitboard::EMPTY;
    let player = run.you();
    if adapt(run.game(), permanent, n, player)? {
        adapted.insert(permanent.slot());
    }
    Ok(Outcome::acted_on(run.state(), adapted))
}
