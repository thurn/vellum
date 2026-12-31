//! "Each player sacrifices the creature they control with the greatest mana value unless they pay
//! that creature's mana cost" ([`vellum_card::ChoiceEffect::PayItsManaCostOrSacrifice`]).
//!
//! "Sacrifice it unless you pay its mana cost reduced by {2}"
//! ([`vellum_card::ChoiceEffect::PayItsReducedManaCostOrSacrifice`]).
//!
//! What is not paid for is sacrificed (see CR 701.21a).
//!
//! Implements: none. Offers a cost of an effect, whose rule the parent module declares.

use vellum_card::{Filter, Objects, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use super::unless_amounts::unless_mana_or_life;
use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::{ManaCost, Stop};
use crate::casting::own_mana_cost;
use crate::continuous::{layers, rule_change};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// The mana cost of the permanent in `slot` with an {X} of 0, or none where it has no mana cost, as
/// a land, most tokens and a face-down permanent have none (see [CR 118.6]): "Some objects have no
/// mana cost. This represents an unpayable cost."
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[allow(
    clippy::disallowed_methods,
    reason = "whether the face has a mana cost is printed on it"
)]
fn mana_cost<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<ManaCost> {
    let values = s.copiable(slot);
    (values.face(t).has_mana_cost && !values.lacks_mana_cost(t))
        .then(|| own_mana_cost::of_card(s, t, slot))
}

/// The one permanent of `player` that `among` accepts, which they choose where there are several,
/// or none where they control none. Every player learns it before the next one chooses (see
/// CR 101.4).
fn chosen_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    among: Filter,
) -> Result<Option<ObjectRef<L>>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let state = run.state();
    let theirs = (state.permanents().slots()).filter(|slot| state.controller(slot) == player);
    let theirs = run.scene().passing(theirs, among);
    if theirs.is_empty() {
        return Ok(None);
    }
    let (game, resolution) = run.resolving();
    let slot = if let Some(only) = theirs.one_per_stack().sole() {
        only
    } else {
        let prompt = Prompt::new(Purpose::Choose).most(1);
        resolution.described_by(among, |resolution| {
            choices::pick(game, resolution, player, theirs, prompt)
        })?
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    let object = game.state.object_ref(slot);
    let source_controller = resolution.entry.controller();
    game.sink.note(Event::PermanentAffected {
        object,
        controller: player,
        source_controller,
        impact: None,
    });
    Ok(Some(object))
}

/// Has each of `players`, in turn order, choose one of their permanents that `among` accepts and
/// pay its mana cost or not, and then sacrifices together all of those not paid for (see [CR 101.4]):
/// "If multiple players would make choices and/or take actions at the same time, the active player
/// ... makes any choices required, then the next player in turn order ... makes any choices
/// required, followed by the remaining nonactive players in turn order. Then the actions happen
/// simultaneously." A player who can't pay isn't asked (see CR 118.3), and neither is one whose
/// permanent this effect can't have sacrificed, since paying would change nothing. One that left
/// as mana was made to pay for it is not sacrificed. The outcome is the permanents sacrificed.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(crate) fn pay_mana_cost_or_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let mut unpaid: Vec<(Seat, ObjectRef<L>)> = Vec::new();
    for player in run.in_turn_order(players) {
        let Some(chosen) = chosen_by(run, player, among)? else {
            continue;
        };
        let (state, table) = (run.state(), run.scene().t);
        let about = Bitboard::single(chosen.slot);
        if rule_change::cant_cause_sacrifice(state, table, player, run.you())
            || run.sacrificable(about).is_empty()
        {
            continue;
        }
        let paid = match mana_cost(state, table, chosen.slot) {
            Some(cost) => unless_mana_or_life(run, player, cost, about)?,
            None => false,
        };
        if !paid {
            unpaid.push((player, chosen));
        }
    }
    // A player's payment may have changed who controls what was chosen before it.
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let state = run.state();
    let given: Bitboard<L::Slot> = (unpaid.iter())
        .filter(|&&(player, object)| {
            state.permanent(object).is_some() && state.controller(object.slot) == player
        })
        .map(|(_, object)| object.slot)
        .collect();
    let permanents = state.permanents_in(given);
    Ok(sacrifice::carry_out(run, permanents)?)
}

/// Has the controller of the effect pay the mana cost of each permanent of theirs that `of` names,
/// with `less` of its generic mana gone, or sacrifice it. A reduction of generic mana leaves the
/// colored and colorless symbols alone (see CR 118.7a), takes the generic half of a {2/W} that
/// its payer would choose (see CR 118.7e) and can't take the generic part below zero,
/// an {X} is 0, and an object with no mana cost can't be paid for (see CR 118.6). The outcome is
/// the permanents sacrificed.
#[cold]
#[inline(never)]
pub(crate) fn pay_reduced_mana_cost_or_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    less: u8,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let named = run.scene().objects(of);
    let theirs = (run.state().permanents().slots())
        .filter(|slot| named.contains(slot) && run.state().controller(slot) == you);
    let theirs: Vec<ObjectRef<L>> = (run.in_game_order(theirs)?.iter())
        .map(|&slot| run.state().object_ref(slot))
        .collect();
    let mut unpaid = Bitboard::EMPTY;
    for object in theirs {
        let (state, table) = (run.state(), run.scene().t);
        let about = Bitboard::single(object.slot);
        if state.permanent(object).is_none()
            || rule_change::cant_cause_sacrifice(state, table, you, you)
            || run.sacrificable(about).is_empty()
        {
            continue;
        }
        let paid = match mana_cost(state, table, object.slot) {
            Some(cost) => {
                let cost = cost.reduced_by(&ManaCost::generic(less));
                unless_mana_or_life(run, you, cost, about)?
            }
            None => false,
        };
        // A payment's mana abilities may have moved it.
        if !paid && run.state().permanent(object).is_some() {
            unpaid.insert(object.slot);
        }
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let permanents = run.state().permanents_in(unpaid);
    Ok(sacrifice::carry_out(run, permanents)?)
}
