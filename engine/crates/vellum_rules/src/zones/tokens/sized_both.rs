//! A token whose power and toughness the creating effect reads as two amounts
//! ([`vellum_card::Bring::TokenWithSizeArriving`]).
//!
//! Implements: none. The parent module declares the rules of tokens (CR 111).

use vellum_card::{Amount, Arrival};
use vellum_kernel::Number as _;

use super::{attacked_players, create_batch, predefined};
use crate::additions::{Addition, DefinedStat};
use crate::bitboard::Bitboard;
use crate::card::{CardDef, Stop};
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::zones::arrival;

/// "Create [a token] that's attacking. Its power is equal to [power] and its toughness is equal
/// to [toughness]". Both are read once, as the instruction begins, with a source that has left
/// read as it last was (see [CR 608.2h]), and are copiable values of the token
/// (see [CR 111.3]). The outcome is the token.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
#[cold]
#[inline(never)]
pub(crate) fn create_with_size<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    (power, toughness): (Amount, Amount),
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    let power = run.scene().amount(power)?;
    let toughness = run.scene().amount(toughness)?;
    let count = run.scene().amount(Amount::Fixed(1))?;
    let defending = attacked_players(run, arrival);
    let controller = run.resolution().entry.controller();
    let arrival = (arrival, arrival::counters(run, arrival)?);
    let (game, resolution) = run.resolving();
    let what = predefined(game.table, token)
        .with_addition(Addition::defined(DefinedStat::Power, power.to_i64()))?
        .with_addition(Addition::defined(
            DefinedStat::Toughness,
            toughness.to_i64(),
        ))?;
    let tokens: Bitboard<L::Slot> = arrival::arrive(
        game,
        resolution,
        controller,
        arrival,
        defending,
        |game, creator, entry: Entry<L>, may_stack| {
            create_batch(game, creator, what, count, entry, may_stack)
        },
    )?;
    Ok(Outcome::acted_on(run.state(), tokens))
}
