//! "They put two +1/+1 counters on a creature they control", "each player chooses a nonland
//! permanent and puts a doom counter on it" ([`vellum_card::JointChoice::CountersOnChosen`]).
//!
//! Implements: none. Other modules own turn order, the question and the putting of counters.

use vellum_card::{CounterKind, Filter, Players, Prompt};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change::permanent_cant_get_counters;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::counters::{Putter, at_once};
use vellum_kernel::event::Event;

/// Each of `players` in turn order chooses one of the permanents that `among` accepts, only one
/// they control with `own` (see CR 608.2d), which is no target. Then each puts `count` counters of
/// `kind` on the one they chose, all at one time (see CR 101.4). The player who chose puts them, so
/// a replacement effect that asks who puts counters is answered with them. A player who has none
/// to choose that can get the counters is passed over.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    (among, prompt, own): (Filter, Prompt, bool),
    (kind, count): (CounterKind, u8),
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let source_controller = run.resolution().entry.controller();
    let prompt = prompt.most(1);
    let mut picked = Vec::new();
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let permanents = run.state().permanents().slots();
        let table = run.scene().t;
        let candidates = run.scene().passing(permanents, among).filter(|slot| {
            (!own || run.state().controller(slot) == player)
                // An impossible option can't be chosen (see CR 608.2d).
                && !permanent_cant_get_counters(run.state(), table, slot, kind)
        });
        if candidates.is_empty() {
            continue;
        }
        // Permanents that are alike but were chosen a different number of times will end with
        // different counters, so each number is offered apart.
        let mut offered = crate::engine::collapse(run.state(), candidates & !chosen);
        for times in 1..=picked.len() {
            let alike = (candidates & chosen).filter(|slot| {
                let these = picked.iter().filter(|(_, on, _)| *on == slot);
                these.count() == times
            });
            offered |= crate::engine::collapse(run.state(), alike);
        }
        let (game, resolution) = run.resolving();
        let about = Bitboard::EMPTY;
        let slot = resolution.described_by(among, |resolution| {
            choices::pick_prepared(game, resolution, player, offered, prompt, about)
        })?;
        let Some(permanent) = run.state().permanent_at(slot) else {
            unreachable!("a permanent on the battlefield")
        };
        chosen.insert(slot);
        picked.push((player, slot, permanent));
        // Every player learns each choice before the next is made (see CR 101.4).
        let game = run.game();
        game.sink.note(Event::PermanentAffected {
            object: game.state.object_ref(slot),
            controller: player,
            source_controller,
            impact: None,
        });
    }
    let game = run.game();
    let together = game.sink.records();
    if together {
        game.sink.together();
    }
    at_once::begin(game.table, game.sink);
    let put = picked.into_iter().try_for_each(|(player, _, permanent)| {
        let count = L::Count::from(count);
        let by = Putter::effect(player);
        at_once::on_permanent(game, permanent, kind, count, by)
    });
    let put = at_once::finish(game, put);
    if together {
        game.sink.apart();
    }
    put?;
    Ok(Outcome::acted_on(run.state(), chosen))
}
