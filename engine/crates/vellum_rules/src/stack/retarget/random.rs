//! "Reselect the targets at random": each target of a spell or ability is drawn uniformly from
//! those it may have.
//!
//! Implements: none. The parent module owns the rule on changing targets (see CR 115.7).

use vellum_card::Filter;

use super::{Changed, note};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::{self, TargetSet};
use crate::filter::{self, Evaluate as _};
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Target, TargetPlace};
use crate::table::GameTable;

/// What a target may be reselected as.
enum Candidate<L: Layout> {
    Player(Seat),
    Object(L::Slot),
    Ability(usize),
}

/// [`vellum_card::TargetChange::ReselectAtRandomExcluding`] of the entry at `place`. "You" in
/// `excluding` is the resolving ability's controller. Each stacked token counts on its own.
#[cold]
#[inline(never)]
pub(super) fn reselect<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mut place: usize,
    excluding: &'static Filter,
) -> Result<Changed<L>, Stop> {
    let you = run.you();
    let count = run.state().stack()[place].targets.len();
    let mut objects = Bitboard::EMPTY;
    let mut changed = false;
    for at in (0..count).map(TargetPlace::new) {
        let order = run.state().players().in_seat_order().collect::<Vec<_>>();
        let (game, resolution) = run.resolving();
        let words = resolution.words(game);
        let Some(set) = casting::selectable_targets(game.state, game.table, place, at, at.index())
        else {
            continue;
        };
        let s = &*game.state;
        let candidates = candidates(s, game.table, set, &order, you, excluding, &words)?;
        let total: u32 = candidates.iter().map(|&(_, weight)| weight).sum();
        if total == 0 {
            continue;
        }
        let mut drawn = draw(game.state, game.sink, you, total)?;
        let picked = candidates
            .into_iter()
            .find_map(|(candidate, weight)| {
                if drawn < weight {
                    return Some(candidate);
                }
                drawn -= weight;
                None
            })
            .expect("a draw below the total weight");
        let target = game.state.stack()[place].targets.as_slice()[at.index()];
        let spec = target.spec();
        let depth = game.state.stack().len();
        let mut new = match picked {
            Candidate::Player(player) => Target::player(spec, player),
            Candidate::Object(slot) => {
                let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
                Target::object(spec, game.state.object_ref(slot))
            }
            Candidate::Ability(raw) => {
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
            note(game.state, new, depth, &mut place, &mut objects);
            game.state.set_stack_target(place, at, new);
        }
    }
    Ok(changed.then_some((place, objects)))
}

/// The members of `set` that `excluding` doesn't accept, with how many choices each stands for,
/// in an order that does not depend on how the slots are numbered.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    set: TargetSet<L>,
    seats: &[Seat],
    you: Seat,
    excluding: &Filter,
    words: &crate::card::Words,
) -> Result<Vec<(Candidate<L>, u32)>, Stop> {
    let mut found = Vec::new();
    for &player in seats {
        let excluded =
            matches!(excluding, Filter::Whose(players) if filter::is_for(players, player, you));
        if set.players.contains(player) && !excluded {
            found.push((Candidate::Player(player), 1));
        }
    }
    for &slot in s.in_game_order(t, set.objects)?.as_slice() {
        if s.permanent_at(slot).is_some() && excluding.matches_x(s, t, slot, you, words, 0) {
            continue;
        }
        let stacked = u32::try_from(s.multiplicity(slot)).unwrap_or(u32::MAX);
        found.push((Candidate::Object(slot), stacked.max(1)));
    }
    let abilities = (0..64).filter(|place| set.abilities & (1 << place) != 0);
    found.extend(abilities.map(|place| (Candidate::Ability(place), 1)));
    Ok(found)
}

/// A number below `total`, from the game's randomness as die rolls, which a replay repeats.
/// Nothing is drawn where there is one choice.
fn draw<L: Layout>(
    s: &mut State<L>,
    sink: &mut crate::replacement::event::Sink<L>,
    player: Seat,
    total: u32,
) -> Result<u32, Stop> {
    const SIDES: u8 = u8::MAX;
    if total <= 1 {
        return Ok(0);
    }
    if let Ok(sides) = u8::try_from(total) {
        return Ok(u32::from(
            vellum_kernel::chance::roll(s, sink, player, sides, 0)? - 1,
        ));
    }
    // Only a `Large` game with more candidates than a die has faces rolls more than once, and
    // then the first few candidates are a little likelier, by less than one part in `SIDES`.
    let (mut value, mut span) = (0_u64, 1_u64);
    while span < u64::from(total) {
        value = value * u64::from(SIDES)
            + u64::from(vellum_kernel::chance::roll(s, sink, player, SIDES, 0)? - 1);
        span *= u64::from(SIDES);
    }
    Ok(u32::try_from(value % u64::from(total)).expect("below a u32"))
}
