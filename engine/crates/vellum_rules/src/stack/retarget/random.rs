//! "Reselect the targets at random": each target of a spell or ability is drawn uniformly from
//! those it may have.
//!
//! Implements: none. The parent module owns the rule on changing targets (see CR 115.7).

use vellum_card::Filter;

use super::{Changed, note};
use crate::PlayerSet;
use crate::card::Stop;
use crate::casting::targets::random::{Drawn, draw};
use crate::casting::{self, NewTargets};
use crate::filter::Evaluate as _;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Target, TargetPlace};

/// [`vellum_card::TargetChange::ReselectAtRandomExcluding`] of the entry at `place`, or with no
/// filter [`vellum_card::TargetChange::ReselectAtRandom`]. "You" in `excluding` is the resolving
/// ability's controller. Each stacked token counts on its own.
#[cold]
#[inline(never)]
pub(super) fn reselect<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mut place: usize,
    excluding: Option<&'static Filter>,
) -> Result<Changed<L>, Stop> {
    let you = run.you();
    let count = run.state().stack()[place].targets.len();
    let mut new_targets = NewTargets::NONE;
    let mut changed = false;
    let mut selected = false;
    for at in (0..count).map(TargetPlace::new) {
        let (game, resolution) = run.resolving();
        let words = resolution.words(game);
        let Some(set) = casting::selectable_targets(game.state, game.table, place, at, at.index())
        else {
            continue;
        };
        // Read before the draw, which changes the state.
        let excluded = match excluding {
            Some(Filter::Whose(players)) => {
                (game.state.players()).filter(|player| game.state.is_for(players, player, you))
            }
            _ => PlayerSet::NOBODY,
        };
        let excluded_player = |player| excluded.contains(player);
        let excluded_object = |s: &State<_>, slot| {
            s.permanent_at(slot).is_some()
                && excluding
                    .is_some_and(|filter| filter.matches_x(s, game.table, slot, you, &words, 0))
        };
        let Some(picked) = draw(
            game.state,
            game.table,
            game.sink,
            you,
            set,
            &excluded_player,
            &excluded_object,
        )?
        else {
            continue;
        };
        selected = true;
        let target = game.state.stack()[place].targets.as_slice()[at.index()];
        let spec = target.spec();
        let before = game.state.stack_places();
        let mut new = match picked {
            Drawn::Player(player) => Target::player(spec, player),
            Drawn::Object(slot) => {
                let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
                Target::object(spec, game.state.object_ref(slot))
            }
            Drawn::Ability(raw) => {
                let peeled = game.state.peel_stack_entry(raw)?;
                Target::ability(spec, peeled)
            }
        };
        if target.chosen_for().is_some()
            && let Some(object) = new.as_object()
        {
            new = new.for_opponent(game.state.controller(object.slot));
        }
        if new != target {
            changed = true;
            note(game.state, new, &before, &mut place, &mut new_targets);
            game.state.set_stack_target(place, at, new);
        }
    }
    if selected {
        let game = run.game();
        crate::stack::trigger::randomized(game.state, game.table, you)?;
    }
    Ok(changed.then_some((place, new_targets)))
}
