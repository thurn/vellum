//! Damage ([CR 120](https://yawgatog.com/resources/magic-rules/#R120)).
//!
//! Implements: CR 120, CR 120.3b, CR 120.3d, CR 609.7a, CR 615.3, CR 702.2d, CR 702.2e, CR 702.15b, CR 702.15c, CR 702.15d, CR 702.15e, CR 702.54a, CR 702.80b, CR 702.80c, CR 702.90d, CR 702.90e, CR 702.164b, CR 702.164c

use vellum_card::prompt::Purpose;
use vellum_card::{
    Amount, Filter, Keywords, Objects, Players, PreventSide, Prevention, Prompt, Recipients, Types,
    Words,
};

use vellum_kernel::reference::Permanent;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::stacks;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::Prevented;
use crate::replacement::event::Recipient;
use crate::state::{
    ChosenSource, Continuous, CounterKind, DelayedTrigger, Duration, ObjectRef, Shield,
    ShieldLimit, ShieldScope, StackEntry, State, Subject, ZoneKey,
};
use crate::table::{Capability, GameTable};
use crate::{continuous, continuous::rule_change, interpret::choices, replacement};

pub(crate) mod excess;
mod in_combat;
mod one_gain;

pub(crate) use in_combat::dealt_in_combat;
pub(crate) use one_gain::OneGain;

/// Deals `amount` damage from `source` to a player or a permanent, combat damage with
/// `combat` ([CR 120.3](https://yawgatog.com/resources/magic-rules/#R1203)). A permanent that
/// has left the battlefield is dealt none.
///
/// [CR 120.3a](https://yawgatog.com/resources/magic-rules/#R1203a): "Damage dealt to a player
/// by a source without infect causes that player to lose that much life."
///
/// [CR 120.3c](https://yawgatog.com/resources/magic-rules/#R1203c): "Damage dealt to a
/// planeswalker causes that many loyalty counters to be removed from that planeswalker."
///
/// [CR 120.3e](https://yawgatog.com/resources/magic-rules/#R1203e): "Damage dealt to a
/// creature by a source with neither wither nor infect causes that much damage to be marked on
/// that creature."
///
/// The damage is proposed first and its replacement and prevention effects applied
/// ([`replacement::damage`]); damage they prevent is not dealt, and no lifelink comes of it.
/// Returns how much was dealt, after them (see [CR 615.1]): prevention effects "apply to damage
/// and modify how much damage, if any, is dealt", so "damage dealt this way" counts none
/// that was prevented.
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
#[inline]
pub fn deal<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
) -> Result<L::Count, Full> {
    dealt(game, source, to, amount, combat, false, None).map(|(amount, ..)| amount)
}

/// [`deal`], which also returns what was dealt the damage once replacement effects applied
/// (one may have dealt it to another recipient), and whether a shield counter's prevention
/// effect applied to it. `shielded` says one already removed a counter from the recipient for
/// damage dealt at the same time ([`replacement::Damage::shielded`]), and `together` keeps the
/// counters that preventing the damage of several sources puts ([`Prevented`]).
#[inline]
pub(crate) fn dealt<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<(L::Count, Recipient<L>, bool), Full> {
    dealt_gaining::<L, true>(game, source, to, amount, combat, shielded, together)
        .map(|(amount, to, shielded, _)| (amount, to, shielded))
}

/// [`dealt`], which also returns the player the damage's lifelink gives life to, and gives it
/// to them only with `GAIN`. Without, the caller gains it later: combat damage does, so that one
/// source with lifelink causes one life gain event, however many recipients it dealt damage to
/// (see CR 702.15e).
#[inline]
pub(crate) fn dealt_gaining<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<Gained<L>, Full> {
    if amount.is_zero() {
        return Ok((L::Count::ZERO, to, shielded, None));
    }
    let proposal = replacement::Damage {
        source,
        to,
        amount,
        combat,
        preventable: true,
        shielded,
    };
    let replacement::Damage {
        source,
        to,
        amount,
        combat,
        shielded,
        ..
    } = replacement::damage(game, proposal, together)?;
    if amount.is_zero() {
        return Ok((L::Count::ZERO, to, shielded, None));
    }
    let (amount, to, lifelink) = apply::<L, GAIN>(game, source, to, amount, combat)?;
    Ok((amount, to, shielded, lifelink))
}

/// How much damage was dealt, to what, and who its lifelink gives life to if the caller gains
/// it ([`dealt_gaining`]).
pub(crate) type Dealt<L> = (<L as Layout>::Count, Recipient<L>, Option<Seat>);

/// [`Dealt`] with whether a shield counter's prevention effect applied to the damage, in the
/// order [`dealt_gaining`] returns them: amount, recipient, shielded, lifelink.
pub(crate) type Gained<L> = (<L as Layout>::Count, Recipient<L>, bool, Option<Seat>);

/// Notes that `player` was dealt damage this turn, for bloodthirst ([CR 702.54a]): "If an
/// opponent was dealt damage this turn, this permanent enters with N +1/+1 counters on it."
/// Only damage more than 0 reaches here, after prevention, and damage to a planeswalker is
/// dealt to the planeswalker, not its controller. The caller asks the table first, so a game
/// with no card that reads the flag pays one test.
///
/// [CR 702.54a]: https://yawgatog.com/resources/magic-rules/#R70254a
#[cold]
#[inline(never)]
fn note_dealt_damage<L: Layout>(game: &mut Game<'_, L>, player: Seat) {
    game.state
        .flag_turn(game.table, crate::state::TurnFlag::DealtDamage, player);
}

/// Deals combat damage from a stacked token source (`mult > 1`) in `Large`, scaling per-token
/// damage, modifiers, and lifelink by `mult` in O(1) without splitting the attacking stack.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, reason = "the parts of one damage event")]
pub(crate) fn dealt_stacked<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    per_token: L::Count,
    mult: u64,
    combat: bool,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<Gained<L>, Full> {
    if per_token.is_zero() {
        return Ok((L::Count::ZERO, to, shielded, None));
    }
    let (source, to, amount, combat, shielded) = if game.state().has_prevention_shields()
        || replacement::puts_counters(game.state(), game.table(), to)
    {
        let proposed = stacks::scale_damage::<L>(per_token, mult);
        let replaced = replacement::damage(
            game,
            replacement::Damage {
                source,
                to,
                amount: proposed,
                combat,
                preventable: true,
                shielded,
            },
            together,
        )?;
        if replaced.amount.is_zero() {
            return Ok((L::Count::ZERO, replaced.to, replaced.shielded, None));
        }
        (
            replaced.source,
            replaced.to,
            replaced.amount,
            replaced.combat,
            replaced.shielded,
        )
    } else {
        let replaced = replacement::damage(
            game,
            replacement::Damage {
                source,
                to,
                amount: per_token,
                combat,
                preventable: true,
                shielded,
            },
            together,
        )?;
        if replaced.amount.is_zero() {
            return Ok((L::Count::ZERO, replaced.to, replaced.shielded, None));
        }
        let total = stacks::scale_damage::<L>(replaced.amount, mult);
        (
            replaced.source,
            replaced.to,
            total,
            replaced.combat,
            replaced.shielded,
        )
    };
    let (amount, to, lifelink) = apply::<L, GAIN>(game, source, to, amount, combat)?;
    Ok((amount, to, shielded, lifelink))
}

/// Deals `amount` damage, already past its replacement and prevention effects, from `source`
/// to `to`: what [`dealt`] and [`dealt_stacked`] both do once they know how much is dealt.
/// Returns how much was dealt and to what, none to a permanent that has left the battlefield,
/// and without `GAIN` the player its lifelink gives life to, which the caller gains.
#[inline]
fn apply<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
) -> Result<Dealt<L>, Full> {
    // Read before the damage: a player's lower life total may make a static ability's layer
    // results stale (`Inputs::LIFE`), and lifelink uses the source as it was when it dealt the
    // damage.
    let (keywords, lifelink) = source_abilities(game.state, game.table, source);
    let as_counters = deals_counters(keywords);
    let mut counters_on = None;
    // The player who lost life to noncombat damage, in a game with a trigger on it.
    let mut lost_life = None;
    let mut battle = false; // whether a permanent dealt damage may be a battle
    let e = match to {
        // A player whose life total can't change is still dealt the damage, and loses no life
        // (see [CR 119.8](https://yawgatog.com/resources/magic-rules/#R1198)): "If an effect says
        // that a player can't lose life, that player can't make an exchange such that the
        // player's life total would become lower".
        Recipient::Player(p) => {
            if game.table.can(Capability::DealtDamageThisTurn) {
                note_dealt_damage(game, p);
            }
            // Damage from a source with infect loses no life (see CR 120.3a).
            let loses_life = !keywords.contains(Keywords::INFECT)
                && rule_change::life_can_change(game.state, game.table, p);
            if loses_life
                && game
                    .table
                    .can_either(Capability::LifeLost, Capability::Speed)
                && life::lost_to_damage(game.state, game.table, p, amount, combat)?
            {
                lost_life = Some(p);
            }
            game.state
                .damage_player(source, p, amount, combat, loses_life)?
        }
        Recipient::Permanent(r) => {
            let Some(permanent) = game.state.permanent(r) else {
                return Ok((L::Count::ZERO, to, None));
            };
            // CR 120.8: "If a source would deal 0 damage, it does not deal damage at all."
            // Only damage left after prevention reaches this point, including infect.
            if game.table.can(Capability::PermanentDamaged)
                && !game.state.was_damaged(permanent.slot())
            {
                game.state
                    .remember(permanent.slot(), vellum_kernel::state::Memo::Damaged)?;
            }
            battle = game.table.can(Capability::Battles);
            if L::Multiplicity::SUPPORTED && combat && game.state.multiplicity(permanent.slot()) > 1
            {
                let (e, counters) =
                    mark_stacked_blocker_damage(game, source, permanent, amount, combat, keywords)?;
                counters_on = counters;
                e
            } else if as_counters {
                // Read before the damage, which may remove loyalty the layers read.
                counters_on = game
                    .state
                    .derived(permanent.slot())
                    .types
                    .contains(Types::CREATURE)
                    .then_some((permanent, amount));
                let deathtouch = keywords.contains(Keywords::DEATHTOUCH);
                game.state
                    .damage_as_counters(source, permanent, amount, combat, deathtouch)?
            } else if keywords.contains(Keywords::DEATHTOUCH) {
                game.state
                    .mark_deathtouch_damage(source, permanent, amount, combat)?
            } else {
                game.state.mark_damage(source, permanent, amount, combat)?
            }
        }
    };
    game.settle(e)?;
    if battle {
        super::battles::damaged(game, to, amount)?;
    }
    if let Some(player) = lost_life {
        life::lost(game.state, game.table, player, amount)?;
    }
    if as_counters {
        let by = source_controller(game.state, source);
        damage_counters(game, to, counters_on, amount, keywords, by)?;
    }
    let lifelink = match lifelink {
        Some(controller) if GAIN => {
            life::gain(game, controller, amount.to_layout().ok_or(Full::here())?)?;
            None
        }
        later => later,
    };
    if combat && let Recipient::Player(player) = to {
        // Toxic adds to combat damage dealt to a player (see CR 702.164c).
        if game.table.can(Capability::DamageKeywords) {
            toxic(game, source, player)?;
        }
        // Combat damage from a commander counts toward the 21 that loses the game (see
        // CR 903.10a). The card is the commander, so a copy of one, another object, counts
        // nothing.
        if crate::state::State::<L>::KEEPS_COMMAND_ZONE && game.state.is_commander(source.slot) {
            game.state
                .add_commander_damage(player, source.slot, amount.to_u64());
        }
    }
    Ok((amount, to, lifelink))
}

/// Whether infect or wither makes this source deal damage to creatures as -1/-1 counters
/// ([CR 702.90d]): "If an object is no longer in the zone it’s expected to be in as an effect
/// causes it to deal damage, its last known information is used to determine whether it had
/// infect." [CR 702.80b] says the same of wither. Both work from any zone ([CR 702.90e]): "The
/// infect rules function no matter what zone an object with infect deals damage from." So
/// does wither ([CR 702.80c]): "The wither rules function no matter what zone an object with
/// wither deals damage from."
///
/// [CR 702.80b]: https://yawgatog.com/resources/magic-rules/#R70280b
/// [CR 702.80c]: https://yawgatog.com/resources/magic-rules/#R70280c
/// [CR 702.90d]: https://yawgatog.com/resources/magic-rules/#R70290d
/// [CR 702.90e]: https://yawgatog.com/resources/magic-rules/#R70290e
fn deals_counters(keywords: Keywords) -> bool {
    keywords.intersects(Keywords::DAMAGE_AS_COUNTERS)
}

/// The controller of a source of damage with infect or wither, as it is or as it last existed
/// (see CR 608.2h): a source with those keywords is there or has last known information.
#[cold]
#[inline(never)]
fn source_controller<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> Seat {
    let controller = if s.is_current(source) {
        s.controller_or_owner(source.slot)
    } else {
        s.last_known(source).map(|known| known.derived.controller)
    };
    controller.unwrap_or_else(|| s.turn().active())
}

/// What damage from a source with infect or wither (its `keywords`) does instead of marking
/// damage or losing life, once its damage event has been noted. A creature dealt it gets that
/// many -1/-1 counters ([CR 120.3d]): "Damage dealt to a creature by a source with wither
/// and/or infect causes that source’s controller to put that many -1/-1 counters on that
/// creature." `counters_on` is that creature, if the permanent was one as it was dealt the
/// damage, and how many each of its tokens gets, which a stack of tokens divides. `by` is the
/// source's controller. A
/// player dealt damage by a source with infect gets poison counters ([CR 120.3b]): "Damage
/// dealt to a player by a source with infect causes that source’s controller to give the
/// player that many poison counters." A player who can't lose life still gets them. Counter
/// replacement effects apply to the -1/-1 counters, which a rule puts there rather than an
/// effect.
///
/// [CR 120.3b]: https://yawgatog.com/resources/magic-rules/#R1203b
/// [CR 120.3d]: https://yawgatog.com/resources/magic-rules/#R1203d
#[cold]
#[inline(never)]
fn damage_counters<L: Layout>(
    game: &mut Game<'_, L>,
    to: Recipient<L>,
    counters_on: CountersOn<L>,
    amount: L::Count,
    keywords: Keywords,
    by: Seat,
) -> Result<(), Full> {
    match to {
        Recipient::Player(player) if keywords.contains(Keywords::INFECT) => {
            crate::zones::counters::give_player_counters(game, player, CounterKind::Poison, amount)
        }
        Recipient::Player(_) => Ok(()),
        Recipient::Permanent(_) => {
            let Some((permanent, count)) = counters_on else {
                return Ok(());
            };
            let by = crate::zones::counters::Putter::other(by);
            crate::zones::counters::add(game, permanent, CounterKind::MinusOne, count, by)
        }
    }
}

/// Gives `player`, just dealt combat damage by `source`, poison counters for its toxic
/// ([CR 702.164c]): "Combat damage dealt to a player by a creature with toxic causes that
/// creature’s controller to give the player a number of poison counters equal to that
/// creature’s total toxic value, in addition to the damage’s other results." Its total is the
/// sum of its toxic abilities' N ([CR 702.164b]): "A creature’s total toxic value is the sum of
/// all N values of toxic abilities that creature has." How much damage it dealt does not
/// matter once it dealt some. A source that is no longer a creature on the battlefield has no
/// toxic to read.
///
/// [CR 702.164b]: https://yawgatog.com/resources/magic-rules/#R702164b
/// [CR 702.164c]: https://yawgatog.com/resources/magic-rules/#R702164c
#[cold]
#[inline(never)]
fn toxic<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
) -> Result<(), Full> {
    let s = game.state();
    if !s.is_current(source) || !s.object(source.slot).on_battlefield() {
        return Ok(());
    }
    if !s.derived(source.slot).types.contains(Types::CREATURE) {
        return Ok(());
    }
    let total: u64 = s
        .abilities(game.table(), source.slot)
        .filter_map(|(_, ability)| {
            let n = ability.toxic_value()?;
            crate::coverage::hit(ability);
            Some(u64::from(n))
        })
        .sum();
    if total == 0 {
        return Ok(());
    }
    let count = L::Count::try_from_u64(total).ok_or(Full::here())?;
    crate::zones::counters::give_player_counters(game, player, CounterKind::Poison, count)
}

/// A stack of tokens dealt damage by a source with infect or wither, and how many -1/-1
/// counters each token gets in place of marked damage.
type CountersOn<L> = Option<(Permanent<L>, <L as Layout>::Count)>;

/// Marks `amount` combat damage on a stacked creature (`multiplicity > 1`) by killing
/// `min(M, D / T)` tokens (or `min(M, D)` with deathtouch): peels the killed tokens into a doomed
/// stack with lethal damage marked while leaving the `M - killed` survivors undamaged. If `D` is
/// nonzero but less than one token's toughness, peels 1 token to carry the nonlethal damage.
/// From a source with infect or wither (`keywords`, see [`deals_counters`]) no damage is
/// marked: the second value names the stack that gets -1/-1 counters instead and how many each
/// token gets, which [`damage_counters`] puts on it.
#[cold]
#[inline(never)]
fn mark_stacked_blocker_damage<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Permanent<L>,
    amount: L::Count,
    combat: bool,
    keywords: Keywords,
) -> Result<(vellum_kernel::event::Event<L>, CountersOn<L>), Full> {
    let slot = to.slot();
    let mult = game.state.multiplicity(slot);
    let deathtouch = keywords.contains(Keywords::DEATHTOUCH);
    let lethal_per_token = if deathtouch {
        1_u64
    } else {
        let s = game.state();
        let left = s.derived(slot).toughness.to_i64() - s.object(slot).damage().to_i64();
        u64::try_from(left.max(1)).expect("at least 1")
    };
    let total = amount.to_u64();
    let killed = mult.min(total / lethal_per_token);
    let (target, marked) = if killed == mult {
        (
            to,
            L::Count::try_from_u64(lethal_per_token).expect("lethal damage fits Large::Count"),
        )
    } else if killed > 0 {
        let doomed_slot = game.state.split_token_stack(game.sink, slot, killed)?;
        let doomed = game
            .state
            .permanent_at(doomed_slot)
            .expect("peeled doomed stack");
        (
            doomed,
            L::Count::try_from_u64(lethal_per_token).expect("lethal damage fits Large::Count"),
        )
    } else {
        let damaged_slot = game.state.split_token_stack(game.sink, slot, 1)?;
        let damaged = game
            .state
            .permanent_at(damaged_slot)
            .expect("peeled damaged token");
        (damaged, amount)
    };
    let mut counters = None;
    let mut event = if deals_counters(keywords) {
        counters = Some((target, marked));
        game.state
            .damage_as_counters(source, target, marked, combat, deathtouch)?
    } else if deathtouch {
        game.state
            .mark_deathtouch_damage(source, target, marked, combat)?
    } else {
        game.state.mark_damage(source, target, marked, combat)?
    };
    if let vellum_kernel::event::Event::Damage {
        amount: ref mut event_amount,
        ..
    } = event
    {
        *event_amount = amount;
    }
    Ok((event, counters))
}

/// The source's keywords and the player who gains life from its lifelink. Read both from
/// the same object, even when the card has since returned under another player's control.
/// Per [CR 702.15c], "its last known information is used to determine whether it had
/// lifelink." Deathtouch works the same way ([CR 702.2e]): "its last known information is
/// used to determine whether it had deathtouch".
///
/// [CR 702.15b] says "Damage dealt by a source with lifelink causes that source's controller,
/// or its owner if it has no controller, to gain that much life". This applies in every zone
/// ([CR 702.15d]): "The lifelink rules function no matter what zone an object with lifelink
/// deals damage from." So does deathtouch ([CR 702.2d]): "The deathtouch rules function no
/// matter what zone an object with deathtouch deals damage from."
///
/// [CR 702.2d]: https://yawgatog.com/resources/magic-rules/#R7022d
/// [CR 702.2e]: https://yawgatog.com/resources/magic-rules/#R7022e
/// [CR 702.15b]: https://yawgatog.com/resources/magic-rules/#R70215b
/// [CR 702.15c]: https://yawgatog.com/resources/magic-rules/#R70215c
/// [CR 702.15d]: https://yawgatog.com/resources/magic-rules/#R70215d
#[inline]
pub(crate) fn source_abilities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
) -> (Keywords, Option<Seat>) {
    let (keywords, controller) = if s.is_current(source) && !s.object(source.slot).is_phased_out() {
        (
            s.keywords(t, source.slot),
            s.controller_or_owner(source.slot),
        )
    } else if let Some(known) = s.last_known(source) {
        (known.derived.keywords, Some(known.derived.controller))
    } else {
        return (Keywords::NONE, None);
    };
    (
        keywords,
        controller.filter(|_| keywords.contains(Keywords::LIFELINK)),
    )
}

/// [`Effect::DealDamage`](vellum_card::Effect::DealDamage): "This deals [amount] damage to
/// [recipients]": noncombat damage from the source of what is resolving
/// ([CR 120.2b](https://yawgatog.com/resources/magic-rules/#R1202b)), to each of the players
/// in turn order, then to each of the permanents in the order they entered the battlefield.
/// For "any target" ([`Recipients::Both`] of one target) only one of the two is there. The
/// outcome is the permanents dealt damage and how much was dealt in all, and it did something
/// only if it dealt damage to a player, as "If a player is dealt damage this way" asks.
///
/// An ability with no source, such as an emblem's, does nothing here
/// ([`Resolution::needed_source`](crate::resolution::Resolution::needed_source)).
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    if let Amount::Divided { spec, total } = amount {
        return divided(run, spec, total);
    }
    let (players, permanents) = parts(to);
    let amount = run.scene().amount(amount)?;
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let (mut damaged, mut dealt) = (Bitboard::EMPTY, 0_u32);
    let mut gain = OneGain::new(run.game().table);
    if let Some(players) = players {
        for player in run.in_turn_order(players) {
            let (damage, _) = gain.deal(run.game(), source, Recipient::Player(player), amount)?;
            dealt = dealt
                .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
                .ok_or(Full::here())?;
        }
    }
    let to_players = dealt > 0;
    let mut excess = excess::Excess::new(run.game().table);
    if let Some(objects) = permanents {
        let mut left = run.permanents(objects);
        damaged = left.slots();
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let to = Recipient::Permanent(permanent.into());
            let game = run.game();
            let lethal = excess.lethal(game.state, game.table, source, to);
            let (damage, to) = gain.deal(game, source, to, amount)?;
            excess.note(lethal, damage, to)?;
            dealt = dealt
                .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
                .ok_or(Full::here())?;
        }
    }
    gain.gain(run.game())?;
    excess.keep(run);
    // "If a player is dealt damage this way": what it did is damage to a player, not to a
    // permanent.
    Ok(Outcome {
        did: to_players,
        ..Outcome::of(damaged, dealt)?
    })
}

/// The players and the permanents among `to`. A division of damage is dealt by
/// [`divided`] and never comes here.
fn parts(to: Recipients) -> (Option<Players>, Option<Objects>) {
    match to {
        Recipients::Players(players) => (Some(players), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(players), Some(objects)),
    }
}

/// Deals the announced shares. The share at an illegal target's place is lost (see [CR 608.2b]):
/// "Illegal targets, if any, won't be affected by parts of a resolving spell's effect for which
/// they're illegal." See [CR 601.2d]: "Each of these targets must receive at least one of whatever
/// is being divided." A forced share is one point if several recipients remain, else the remainder.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
#[cold]
#[inline(never)]
fn divided<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spec: vellum_card::SpecIx,
    total: vellum_card::DividedTotal,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut remaining = match total {
        vellum_card::DividedTotal::Fixed(n) => L::Count::from(n),
        vellum_card::DividedTotal::X => run.resolution().entry.x,
    };
    let allocated = {
        let resolution = run.resolution();
        let legal = &run.scene().registers.legal;
        let mut allocated: L::Queue<_, { crate::state::TARGETS }> = Default::default();
        let mut targets = crate::state::placed(resolution.entry.targets.as_slice())
            .filter(|&(_, target)| target.spec() == spec)
            .peekable();
        while let Some((place, target)) = targets.next() {
            let announced = resolution.damage_shares.get(place);
            let share = if targets.peek().is_none() {
                remaining
            } else {
                announced.max(L::Count::ONE)
            };
            remaining -= share;
            if legal.contains(place) {
                allocated.push_bounded((target, share));
            }
        }
        allocated
    };
    let mut damaged = Bitboard::EMPTY;
    let mut dealt = 0_u32;
    let mut gain = OneGain::new(run.game().table);
    let mut excess = excess::Excess::new(run.game().table);
    for &(target, share) in allocated.as_slice() {
        let to = if let Some(player) = target.as_player() {
            Recipient::Player(player)
        } else {
            let object = target.as_object().expect("a permanent target");
            damaged.insert(object.slot);
            Recipient::Permanent(object)
        };
        let game = run.game();
        let lethal = excess.lethal(game.state, game.table, source, to);
        let (damage, to) = gain.deal(game, source, to, share)?;
        excess.note(lethal, damage, to)?;
        dealt = dealt
            .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
            .ok_or(Full::here())?;
    }
    gain.gain(run.game())?;
    excess.keep(run);
    Outcome::of(damaged, dealt)
}

/// [`Effect::PreventDamage`](vellum_card::Effect::PreventDamage): a prevention shield on each
/// named player or permanent until end of turn, players in turn order and then permanents in the
/// order they entered the battlefield ([CR 615.3]): "Such effects last until they're used up
/// or their duration has expired." For "a [filter] source of your choice" the controller
/// chooses the source first, among the eligible objects the filter accepts ([CR 609.7a]):
/// "The source is chosen when the effect is created." With none to choose, no shield begins.
/// The outcome is the permanents shielded.
///
/// [CR 615.3]: https://yawgatog.com/resources/magic-rules/#R6153
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
pub(crate) fn prevent_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
    prevention: Prevention,
    from: Option<&'static Filter>,
    side: PreventSide,
    combat_only: bool,
) -> Result<Outcome<L>, Stop> {
    let chosen = match from {
        None => None,
        Some(filter) => {
            let (game, resolution) = run.resolving();
            let controller = resolution.controller();
            let words = resolution.words(game);
            let candidates = sources(game, &resolution.entry, filter, controller, &words);
            if candidates.is_empty() {
                return Ok(Outcome::NOTHING);
            }
            let prompt = Prompt::new(Purpose::Choose);
            let slot = choices::pick(game, resolution, controller, candidates, prompt)?;
            Some(ChosenSource {
                object: game.state().object_ref(slot),
                face: resolution.entry.face(),
                ability: resolution.entry.ability(),
                colors: words.color_changes(),
            })
        }
    };
    let limit = match prevention {
        Prevention::All => ShieldLimit::All,
        Prevention::NextTime => ShieldLimit::NextTime,
        Prevention::Next(n) => ShieldLimit::Next(n),
    };
    let shield = Shield {
        limit,
        scope: ShieldScope::new(side, combat_only),
        from: chosen,
    };
    let (players, permanents) = parts(to);
    if let Some(players) = players {
        for player in run.in_turn_order(players) {
            let (game, resolution) = run.resolving();
            let effect = Continuous::Prevent(Subject::Player(player), shield);
            continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
        }
    }
    let Some(objects) = permanents else {
        return Ok(Outcome::NOTHING);
    };
    let shielded = run.permanents(objects);
    let mut left = shielded;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        let (game, resolution) = run.resolving();
        let effect = Continuous::Prevent(Subject::Object(permanent.into()), shield);
        continuous::start(game, resolution, effect, Duration::EndOfTurn)?;
    }
    Ok(Outcome::acted_on(run.state(), shielded.slots()))
}

/// The eligible damage sources `filter` accepts, read for `you` through `words`
/// ([CR 609.7a]): "they may choose a permanent; a spell on the stack (including a permanent
/// spell); any object referred to by an object on the stack, by a replacement or prevention
/// effect that's waiting to apply, or by a delayed triggered ability that's waiting to trigger".
/// Include the resolving entry, which the engine takes off its stack queue to run its body.
/// A slot-based choice can show only a current object. A stale reference never nominates the
/// new object in its slot (see CR 400.7).
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
fn sources<L: Layout>(
    game: &Game<'_, L>,
    resolving: &StackEntry<L>,
    filter: &Filter,
    you: Seat,
    words: &Words,
) -> Bitboard<L::Slot> {
    let s = game.state();
    let mut candidates: Bitboard<L::Slot> = s.battlefield().iter().copied().collect();
    candidates |= s.zone(ZoneKey::Stack);
    let referred = s
        .stack()
        .iter()
        .chain(std::iter::once(resolving))
        .flat_map(StackEntry::object_references)
        .chain(
            s.delayed()
                .iter()
                .flat_map(DelayedTrigger::object_references),
        )
        .chain(s.replacement_references());
    for object in referred.filter(|&object| s.is_current(object)) {
        candidates.insert(object.slot);
    }
    filter.select(s, game.table(), candidates, you, words)
}
