//! Targets drawn at random, uniformly from those that may be chosen: "chosen at random", and
//! "reselect the targets at random".
//!
//! A target its caster can't pay for is in the draw too. The cost is found only once the targets
//! are chosen (see CR 601.2f), so the draw can't depend on it: a player who taps their lands first
//! would otherwise decide what may be drawn. Where what was drawn can't be paid for, the spell or
//! activation is undone (see [CR 734.1]): "If a player takes an illegal action or starts to take an
//! action but can't legally complete it, the entire action is reversed". The state keeps what it
//! was before one that may come to that ([`keep_before`]). The player may then begin it again, which
//! draws again. `casting::assist` owns the rules on undoing a cast.
//!
//! Implements: none. The parent module owns the rules on choosing targets (see CR 115.1).
//!
//! [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341

use vellum_card::Ability;

use super::super::departed::take_back;
use super::super::steps::{target_spec, top};
use super::super::timing::activated;
use super::{TargetSet, costs, legal_with_limit, target_options};
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, index};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, Pending, State, Target};
use crate::table::GameTable;

/// What was drawn from a [`TargetSet`].
#[derive(Clone, Copy)]
pub(crate) enum Drawn<L: Layout> {
    Player(Seat),
    Object(L::Slot),
    /// An ability by its place on the stack.
    Ability(usize),
}

impl<L: Layout> Drawn<L> {
    fn is_in(self, set: &TargetSet<L>) -> bool {
        match self {
            Drawn::Player(player) => set.players.contains(player),
            Drawn::Object(slot) => set.objects.contains(slot),
            Drawn::Ability(place) => set.abilities & (1 << place) != 0,
        }
    }
}

/// Whether what is drawn at random as a target of `ability`, of a spell or an activated ability,
/// may change its cost, and so leave it unpayable.
#[inline]
fn may_change_cost(t: &GameTable, ability: &Ability) -> bool {
    costs::may_filter(t) && has_random_target(ability)
}

#[cold]
#[inline(never)]
fn has_random_target(ability: &Ability) -> bool {
    match ability.targets_or_modes() {
        Ok(specs) => specs.iter().any(|spec| spec.random),
        Err(modal) => (modal.modes.iter())
            .flat_map(|mode| mode.targets)
            .any(|spec| spec.random),
    }
}

/// Keeps the state as it is before a player with priority takes `option`, a cast or an activation,
/// where what is drawn for it may undo that.
#[inline]
pub(in crate::casting) fn keep_before<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    option: Opt<L>,
) -> Result<(), Full> {
    if cost_awaits_draw(s, t, option) && !s.may_undo_cast() {
        s.keep_before_cast()?;
    }
    Ok(())
}

/// Whether what `option` costs, a cast or activation offered in `s` or an answer to a question asked
/// during one, may depend on a target still to be drawn at random. Nobody knows that cost yet, so
/// nothing may be shown of how it would be paid.
#[inline]
pub fn cost_awaits_draw<L: Layout>(s: &State<L>, t: &GameTable, option: Opt<L>) -> bool {
    costs::may_filter(t) && awaits_draw(s, t, option)
}

#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast and an activated ability by its place on its face"
)]
fn awaits_draw<L: Layout>(s: &State<L>, t: &GameTable, option: Opt<L>) -> bool {
    let ability = if let Opt::Activate { slot, ability } = option {
        activated(s, t, slot, ability).map(|(source, index)| source.face(t).ability(index))
    } else if let Opt::Cast { slot, how } = option {
        let (face, costs) = how.parts();
        let face = s.copiable(slot).turned(t, face).face(t);
        face.spell_ability_with(costs)
    } else if matches!(s.pending(), Pending::Casting(_)) {
        top(s).ability_in(t)
    } else {
        None
    };
    ability.is_some_and(has_random_target)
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
///
/// Returns whether the casting goes on. A target that can't be paid for undoes it.
#[cold]
#[inline(never)]
pub(crate) fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
) -> Result<bool, Full> {
    let CastStep::Target { left } = c.step else {
        return Ok(true);
    };
    let (set, _) = legal_with_limit(s, t, c);
    let drawn = draw(s, t, sink, c.player, set, &|_| false, &|_, _| false)?;
    if let Some(drawn) = drawn
        && !c.triggered()
        && (top(s).ability_in(t)).is_some_and(|ability| may_change_cost(t, ability))
        && !drawn.is_in(&target_options(s, t, c))
    {
        take_back(s, t, sink, c)?;
        return Ok(false);
    }
    let (option, left) = match drawn {
        Some(Drawn::Player(player)) => (Opt::Player(player), left - 1),
        Some(Drawn::Object(slot)) => {
            // What is drawn is one token of a stack.
            let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            (Opt::Object(one), left - 1)
        }
        Some(Drawn::Ability(place)) => (Opt::Ability(index::<L>(place)), left - 1),
        None => {
            c.step = CastStep::Target { left: 0 };
            return Ok(true);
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
    crate::casting::announce_chosen(s, t, sink, c, Some(option), None)?;
    Ok(true)
}
