//! Payments of counters an effect offers as it resolves: the player's own, or the source's.
//!
//! CR 118.12 belongs to the parent module's parent.
//!
//! Implements: none. The parent module asks for these.

use vellum_card::{Amount, CounterKind};
use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Stop};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::counters;

/// "You may remove two oil counters from it" and "unless you remove two oil counters from it":
/// `player` removes `count` counters of `kind` from the ability's source, or does not. A source
/// that has left, or has too few, can't pay and its player is not asked ([CR 118.3]): "A player
/// can't pay a cost without having the necessary resources to pay it fully." The counters leave
/// together, and the outcome records whether they did.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_remove_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kind: CounterKind,
    count: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().entry.object() else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    if game.state.permanent(source).is_none()
        || game.state.counters_of(source.slot, kind) < L::Count::from(count)
        || crate::continuous::rule_change::permanent_cant_remove_counters(
            game.state,
            game.table,
            source.slot,
            kind,
        )
    {
        return Ok(Outcome::NOTHING);
    }
    let about = Bitboard::single(source.slot);
    let prompt = Prompt::remove_counters(kind, count);
    if !choices::yes_no(game, resolution, player, prompt, about)? {
        return Ok(Outcome::NOTHING);
    }
    counters::remove_from_object(game, source, kind, count.into(), Some(player))?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(Bitboard::EMPTY, u32::from(count))?
    })
}

/// "You may remove that many reprieve counters from this creature": [`may_remove_counters`] of
/// as many as `amount` says now ([`Removed::For`]).
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_remove_counters_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kind: CounterKind,
    amount: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(amount)?.to_u64();
    // The question keeps its count in a byte, and only a `Large` game has more counters.
    let count = u8::try_from(count).map_err(|_| Full::here())?;
    may_remove_counters(run, player, kind, count)
}

/// A payment of as many counters of `kind` as `amount` says now, as "you may pay an amount of {E}
/// equal to that card's mana value" and "unless you pay an amount of {E} equal to its mana value"
/// ask for ([`CostPart::PayCountersFor`]). A player with fewer counters is not asked (see
/// CR 118.3). An amount of 0 is asked for too, since "it's not automatically paid"
/// (see [CR 118.5]).
///
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_pay_counters_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    kind: CounterKind,
    amount: Amount,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(amount)?.to_u64();
    if run.state().player_counters_of(player, kind).to_u64() < count {
        return Ok(Outcome::NOTHING);
    }
    // The question keeps its count in a byte, and only a `Large` game has more counters.
    let count = u8::try_from(count).map_err(|_| Full::here())?;
    may_pay_counters(run, player, kind, count, about)
}

/// A player who can pay may remove their own counters (CR 118.12 and see CR 107.14). The question
/// is about the objects `about`: none, or what the effect that a no lets happen would act on. The
/// outcome records whether they paid, for an "if you do", an "unless" or a reflexive trigger.
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_pay_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    kind: CounterKind,
    count: u8,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    if !crate::casting::parts::counter_payment_fits(
        game.state,
        game.table,
        player,
        kind,
        u32::from(count),
    ) || !choices::yes_no(
        game,
        resolution,
        player,
        Prompt::pay_counters(kind, count),
        about,
    )? {
        return Ok(Outcome::NOTHING);
    }
    crate::casting::parts::pay_player_counters(
        game.state, game.table, game.sink, player, kind, count,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(Bitboard::EMPTY, u32::from(count))?
    })
}
