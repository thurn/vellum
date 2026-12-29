//! Targets drawn at random, uniformly from those that may be chosen: "chosen at random", and
//! "reselect the targets at random".
//!
//! Implements: none. The parent module owns the rules on choosing targets (see CR 115.1).

use super::super::steps::{target_spec, top};
use super::{TargetSet, target_options};
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, index};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, State, Target};
use crate::table::GameTable;

/// What was drawn from a [`TargetSet`].
#[derive(Clone, Copy)]
pub(crate) enum Drawn<L: Layout> {
    Player(Seat),
    Object(L::Slot),
    /// An ability by its place on the stack.
    Ability(usize),
}

/// One member of `set` that neither test excludes, or `None` where none is left. Each token of
/// a stack counts on its own. The members are counted in an order that does not depend on how
/// the slots are numbered: players by seat, objects in [`State::in_game_order`], then abilities
/// from the bottom of the stack.
pub(crate) fn draw<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    roller: Seat,
    set: TargetSet<L>,
    excluded_player: &dyn Fn(Seat) -> bool,
    excluded_object: &dyn Fn(&State<L>, L::Slot) -> bool,
) -> Result<Option<Drawn<L>>, Full> {
    let mut found: Vec<(Drawn<L>, u32)> = Vec::new();
    for player in set.players.in_seat_order() {
        if !excluded_player(player) {
            found.push((Drawn::Player(player), 1));
        }
    }
    for &slot in s.in_game_order(t, set.objects)?.as_slice() {
        if excluded_object(s, slot) {
            continue;
        }
        let stacked = u32::try_from(s.multiplicity(slot)).unwrap_or(u32::MAX);
        found.push((Drawn::Object(slot), stacked.max(1)));
    }
    let abilities = (0..64).filter(|place| set.abilities & (1 << place) != 0);
    found.extend(abilities.map(|place| (Drawn::Ability(place), 1)));
    let total: u32 = found.iter().map(|&(_, weight)| weight).sum();
    if total == 0 {
        return Ok(None);
    }
    let mut at = below(s, sink, roller, total)?;
    Ok(found.into_iter().find_map(|(drawn, weight)| {
        if at < weight {
            return Some(drawn);
        }
        at -= weight;
        None
    }))
}

/// A number below `total`, from the game's randomness as die rolls, which a replay repeats and
/// a scenario can fix. Nothing is drawn where there is one choice.
pub(crate) fn below<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    roller: Seat,
    total: u32,
) -> Result<u32, Full> {
    const SIDES: u8 = u8::MAX;
    if total <= 1 {
        return Ok(0);
    }
    if let Ok(sides) = u8::try_from(total) {
        return Ok(u32::from(
            vellum_kernel::chance::roll(s, sink, roller, sides, 0)? - 1,
        ));
    }
    // Only a `Large` game with more candidates than a die has faces rolls more than once, and
    // then the first few candidates are a little likelier, by less than one part in `SIDES`.
    let (mut value, mut span) = (0_u64, 1_u64);
    while span < u64::from(total) {
        value = value * u64::from(SIDES)
            + u64::from(vellum_kernel::chance::roll(s, sink, roller, SIDES, 0)? - 1);
        span *= u64::from(SIDES);
    }
    Ok(u32::try_from(value % u64::from(total)).expect("below a u32"))
}

/// Announces the next target of the pending spec, one "chosen at random", in place of the
/// question its caster would be asked. A spec that has none left to choose from is done: a
/// spell, ability or trigger that requires a target it can't have never gets this far.
#[cold]
#[inline(never)]
pub(crate) fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let CastStep::Target { left } = c.step else {
        return Ok(());
    };
    let set = target_options(s, t, c);
    let drawn = draw(s, t, sink, c.player, set, &|_| false, &|_, _| false)?;
    let (option, left) = match drawn {
        Some(Drawn::Player(player)) => (Opt::Player(player), left - 1),
        Some(Drawn::Object(slot)) => (Opt::Object(slot), left - 1),
        Some(Drawn::Ability(place)) => (Opt::Ability(index::<L>(place)), left - 1),
        None => {
            c.step = CastStep::Target { left: 0 };
            return Ok(());
        }
    };
    c.step = CastStep::Target { left };
    // One or more targets are selected at random once, however many there are: with the first.
    let selecting = |s: &State<L>| {
        let entry = top(s);
        let random = |target: &Target<L>| {
            target_spec(s, t, entry, target.spec()).is_some_and(|spec| spec.random)
        };
        entry.targets.as_slice().iter().any(random)
    };
    if !selecting(s) {
        crate::stack::trigger::randomized(s, t, c.player)?;
    }
    crate::casting::announce_chosen(s, t, sink, c, Some(option), None)
}
