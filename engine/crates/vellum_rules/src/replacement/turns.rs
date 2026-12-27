//! Replacing the start of a turn with skipping it.
//!
//! Implements: CR 614.10

use vellum_card::prompt::Purpose;
use vellum_card::{Ability, Prompt, Replaced, Replacement, Rewrite};

use super::{may_replace, replacements, statics};
use crate::decision::{Decision, DecisionKind, Opt};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::ReplacementKind;
use crate::state::State;
use crate::table::GameTable;

/// Whether a permanent now has an ability that replaces the start of a turn.
fn may_replace_turns<L: Layout>(s: &State<L>) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::BeginTurn))
}

/// The ability that has `player` skip an extra turn of theirs, if one does: "If a player would
/// begin an extra turn, that player skips that turn instead" ([`Replaced::BeginExtraTurn`]).
fn skips_extra<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<&'static Ability> {
    let pick = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::BeginExtraTurn(players),
            rewrite: Rewrite::SkipExtraTurn,
        } if is_for(&players, player, s.controller(slot)) => Some(()),
        _ => None,
    };
    replacements(s, t, ReplacementKind::BeginTurn, pick)
        .next()
        .map(|(_, _, ability, ())| ability)
}

/// Skips the turn that would begin next if it is an extra turn that an effect skips
/// ([CR 614.10]: "“Skip [something]” is the same as “Instead of doing [something], do nothing.”").
/// Returns whether it did.
///
/// [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
pub(crate) fn skip_extra_turn<L: Layout>(s: &mut State<L>, t: &GameTable) -> bool {
    if !may_replace_turns(s) {
        return false;
    }
    let Some(player) = s.extra_turn_players().next() else {
        return false;
    };
    let Some(ability) = skips_extra(s, t, player) else {
        return false;
    };
    crate::coverage::hit(ability);
    s.skip_turn();
    true
}

/// Skips extra turns ([`skip_extra_turn`]) until the turn that would begin next is one that
/// nothing replaces, or one that its player may replace in another way, whose question it
/// returns. An answer that declines leaves the turn to [`skip_extra_turn`] again.
pub(crate) fn question<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
) -> Result<Option<Decision<L>>, Full> {
    loop {
        if let Some(choice) = choose(s, t)? {
            return Ok(Some(choice));
        }
        if !skip_extra_turn(s, t) {
            return Ok(None);
        }
    }
}

/// The player whose turn comes after this one as the game stands, for a player to see: the first
/// extra turn that no permanent would have skipped, or the next in turn order. A turn that a
/// player may choose to skip counts as taken.
pub fn next_turn_player<L: Layout>(s: &State<L>, t: &GameTable) -> Seat {
    if !may_replace_turns(s) {
        return s.next_turn_player();
    }
    s.extra_turn_players()
        .find(|&player| skips_extra(s, t, player).is_none())
        .unwrap_or_else(|| s.next_regular_turn_player())
}

/// The affected player can take the turn or pick one of their tapped permanents whose
/// ability replaces the turn. See [CR 616.1]: "the affected player chooses one to apply".
/// Under [CR 614.10]: "Once a step, phase, or turn has started, it can no longer be skipped".
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
/// [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
fn choose<L: Layout>(s: &State<L>, t: &GameTable) -> Result<Option<Decision<L>>, Full> {
    if !may_replace_turns(s) {
        return Ok(None);
    }
    let player = s.next_turn_player();
    let mut options = <L::Queue<Opt<L>, { crate::decision::OPTIONS }>>::default();
    options.push(Opt::Done)?;
    for &slot in s.battlefield() {
        if s.controller(slot) == player
            && s.object(slot).is_tapped()
            && may_replace(s, t, slot, ReplacementKind::BeginTurn)
            && let Some((_, ability, ())) = statics(s, t, slot, |_, replacement| {
                matches!(
                    replacement,
                    Replacement {
                        replaces: Replaced::BeginTurn,
                        rewrite: Rewrite::MaySkipTurnToUntap,
                    }
                )
                .then_some(())
            })
            .next()
        {
            crate::coverage::hit(ability);
            options.push(Opt::Object(slot))?;
        }
    }
    Ok((options.len() > 1).then(|| {
        Decision::options(
            player,
            DecisionKind::ChooseUpTo,
            options,
            Prompt::new(Purpose::Replace),
        )
    }))
}
