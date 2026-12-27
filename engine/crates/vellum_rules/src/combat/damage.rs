//! Damage ([CR 120](https://yawgatog.com/resources/magic-rules/#R120)).
//!
//! Implements: CR 120, CR 120.3b, CR 120.3d, CR 702.2d, CR 702.2e, CR 702.15b, CR 702.15c, CR 702.15d, CR 702.15e, CR 702.80b, CR 702.80c, CR 702.90d, CR 702.90e, CR 702.164b, CR 702.164c

use vellum_card::{Amount, Keywords, Objects, Recipients, Types};

use vellum_kernel::reference::Permanent;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::stacks;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::Prevented;
use crate::replacement::event::Recipient;
use crate::state::{AttackTarget, CounterKind, ObjectRef, State};
use crate::table::{Capability, GameTable};
use crate::{continuous::rule_change, replacement};

mod as_counters;
mod by_color;
mod dealer;
pub(crate) mod excess;
pub(crate) mod excess_in_combat;
pub(crate) mod excess_this_turn;
mod gathered;
pub(crate) mod held_poison;
mod in_combat;
mod life_floor;
pub(crate) mod loyalty_lost;
mod one_gain;
mod one_loyalty;
mod records;
mod shared_shield;
pub(crate) mod shields;
pub(crate) mod split;

pub(crate) use as_counters::{
    keep as keep_counters, put_kept as put_kept_counters, source_controller,
};
pub(crate) use gathered::Gathered;
pub(crate) use in_combat::dealt_in_combat;
use life_floor::LifeLoss;
pub(super) use one_gain::counts_life_gains;
pub(crate) use one_gain::{OneGain, dealt_in_all};
use records::{note_dealt_damage, note_permanent};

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
    dealt_gaining::<L, true>(game, source, to, amount, combat, true, shielded, together)
        .map(|(amount, to, shielded, _)| (amount, to, shielded))
}

/// [`dealt`], which also returns the player the damage's lifelink gives life to, and gives it
/// to them only with `GAIN`. Without, the caller gains it later: combat damage does, so that one
/// source with lifelink causes one life gain event, however many recipients it dealt damage to
/// (see CR 702.15e). With `preventable` unset an effect says this damage can't be prevented
/// ([`replacement::Damage::preventable`]).
#[inline]
#[allow(clippy::too_many_arguments, reason = "the parts of one damage event")]
pub(crate) fn dealt_gaining<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
    preventable: bool,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<Gained<L>, Full> {
    if amount.is_zero() {
        return Ok((L::Count::ZERO, to, shielded, None));
    }
    let mut together = together;
    if !combat && preventable {
        shared_shield::deal_each(game, to, &mut |game, one| {
            let together = together.as_deref_mut();
            dealt(game, source, one, amount, false, false, together).map(|_| ())
        })?;
    }
    let proposal = replacement::Damage {
        source,
        to,
        amount,
        combat,
        preventable,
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
    let (amount, to, lifelink) = apply::<L, GAIN>(game, source, to, amount, combat, None)?;
    Ok((amount, to, shielded, lifelink))
}

/// How much damage was dealt, to what, and who its lifelink gives life to if the caller gains
/// it ([`dealt_gaining`]).
pub(crate) type Dealt<L> = (<L as Layout>::Count, Recipient<L>, Option<Seat>);

/// [`Dealt`] with whether a shield counter's prevention effect applied to the damage, in the
/// order [`dealt_gaining`] returns them: amount, recipient, shielded, lifelink.
pub(crate) type Gained<L> = (<L as Layout>::Count, Recipient<L>, bool, Option<Seat>);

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
    let replaced = replaced_stacked(
        game, source, to, per_token, mult, combat, true, shielded, together,
    )?;
    if replaced.amount.is_zero() {
        return Ok((L::Count::ZERO, replaced.to, replaced.shielded, None));
    }
    let (amount, to, lifelink) = apply::<L, GAIN>(
        game,
        replaced.source,
        replaced.to,
        replaced.amount,
        replaced.combat,
        None,
    )?;
    Ok((amount, to, replaced.shielded, lifelink))
}

/// The damage a stack of `mult` tokens deals once replacement and prevention effects applied to
/// it, each token's damage `per_token`: in one amount where a shield or an ability counts all of
/// it, and otherwise replaced for one token and multiplied.
#[allow(clippy::too_many_arguments, reason = "the parts of one damage event")]
fn replaced_stacked<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    per_token: L::Count,
    mult: u64,
    combat: bool,
    preventable: bool,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<replacement::Damage<L>, Full> {
    let whole = game.state().has_prevention_shields()
        || replacement::puts_counters(game.state(), game.table(), to, combat, preventable);
    let proposal = replacement::Damage {
        source,
        to,
        amount: if whole {
            stacks::scale_damage::<L>(per_token, mult)
        } else {
            per_token
        },
        combat,
        preventable,
        shielded,
    };
    if proposal.amount.is_zero() {
        return Ok(proposal);
    }
    // What an ability counts of the damage it prevents is of every token.
    let mut own = None;
    let mut together = match together {
        None => (Prevented::while_replacing(game.state())).map(|prevented| own.insert(prevented)),
        together => together,
    };
    if let Some(prevented) = &mut together {
        if whole {
            prevented.of_stack(mult);
        } else {
            prevented.of_tokens(mult);
        }
    }
    let mut replaced = replacement::damage(game, proposal, together.as_deref_mut())?;
    if let Some(prevented) = together {
        prevented.of_tokens(1);
    }
    if let Some(own) = own {
        own.put(game)?;
    }
    if !whole && !replaced.amount.is_zero() {
        replaced.amount = stacks::scale_damage::<L>(replaced.amount, mult);
    }
    Ok(replaced)
}

/// Deals `amount` damage, already past its replacement and prevention effects, from `source`
/// to `to`: what [`dealt`] and [`dealt_stacked`] both do once they know how much is dealt.
/// Returns how much was dealt and to what, none to a permanent that has left the battlefield,
/// and without `GAIN` the player its lifelink gives life to, which the caller gains.
#[inline]
#[allow(clippy::too_many_lines, reason = "the steps of one damage event")]
fn apply<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
    combat: bool,
    combined_loss: Option<LifeLoss<L>>,
) -> Result<Dealt<L>, Full> {
    // Read before the damage: a player's lower life total may make a static ability's layer
    // results stale (`Inputs::LIFE`), and lifelink uses the source as it was when it dealt the
    // damage.
    let (keywords, lifelink) = source_abilities(game.state, game.table, source);
    let as_counters = deals_counters(keywords);
    // Read before the damage too: whose damage of which colors this is, in a game that counts it.
    let by_color = by_color::before(game, source, combat);
    let excess = excess::before(game, source, to, combat);
    let watched = excess_this_turn::Watched::before(game, source, to, combat);
    // Whose source of damage this is, read before the damage as well.
    let source_of = (game.table.can(Capability::RecordsDamageSources))
        .then(|| as_counters::source_controller(game.state, source));
    let mut counters_on = None;
    // The player who lost life to noncombat damage, and how much, in a game with a trigger on it.
    let mut lost_life = None;
    // A planeswalker's loyalty before noncombat damage, in a game with a trigger on losing it.
    let mut loyalty = None;
    let mut battle = false; // whether a permanent dealt damage may be a battle
    // What was dealt the damage: some tokens of a stack are split from it to be dealt it all.
    let mut taker = to;
    let e = match to {
        Recipient::Player(p) => {
            let infect = keywords.contains(Keywords::INFECT);
            let hurts = if infect { L::Count::ZERO } else { amount };
            let base = LifeLoss::of_damage(combined_loss, game, p, hurts)?;
            let (e, lost) = deal_to_player(game, source, p, amount, combat, base)?;
            lost_life = lost;
            e
        }
        Recipient::Permanent(r) => {
            let Some(permanent) = game.state.permanent(r) else {
                return Ok((L::Count::ZERO, to, None));
            };
            let stacked = L::Multiplicity::SUPPORTED
                && combat
                && game.state.multiplicity(permanent.slot()) > 1;
            note_permanent(game, source, permanent.slot(), amount, combat, stacked)?;
            battle = game.table.can(Capability::Battles);
            // Both read before the damage, which removes the loyalty counters.
            loyalty = loyalty_lost::before_one(game.state, game.table, permanent, combat);
            let leaves_one = game.table.can(Capability::LeavesOneLoyalty)
                && one_loyalty::is_left(game.state, game.table, permanent.slot(), amount);
            let e = if stacked {
                let (e, tokens, counters) =
                    mark_stacked_blocker_damage(game, source, permanent, amount, combat, keywords)?;
                taker = Recipient::Permanent(game.state.object_ref(tokens.slot()));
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
            };
            if leaves_one && let Recipient::Permanent(dealt) = taker {
                game.state.leave_one_loyalty(dealt.slot);
            }
            e
        }
    };
    excess_this_turn::Watched::dealt(watched, game, amount)?;
    if let Some(dealer) = by_color {
        by_color::note(game, dealer, amount)?;
    }
    // Before the event settles, which recomputes the layers that read the mark: an ability that
    // triggers on this damage sees a source that has dealt damage.
    if game.table.can(Capability::DealtDamageMark) {
        dealer::mark(game.state, source)?;
    }
    if let Some(player) = source_of {
        dealer::record(game, source, player)?;
    }
    if game.table.can(Capability::DamageBySource) {
        records::note_dealt(game.state, source, amount)?;
    }
    game.settle(e)?;
    if let Some(had) = loyalty {
        loyalty_lost::announce(game.state, game.table, &[had])?;
    }
    if battle {
        super::battles::damaged(game, to, amount)?;
    }
    if let Some((player, life)) = lost_life {
        life::lost(game.state, game.table, player, life)?;
    }
    if as_counters && !held_poison::waits(game.table, combat, to) {
        let by = as_counters::source_controller(game.state, source);
        as_counters::damage_counters(game, to, counters_on, amount, keywords, by)?;
    }
    if let Some(lethal) = excess {
        excess::offer(game, lethal, amount)?;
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
        if game.table.can(Capability::DamageKeywords) && !held_poison::holds(game.table) {
            toxic(game, source, player, amount)?;
        }
        // Combat damage from a commander counts toward the 21 that loses the game (see
        // CR 903.10a). The card is the commander, so a copy of one, another object, counts
        // nothing.
        if crate::state::State::<L>::KEEPS_COMMAND_ZONE && game.state.is_commander(source.slot) {
            game.state
                .add_commander_damage(player, source.slot, amount.to_u64());
        }
    }
    Ok((amount, taker, lifelink))
}

/// Deals `amount` damage to `player` ([CR 120.3a]): "Damage dealt to a player by a source without
/// infect causes that player to lose that much life." Returns the event and, in a game with a
/// trigger on it, the player and the life lost to noncombat damage, to be matched once the damage
/// has settled ([`life::lost`]). A replacement of losing life changes the life lost and not the
/// damage. A player whose life total can't change is still dealt the damage, and loses no life
/// (see [CR 119.8]): "If an effect says that a player can't lose life, that player can't make an
/// exchange such that the player's life total would become lower".
///
/// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
/// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
#[inline]
fn deal_to_player<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
    amount: L::Count,
    combat: bool,
    base: LifeLoss<L>,
) -> Result<(vellum_kernel::event::Event<L>, LifeLost<L>), Full> {
    // Refresh before reading player rules, in case an earlier instruction in the same resolution
    // dirtied layers, and read before noting damage, which may make the layer results stale.
    if !base.amount.is_zero()
        && !game
            .table
            .rules_of(crate::state::RuleKind::Player)
            .is_empty()
    {
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    }
    let loses_life =
        !base.amount.is_zero() && rule_change::life_can_change(game.state, game.table, player);
    if game.table.can_either(
        // [`Capability::DamageToPlayersBySource`] comes with it.
        Capability::DealtDamageThisTurn,
        Capability::CombatDamageDealt,
    ) {
        note_dealt_damage(game, source, player, amount, combat)?;
    }
    let life = if loses_life {
        base.at_most(replacement::life_lost(
            game,
            player,
            base.amount,
            base.most.is_some(),
        )?)?
    } else {
        L::Count::ZERO
    };
    let lost = loses_life
        && game
            .table
            .can_either(Capability::LifeLost, Capability::Speed)
        && life::lost_to_damage(game.state, game.table, player, life, combat)?;
    let e = (game.state).damage_player(source, player, amount, combat, life)?;
    Ok((e, lost.then_some((player, life))))
}

/// A player who lost life to noncombat damage and how much, for the triggers on losing life.
type LifeLost<L> = Option<(Seat, <L as Layout>::Count)>;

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
    amount: L::Count,
) -> Result<(), Full> {
    let each = toxic_total(game.state(), game.table(), source);
    if each == 0 {
        return Ok(());
    }
    let total = each.saturating_mul(tokens_dealing::<L>(tokens_of(game.state(), source), amount));
    // The creature's controller gives the player the counters.
    let by = game.state().controller(source.slot);
    let count = L::Count::try_from_u64(total).ok_or(Full::here())?;
    crate::zones::counters::give_player_counters(game, player, by, CounterKind::Poison, count)?;
    Ok(())
}

/// The total toxic value of `source`, 0 unless it is a creature on the battlefield: that
/// of one token for a stack of them ([`tokens_dealing`]).
fn toxic_total<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u64 {
    if !s.is_current(source)
        || !s.object(source.slot).on_battlefield()
        || !s.derived(source.slot).types.contains(Types::CREATURE)
    {
        return 0;
    }
    s.abilities(t, source.slot)
        .filter_map(|(_, ability)| {
            let n = ability.toxic_value()?;
            crate::coverage::hit(ability);
            Some(u64::from(n))
        })
        .sum()
}

/// How many creatures `source` is: 1, or the number of tokens in a stack.
pub(crate) fn tokens_of<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> u64 {
    if L::Multiplicity::SUPPORTED && s.is_current(source) {
        s.multiplicity(source.slot)
    } else {
        1
    }
}

/// How many of `tokens` creatures deal damage when they deal `amount` in all: no more than the
/// damage left after some of it was prevented.
fn tokens_dealing<L: Layout>(tokens: u64, amount: L::Count) -> u64 {
    tokens.min(amount.to_u64())
}

/// A stack of tokens dealt damage by a source with infect or wither, and how many -1/-1
/// counters each token gets in place of marked damage.
type CountersOn<L> = Option<(Permanent<L>, <L as Layout>::Count)>;

/// The event of damage dealt to a stack of tokens, the tokens that were dealt it, and the
/// counters they get in place of it.
type MarkedOnStack<L> = (vellum_kernel::event::Event<L>, Permanent<L>, CountersOn<L>);

/// Marks `amount` combat damage on a stacked creature (`multiplicity > 1`) by killing
/// `min(M, D / T)` tokens (or `min(M, D)` with deathtouch): peels the killed tokens into a doomed
/// stack with lethal damage marked while leaving the `M - killed` survivors undamaged. If `D` is
/// nonzero but less than one token's toughness, peels 1 token to carry the nonlethal damage.
/// From a source with infect or wither (`keywords`, see [`deals_counters`]) no damage is
/// marked: the last value names the stack that gets -1/-1 counters instead and how many each
/// token gets, which [`as_counters::damage_counters`] puts on it. The second value is the
/// stack of the tokens that were dealt the damage.
#[cold]
#[inline(never)]
fn mark_stacked_blocker_damage<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Permanent<L>,
    amount: L::Count,
    combat: bool,
    keywords: Keywords,
) -> Result<MarkedOnStack<L>, Full> {
    let slot = to.slot();
    let mult = game.state.multiplicity(slot);
    let deathtouch = keywords.contains(Keywords::DEATHTOUCH);
    let lethal_per_token = if deathtouch {
        1_u64
    } else {
        let s = game.state();
        let total = rule_change::lethal_total(s, game.table, slot, s.derived(slot).toughness);
        let left = total - s.object(slot).damage().to_i64();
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
    if game.table.can(Capability::ReadsDamageTaken) {
        (game.state).remember_damage_taken(target.slot(), marked)?;
    }
    records::note_damager(game, source, target.slot())?;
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
    Ok((event, target, counters))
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
/// outcome is the permanents that were dealt damage, which a replacement effect may have dealt it
/// to in place of those named, and how much was dealt in all. A permanent whose damage was all
/// prevented is not among them. It did something only if it dealt damage to a player, not to a permanent instead, as "If a player is dealt damage this way" asks.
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
    let (mut players, permanents) = parts(run, to)?;
    let mut among = None;
    if let Recipients::AttackedBy(attacker) = to {
        match run.scene().attacked_by(attacker) {
            Some(AttackTarget::Player(player)) => players = Some(PlayerSet::only(player)),
            Some(AttackTarget::Planeswalker(walker)) => among = Some(Bitboard::single(walker)),
            Some(
                AttackTarget::Battle(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_),
            )
            | None => {}
        }
    } else if let Recipients::TargetAndCreatures(spec) = to {
        let (targeted, dealt_to) = run.scene().target_and_creatures(spec);
        (players, among) = (Some(targeted), Some(dealt_to));
    }
    let amount = run.scene().amount(amount)?;
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let (mut damaged, mut dealt) = (Bitboard::EMPTY, 0_u32);
    let mut gain = OneGain::new(run.game());
    let mut to_players = PlayerSet::NOBODY;
    if let Some(players) = players {
        for player in run.state().players_in_turn_order(players) {
            let (damage, to) = gain.deal(run.game(), source, Recipient::Player(player), amount)?;
            note_player::<L>(&mut to_players, damage, to);
            note_hit::<L>(&mut damaged, damage, to);
            dealt = dealt
                .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
                .ok_or(Full::here())?;
        }
    }
    let mut excess = excess::Excess::new(run.game().table);
    let left = (among.map(|found| run.state().permanents_in(found)))
        .or_else(|| permanents.map(|objects| run.permanents(objects)));
    if let Some(mut left) = left {
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let to = Recipient::Permanent(permanent.into());
            let game = run.game();
            let lethal = gain.lethal(&excess, game, source, to);
            let (damage, to) = gain.deal(game, source, to, amount)?;
            excess.note(lethal, damage, to)?;
            note_player::<L>(&mut to_players, damage, to);
            note_hit::<L>(&mut damaged, damage, to);
            dealt = dealt
                .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
                .ok_or(Full::here())?;
        }
    }
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    // "If a player is dealt damage this way": what it did is damage to a player, not to a
    // permanent.
    run.dealt_to_player(!to_players.is_empty());
    Ok(Outcome {
        did: !to_players.is_empty(),
        players: to_players,
        ..Outcome::of(damaged, dealt)?
    })
}

/// Adds what was dealt `damage` to the permanents an instruction dealt damage to, if it is one
/// and was dealt some.
#[inline]
fn note_hit<L: Layout>(damaged: &mut Bitboard<L::Slot>, damage: L::Count, to: Recipient<L>) {
    if let Recipient::Permanent(permanent) = to
        && !damage.is_zero()
    {
        damaged.insert(permanent.slot);
    }
}

/// Adds what was dealt `damage` to the players an instruction dealt damage to
/// ([`vellum_card::Players::DamagedThisWay`]), if it is one and was dealt some.
#[inline]
pub(crate) fn note_player<L: Layout>(players: &mut PlayerSet, damage: L::Count, to: Recipient<L>) {
    if let Recipient::Player(player) = to
        && !damage.is_zero()
    {
        players.insert(player);
    }
}

/// The players and the permanents among `to`, the players those a condition holds for where
/// `to` has one, before any of them is dealt damage. A division of damage is dealt by
/// [`divided`] and never comes here.
fn parts<L: Layout>(
    run: &Run<'_, '_, L>,
    to: Recipients,
) -> Result<(Option<PlayerSet>, Option<Objects>), Full> {
    Ok(match to {
        Recipients::Players(players) => (Some(run.scene().players(players)), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(run.scene().players(players)), Some(objects)),
        // Only [`instruction`] deals damage to them.
        Recipients::AttackedBy(_) | Recipients::TargetAndCreatures(_) => (None, None),
        Recipients::PlayersWho(players, condition) => {
            (Some(run.scene().players_who(players, condition)?), None)
        }
    })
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
        vellum_card::DividedTotal::Of(_) => {
            let resolution = run.resolution();
            crate::casting::announced_total(&resolution.entry, &resolution.damage_shares, spec)
        }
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
    let mut gain = OneGain::new(run.game());
    let mut excess = excess::Excess::new(run.game().table);
    let mut to_players = PlayerSet::NOBODY;
    for &(target, share) in allocated.as_slice() {
        let to = if let Some(player) = target.as_player() {
            Recipient::Player(player)
        } else {
            let object = target.as_object().expect("a permanent target");
            Recipient::Permanent(object)
        };
        let game = run.game();
        let lethal = gain.lethal(&excess, game, source, to);
        let (damage, to) = gain.deal(game, source, to, share)?;
        note_player::<L>(&mut to_players, damage, to);
        excess.note(lethal, damage, to)?;
        note_hit::<L>(&mut damaged, damage, to);
        dealt = dealt
            .checked_add(u32::try_from(damage.to_u64()).map_err(|_| Full::here())?)
            .ok_or(Full::here())?;
    }
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    run.dealt_to_player(!to_players.is_empty());
    Ok(Outcome {
        players: to_players,
        ..Outcome::of(damaged, dealt)?
    })
}
