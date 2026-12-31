//! Effects of a resolving spell or ability that change who controls a permanent: one player
//! gains control of it, or two players exchange control of two, or of a permanent and a spell.
//!
//! Implements: CR 701.12a, CR 701.12b

use vellum_card::{Filter, Modification, Objects, Players, Prompt, Purpose};
use vellum_kernel::reference::{Permanent, Permanents, Spell};

mod rotated;
mod to_opponents;

pub(crate) use rotated::{each_takes_from_right, rotate_nonlands};
pub(crate) use to_opponents::to_opponents;

use super::{bound, control_changes, layers, rule_change, start};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::targets::random::below;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Event;
use crate::resolution::Resolution;
use crate::state::{CombatRole, Continuous, Duration, LayerChange};
use crate::table::Capability;
use crate::zones::tokens::stack::split_permanent;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// The controller of what is resolving gains control of a permanent
/// (see [CR 613.1b](https://yawgatog.com/resources/magic-rules/#R6131b)): a layer-2 effect.
/// It has not been under its new controller's control since their most recent turn began
/// (see [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)). Nothing changes for a
/// controller who has left the game (see [CR 800.4b]): "If an object would change to the
/// control of a player who has left the game, it doesn't."
///
/// [CR 800.4b]: https://yawgatog.com/resources/magic-rules/#R8004b
pub fn gain_control<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    permanent: Permanent<L>,
    duration: Duration,
) -> Result<(), Full> {
    give_control(
        game,
        resolution,
        permanent,
        resolution.entry.controller(),
        (duration, None),
    )
}

/// [`gain_control`] for `player`, whom the effect names: "target opponent gains control of
/// target permanent you control" ([`Modification::ControlBy`], see [CR 613.1b]): "Layer 2:
/// Control-changing effects are applied."
///
/// It lasts for `duration`, held by the attachment beside it if one keeps it going
/// ([`Duration::WhileHolderAttached`]).
///
/// [CR 613.1b]: https://yawgatog.com/resources/magic-rules/#R6131b
fn give_control<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    permanent: Permanent<L>,
    player: Seat,
    (duration, holder): (Duration, Option<Permanent<L>>),
) -> Result<(), Full> {
    let object = permanent.into();
    if game.state.has_departures() && !game.state.players().contains(player) {
        return Ok(());
    }
    // Taking the permanent before this one may have left the layer results out of date.
    layers::refresh(game.state, game.table, game.sink)?;
    let kept = game.state.controller(permanent.slot()) == player;
    let control = Continuous::Layer(permanent, LayerChange::Control(player));
    if let Some(holder) = holder {
        bound::start_held(game, resolution, holder, control, duration)?;
    } else {
        start(game, resolution, control, duration)?;
    }
    // A player who controlled it already has not come to control it now, so it stays as ready to
    // attack as it was (see CR 302.6): "unless the creature has been under its controller's
    // control continuously since their most recent turn began."
    if kept {
        return Ok(());
    }
    game.state.set_summoning_sick(permanent, true);
    // See CR 702.30a: a permanent with echo now owes its echo cost to its new controller.
    if game.table.can(Capability::Echo) {
        crate::keywords::echo::came_under_control(game.state, game.table, permanent)?;
    }
    if game.table.can(Capability::ReadsControlTurn) {
        game.state.remember_came_under_control(permanent.slot())?;
    }
    game.settle(Event::GainControl { object, player })
}

/// "Gain control of [permanents]" ([`Modification::Control`]) and "[player] gains control of
/// [permanents]" ([`Modification::ControlBy`]), for each part of a resolving effect that says
/// so. False when one names no player, as a target that has become illegal does, so the effect
/// does nothing. A permanent that the player can't gain control of stays as it is
/// ([`rule_change::obtainable`]).
pub(crate) fn change_control<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    modifications: &[Modification],
    lasting: (Duration, Option<Permanent<L>>),
) -> Result<bool, Full> {
    for modification in modifications {
        let player = if let Modification::ControlBy(player) = modification {
            run.one(**player)
        } else if let Modification::Control = modification {
            Some(run.resolution().entry.controller())
        } else {
            continue;
        };
        let Some(player) = player else {
            return Ok(false);
        };
        let mut left = rule_change::obtainable(run.game(), permanents, player)?;
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let (game, resolution) = run.resolving();
            give_control(game, resolution, permanent, player, lasting)?;
        }
        control_changes::changed(run.game())?;
    }
    Ok(true)
}

/// [`ChoiceEffect::ControlAtRandom`](vellum_card::ChoiceEffect::ControlAtRandom): "for each
/// [of the permanents], choose a player at random. Then each player gains control of each
/// permanent for which they were chosen." Every player is chosen first, and the permanents then
/// change hands together, indefinitely (see CR 611.2a). A stack of tokens is taken apart, since
/// each token is a permanent of its own. The outcome is every permanent a player was chosen for.
///
/// The body's record of random outcomes is short, and a board can hold far more permanents than
/// it has room for. So two dice make a seed, and each permanent's player is derived from the
/// seed and its place in game order.
#[cold]
#[inline(never)]
pub(crate) fn at_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let slots = run.permanents(objects).slots();
    let roller = run.resolution().entry.controller();
    let game = run.game();
    let order = game.state.in_game_order(game.table, slots)?;
    let players: Vec<Seat> = game.state.players().in_seat_order().collect();
    let count = u32::try_from(players.len()).unwrap_or(1);
    let seed = u64::from(below(game.state, game.sink, roller, SEED_SIDES)?) * u64::from(SEED_SIDES)
        + u64::from(below(game.state, game.sink, roller, SEED_SIDES)?);
    let mut chosen = Vec::new();
    let mut all = Bitboard::EMPTY;
    for &slot in order.iter() {
        let Some(mut permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        loop {
            let stacked = L::Multiplicity::SUPPORTED && game.state.multiplicity(slot) > 1;
            if stacked {
                permanent = split_permanent(game.state, game.sink, permanent)?;
            }
            let at = mixed(seed + chosen.len() as u64) % u64::from(count.max(1));
            chosen.push((
                permanent,
                players[usize::try_from(at).map_err(|_| Full::here())?],
            ));
            all.insert(permanent.slot());
            if !stacked {
                break;
            }
            let Some(rest) = game.state.permanent_at(slot) else {
                break;
            };
            permanent = rest;
        }
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    chosen.retain(|&(permanent, player)| {
        !rule_change::cant_gain_control(game.state, game.table, permanent.slot(), player)
    });
    for (permanent, player) in chosen {
        let (game, resolution) = run.resolving();
        give_control(
            game,
            resolution,
            permanent,
            player,
            (Duration::Indefinite, None),
        )?;
    }
    control_changes::changed(run.game())?;
    Ok(Outcome::acted_on(run.state(), all))
}

/// The faces of each of the two dice that make [`at_random`]'s seed: the most one die has.
const SEED_SIDES: u32 = u8::MAX as u32;

/// `n` scrambled so that neighboring numbers give unrelated results (the `SplitMix64` finalizer).
const fn mixed(n: u64) -> u64 {
    let mut z = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The two objects whose control an effect exchanges, controlled by different players.
#[derive(Clone, Copy)]
enum Exchange<L: Layout> {
    Permanents(Permanent<L>, Permanent<L>),
    WithSpell(Permanent<L>, Spell<L>),
}

/// The exchange of `first` and `second` that can be completed now, if there is one.
///
/// [CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a): "When such a spell or
/// ability resolves, if the entire exchange can't be completed, no part of the exchange
/// occurs." A side that names no permanent and no spell on the stack, as a target that has
/// become illegal or an object that has left its zone names none, exchanges nothing.
///
/// [CR 701.12b](https://yawgatog.com/resources/magic-rules/#R70112b): "If, on the other hand,
/// those permanents are controlled by the same player, the exchange effect does nothing."
///
/// Nor can one be completed that would give a player a permanent they can't gain control of
/// ([`rule_change::cant_gain_control`]).
fn exchange_of<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Option<Exchange<L>> {
    let s = run.state();
    if let Some((a, b)) = two_permanents(run, first, second) {
        let (of_a, of_b) = (s.controller(a.slot()), s.controller(b.slot()));
        let barred = |permanent: Permanent<L>, player| {
            rule_change::cant_gain_control(s, run.scene().t, permanent.slot(), player)
        };
        return (of_a != of_b && !barred(a, of_b) && !barred(b, of_a))
            .then_some(Exchange::Permanents(a, b));
    }
    if first == second {
        return None;
    }
    exchange_with_spell(run, first, second)
}

/// The two different permanents that `first` and `second` name, if each is one still there. One
/// operand twice is "two target permanents": the two exchange with each other. With one of them an
/// illegal target, one is left and nothing happens (see CR 701.12a).
pub(super) fn two_permanents<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Option<(Permanent<L>, Permanent<L>)> {
    let (a, b) = if first == second {
        let named = run.permanents(first).slots();
        if run.state().each_token(named).count() != 2 {
            return None;
        }
        // Two tokens of one stack have one controller, so there is nothing to exchange.
        let mut slots = named.one_per_stack().sorted(|slot| slot).into_iter();
        (slots.next()?, slots.next()?)
    } else {
        run.sole_permanent(first).zip(run.sole_permanent(second))?
    };
    let s = run.state();
    let (Some(a), Some(b)) = (s.permanent_at(a), s.permanent_at(b)) else {
        unreachable!("the permanents an instruction names are on the battlefield");
    };
    (a != b).then_some((a, b))
}

/// [`exchange_of`] a permanent and a spell on the stack, whichever of the two is named first:
/// "exchange control of this creature and that spell".
#[cold]
#[inline(never)]
fn exchange_with_spell<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Option<Exchange<L>> {
    let s = run.state();
    [(first, second), (second, first)]
        .into_iter()
        .find_map(|(permanent, spell)| {
            let permanent = s.permanent_at(run.sole_permanent(permanent)?)?;
            let spell = s.spell(s.object_ref(run.scene().sole(spell)?))?;
            let caster = s.controller(spell.slot());
            (s.controller(permanent.slot()) != caster
                && !rule_change::cant_gain_control(s, run.scene().t, permanent.slot(), caster))
            .then_some(Exchange::WithSpell(permanent, spell))
        })
}

/// Whether "exchange control of [first] and [second]" would do anything now. Where it
/// would not, a player who "may" exchange them is not asked (see CR 608.2d): "The player
/// can’t choose an option that’s illegal or impossible".
pub(crate) fn can_exchange<L: Layout>(
    run: &Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> bool {
    exchange_of(run, first, second).is_some()
}

/// [`Effect::ExchangeControl`](vellum_card::Effect::ExchangeControl): "exchange control of
/// [first] and [second]", two permanents or a permanent and a spell. The outcome is the two
/// objects, if they were exchanged ([`exchange_of`] says when they are not).
///
/// [CR 701.12b](https://yawgatog.com/resources/magic-rules/#R70112b): "When control of two
/// permanents is exchanged, if those permanents are controlled by different players, each of
/// those players simultaneously gains control of the permanent that was controlled by the
/// other player." The two changes of control are layer-2 effects that begin together, with one
/// timestamp, and last for the rest of the game
/// ([CR 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a): "If no duration is
/// stated, it lasts until the end of the game."). Neither permanent has been under its new
/// controller's control since their most recent turn began
/// (see [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)).
///
/// No layer applies to a spell, whose controller changes on its stack entry
/// ([`State::take_spell`](crate::state::State::take_spell)), so that a permanent spell enters
/// under its new controller's control (see CR 608.3a).
pub(crate) fn exchange_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Objects,
    second: Objects,
) -> Result<Outcome<L>, Full> {
    match exchange_of(run, first, second) {
        None => Ok(Outcome::NOTHING),
        Some(Exchange::Permanents(a, b)) => exchange_permanents(run, a, b),
        Some(Exchange::WithSpell(permanent, spell)) => exchange_for_spell(run, permanent, spell),
    }
}

/// [`ChoiceEffect::ExchangeChosenControl`](vellum_card::ChoiceEffect): "choose any number of
/// creatures target player controls. Choose the same number of creatures another target player
/// controls. Those players exchange control of those creatures." The ability's controller makes
/// both choices as it resolves (see CR 608.2d), and no more of the first player's than the second
/// has, so that the exchange can be done whole (see
/// [CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a): "if the entire exchange
/// can't be completed, no part of the exchange occurs"). The changes of control begin together,
/// with one timestamp, as for [`exchange_instruction`]. The outcome is the permanents exchanged.
#[cold]
#[inline(never)]
pub(crate) fn exchange_chosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
    between: Players,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    // A target that has become illegal is not among them.
    let players: Vec<Seat> = run.in_turn_order(between).collect();
    let &[first, second] = players.as_slice() else {
        return Ok(Outcome::NOTHING);
    };
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let pool_of = |player: Seat| {
        let theirs = (run.state().in_zone(crate::state::Zone::Battlefield))
            .filter(|slot| run.state().controller(slot) == player);
        run.scene().passing(theirs, among)
    };
    let (ours, theirs) = (pool_of(first), pool_of(second));
    let most = (run.state().each_token(ours).count()).min(run.state().each_token(theirs).count());
    let most = u32::try_from(most).unwrap_or(u32::MAX);
    if most == 0 {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let prompt = Prompt::new(Purpose::Choose);
    let shown = |n: u32| prompt.most(u16::try_from(n).unwrap_or(u16::MAX));
    let (game, resolution) = run.resolving();
    let a = choices::pick_up_to(game, resolution, you, ours, 0, most, shown(most))?;
    let n = u32::try_from(game.state.each_token(a).count()).unwrap_or(u32::MAX);
    if n == 0 {
        return Ok(Outcome::NOTHING);
    }
    let b = choices::pick_up_to(game, resolution, you, theirs, n, n, shown(n))?;
    let claims: Vec<(L::Slot, Seat)> = [(a, second), (b, first)]
        .into_iter()
        .flat_map(|(chosen, taker)| {
            let slots = chosen.one_per_stack().sorted(|slot| slot).into_iter();
            slots.map(move |slot| (slot, taker))
        })
        .collect();
    // All of the exchange or none of it.
    if claims
        .iter()
        .any(|&(slot, taker)| rule_change::cant_gain_control(game.state, game.table, slot, taker))
    {
        return Ok(Outcome::NOTHING);
    }
    Ok(take(game, resolution, &claims)?)
}

/// Each taker of `claims` gains control of the permanent beside them, all at once and for the rest
/// of the game (see CR 611.2a). One that the taker can't gain control of stays where it is. The
/// outcome is the permanents that changed control.
pub(crate) fn take_all<L: Layout>(
    run: &mut Run<'_, '_, L>,
    claims: &[(L::Slot, Seat)],
) -> Result<Outcome<L>, Full> {
    let (game, resolution) = run.resolving();
    let claims: Vec<(L::Slot, Seat)> = (claims.iter().copied())
        .filter(|&(slot, taker)| {
            !rule_change::cant_gain_control(game.state, game.table, slot, taker)
        })
        .collect();
    take(game, resolution, &claims)
}

/// Gives control of each permanent of `claims` to the player beside it, with one timestamp.
fn take<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    claims: &[(L::Slot, Seat)],
) -> Result<Outcome<L>, Full> {
    let mut changes = Vec::new();
    for &(slot, taker) in claims {
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        let permanent = split_permanent(game.state, game.sink, permanent)?;
        changes.push((permanent, taker));
    }
    if changes.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let effects: Vec<_> = (changes.iter())
        .map(|&(permanent, taker)| Continuous::Layer(permanent, LayerChange::Control(taker)))
        .collect();
    (game.state).start_effects(resolution.entry.card(), &effects, Duration::Indefinite)?;
    layers::refresh(game.state, game.table, game.sink)?;
    let mut taken = Bitboard::EMPTY;
    for (permanent, taker) in changes {
        came_under_control(game, permanent, taker)?;
        taken.insert(permanent.slot());
    }
    control_changes::changed(game)?;
    Ok(Outcome::acted_on(game.state, taken))
}

/// Has `player` gain control of `permanent` for the rest of the game by the permanent's own
/// replacement effect, which no spell or ability on the stack carries out. The effect outlasts the
/// ability that started it (see CR 611.2a). An attacking or blocking creature leaves combat at once
/// (see CR 506.4), also where a blocker goes from one defending player to another.
pub(crate) fn give_for_good<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
    player: Seat,
) -> Result<(), Full> {
    let card = game.state.card_really_is(permanent.slot());
    let control = Continuous::Layer(permanent, LayerChange::Control(player));
    game.state
        .start_effect(card, control, Duration::Indefinite)?;
    if *game.state.object(permanent.slot()).combat() != CombatRole::None {
        game.state.remove_from_combat(permanent);
    }
    layers::refresh(game.state, game.table, game.sink)?;
    came_under_control(game, permanent, player)?;
    control_changes::changed(game)
}

/// Exchanges control of two permanents that different players control.
fn exchange_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    a: Permanent<L>,
    b: Permanent<L>,
) -> Result<Outcome<L>, Full> {
    let (game, resolution) = run.resolving();
    // Of several identical tokens kept as one object, only one is exchanged.
    let a = split_permanent(game.state, game.sink, a)?;
    let b = split_permanent(game.state, game.sink, b)?;
    let (a_controller, b_controller) = (
        game.state.controller(a.slot()),
        game.state.controller(b.slot()),
    );
    let exchange = [
        Continuous::Layer(a, LayerChange::Control(b_controller)),
        Continuous::Layer(b, LayerChange::Control(a_controller)),
    ];
    (game.state).start_effects(resolution.entry.card(), &exchange, Duration::Indefinite)?;
    layers::refresh(game.state, game.table, game.sink)?;
    for (permanent, player) in [(a, b_controller), (b, a_controller)] {
        came_under_control(game, permanent, player)?;
    }
    control_changes::changed(game)?;
    let mut exchanged = Bitboard::single(a.slot());
    exchanged.insert(b.slot());
    Ok(Outcome::acted_on(game.state, exchanged))
}

/// Exchanges control of `permanent` and `spell`, on the stack, that different players control.
#[cold]
#[inline(never)]
fn exchange_for_spell<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: Permanent<L>,
    spell: Spell<L>,
) -> Result<Outcome<L>, Full> {
    let (game, resolution) = run.resolving();
    // Of several identical tokens kept as one object, only one is exchanged.
    let permanent = split_permanent(game.state, game.sink, permanent)?;
    let object = spell.into();
    let (taker, caster) = (
        game.state.controller(permanent.slot()),
        game.state.controller(spell.slot()),
    );
    let control = Continuous::Layer(permanent, LayerChange::Control(caster));
    (game.state).start_effects(resolution.entry.card(), &[control], Duration::Indefinite)?;
    let moved = game.state.take_spell(spell, taker)?;
    debug_assert!(moved, "the spell is on the stack under another player");
    layers::refresh(game.state, game.table, game.sink)?;
    came_under_control(game, permanent, caster)?;
    game.settle(Event::GainControl {
        object,
        player: taker,
    })?;
    control_changes::changed(game)?;
    let mut exchanged = Bitboard::single(permanent.slot());
    exchanged.insert(spell.slot());
    Ok(Outcome::acted_on(game.state, exchanged))
}

/// Records that a permanent entering the battlefield came under its controller's control this turn.
#[inline]
pub(crate) fn entered<L: Layout>(
    s: &mut crate::state::State<L>,
    t: &crate::table::GameTable,
    slot: L::Slot,
) -> Result<(), Full> {
    if t.can(Capability::ReadsControlTurn) {
        s.remember_came_under_control(slot)?;
    }
    Ok(())
}

/// Notes that `permanent` has just come under `player`'s control.
fn came_under_control<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
    player: Seat,
) -> Result<(), Full> {
    let permanent = (game.state.permanent(permanent.into())).expect("a permanent changing control");
    game.state.set_summoning_sick(permanent, true);
    if game.table.can(Capability::Echo) {
        crate::keywords::echo::came_under_control(game.state, game.table, permanent)?;
    }
    if game.table.can(Capability::ReadsControlTurn) {
        game.state.remember_came_under_control(permanent.slot())?;
    }
    let object = permanent.into();
    game.settle(Event::GainControl { object, player })
}
