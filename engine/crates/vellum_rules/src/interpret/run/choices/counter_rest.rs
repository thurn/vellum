//! "Each player puts a [kind] counter on a [permanent] they control and sacrifices the rest"
//! ([`vellum_card::CounterChoice::PutCounterSacrificeRest`]).
//!
//! Implements: none. Delegates turn order, counters and sacrifices to their owning modules.

use vellum_card::{CounterKind, Filter, Players};
use vellum_kernel::Number as _;

use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones::counters::{Putter, at_once};

/// Each player chooses in turn order, and then everyone acts at once (see CR 101.4). Each player
/// puts their own counter, whoever controls the effect. A player whom the effect can't cause to
/// sacrifice still puts one.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let mut chosen = Vec::new();
    let mut kept = Bitboard::EMPTY;
    let mut rest = Bitboard::EMPTY;
    let who: Vec<_> = run.in_turn_order(players).collect();
    for player in who {
        let state = run.state();
        let theirs =
            (state.in_zone(Zone::Battlefield)).filter(|slot| state.controller(slot) == player);
        let pool = run.scene().passing(theirs, among);
        let (game, resolution) = run.resolving();
        let one = sacrifice::keep_exactly(game, resolution, player, pool, 1)?;
        chosen.push((player, one));
        kept |= one;
        rest |= pool & !one;
    }
    let game = run.game();
    at_once::begin(game.table, game.sink);
    let put = chosen.iter().try_for_each(|&(player, one)| {
        let mut permanents = game.state.permanents_in(one);
        while let Some(permanent) = game.state.next_permanent(&mut permanents) {
            at_once::on_permanent(game, permanent, kind, L::Count::ONE, Putter::effect(player))?;
        }
        Ok::<(), Stop>(())
    });
    at_once::finish(game, put)?;
    let rest = run.state().permanents_in(rest);
    sacrifice::carry_out(run, rest)?;
    Ok(Outcome::acted_on(run.state(), kept))
}
