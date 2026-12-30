//! "They put two +1/+1 counters on a creature they control"
//! ([`vellum_card::JointChoice::CountersOnOwn`]).
//!
//! Implements: none. Other modules own turn order, the question and the putting of counters.

use vellum_card::{CounterKind, Filter, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change::permanent_cant_get_counters;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::counters::{self, Putter};

/// Each of `players` in turn order chooses one of the permanents they control that `among` accepts
/// (see CR 608.2d), which is no target, and then each puts `count` counters of `kind` on the one they
/// chose. The player who chose puts them, so a replacement effect that asks who puts counters is
/// answered with them. A player who controls none that can get the counters is passed over.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    (kind, count): (CounterKind, u8),
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let mut picked = Vec::new();
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let permanents = run.state().permanents().slots();
        let table = run.scene().t;
        let theirs = run.scene().passing(permanents, among).filter(|slot| {
            run.state().controller(slot) == player
                // An impossible option can't be chosen (see CR 608.2d).
                && !permanent_cant_get_counters(run.state(), table, slot, kind)
        });
        if theirs.is_empty() {
            continue;
        }
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let (game, resolution) = run.resolving();
        let slot = resolution.described_by(among, |resolution| {
            choices::pick(game, resolution, player, theirs, prompt)
        })?;
        let Some(permanent) = run.state().permanent_at(slot) else {
            unreachable!("a permanent on the battlefield")
        };
        chosen.insert(slot);
        picked.push((player, permanent));
    }
    for (player, permanent) in picked {
        let count = L::Count::from(count);
        counters::add(run.game(), permanent, kind, count, Putter::effect(player))?;
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}
