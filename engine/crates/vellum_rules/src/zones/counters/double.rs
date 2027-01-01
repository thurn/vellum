//! Doubling counters on players ([`vellum_card::CounterEffect::DoublePlayerCounters`]).
//!
//! Implements: none. Doubles counters as its parent module does (CR 701.10e).

use vellum_card::Players;
use vellum_kernel::Number as _;

use super::{at_once, give_player_counters};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::CounterKind;

/// [`vellum_card::CounterEffect::DoublePlayerCounters`]: "Double the number of [kind] counters [who]
/// has" ([CR 701.10e]): "To double the number of a kind of counters on a player or permanent,
/// give that player or permanent as many of those counters as that player or permanent already
/// has." With no kind, each kind the player has is snapshotted independently before adding,
/// and the placements are grouped for "one or more counters" triggers (see CR 603.6c).
///
/// [CR 701.10e]: https://yawgatog.com/resources/magic-rules/#R70110e
#[cold]
#[inline(never)]
pub(crate) fn double_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    kind: Option<CounterKind>,
) -> Result<Outcome<L>, Full> {
    let players = run.scene().players(who);
    let by = run.you();
    let (game, _) = run.resolving();
    let mut outcome = Outcome::NOTHING;
    for player in players.in_seat_order() {
        if let Some(kind) = kind {
            let has = game.state.player_counters_of(player, kind);
            if !has.is_zero() {
                let added = give_player_counters(game, player, by, kind, has)?;
                outcome = outcome.with(Outcome::of_count(Bitboard::EMPTY, added))?;
            }
            continue;
        }
        let counts: Vec<_> = CounterKind::ALL
            .iter()
            .copied()
            .filter_map(|k| {
                let has = game.state.player_counters_of(player, k);
                (!has.is_zero()).then_some((k, has))
            })
            .collect();
        at_once::begin(game.table, game.sink);
        let result = (|| -> Result<L::Count, Full> {
            let mut total = L::Count::ZERO;
            for (kind, has) in counts {
                let added = give_player_counters(game, player, by, kind, has)?;
                total = total.checked_add(added).ok_or_else(Full::here)?;
            }
            Ok(total)
        })();
        let added = at_once::finish(game, result)?;
        outcome = outcome.with(Outcome::of_count(Bitboard::EMPTY, added))?;
    }
    Ok(outcome)
}
