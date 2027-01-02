//! Damage ([CR 120](https://yawgatog.com/resources/magic-rules/#R120)).
//!
//! Implements: CR 120, CR 120.3b, CR 120.3d, CR 702.2d, CR 702.2e, CR 702.15b, CR 702.15c, CR 702.15d, CR 702.15e, CR 702.164b, CR 702.164c

use vellum_card::{Amount, Keywords, Objects, Recipients, Types};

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
use crate::layout::Layout;
use crate::replacement;
use crate::replacement::Preventable;
use crate::replacement::Prevented;
use crate::replacement::event::{Dealers, Recipient};
use crate::state::{AttackTarget, ObjectRef, State};
use crate::table::{Capability, GameTable};

mod as_counters;
mod by_color;
mod dealer;
mod divided;
pub(crate) mod excess;
pub(crate) mod excess_in_combat;
pub(crate) mod excess_this_turn;
mod gathered;
pub(crate) mod halved;
pub(crate) mod held_poison;
mod in_combat;
mod life_floor;
pub(crate) mod loyalty_lost;
mod on_stack;
mod one_gain;
mod one_loyalty;
pub(crate) mod or_planeswalker;
mod random_opponent;
pub(crate) use random_opponent::one_at_random;
mod records;
mod shared_shield;
pub(super) use shared_shield::ASKED_APART;
pub(crate) mod shields;
pub(crate) mod split;
mod to_player;

use as_counters::deals_counters;
pub(crate) use as_counters::{
    keep as keep_counters, put_kept as put_kept_counters, source_controller,
};
use divided::divided;
pub(crate) use gathered::{Gathered, deal_replaced};
pub(crate) use in_combat::dealt_in_combat;
use life_floor::LifeLoss;
use on_stack::{CountersOn, mark_stacked_blocker_damage, most_on_one_token};
pub(super) use one_gain::counts_life_gains;
pub(crate) use one_gain::{OneGain, dealt_in_all};
use records::note_permanent;
pub(crate) use records::to_each_token;
use to_player::{deal_to_player, toxic, toxic_total};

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
/// that was prevented. Combat damage of a stack of tokens is that of all of them. Other damage to a
/// stack is what each token was dealt ([`to_each_token`]).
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
    if L::Multiplicity::SUPPORTED && combat && tokens_of(game.state(), source) > 1 {
        return in_combat::deal_evenly(game, source, to, amount);
    }
    dealt(game, source, to, amount, combat, false, None).map(|(amount, ..)| amount)
}

/// Has the damage event `e` name the tokens of a stack that dealt it.
#[inline]
fn name_dealers<L: Layout>(e: &mut vellum_kernel::event::Event<L>, dealers: Dealers<L>) {
    if L::Multiplicity::SUPPORTED
        && let vellum_kernel::event::Event::Damage { dealers: by, .. } = e
    {
        *by = dealers;
    }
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
    dealt_gaining::<L, true>(
        game,
        source,
        to,
        amount,
        combat,
        Preventable::Yes,
        shielded,
        together,
    )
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
    preventable: Preventable,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<Gained<L>, Full> {
    if amount.is_zero() {
        return Ok((L::Count::ZERO, to, shielded, None));
    }
    let mut together = together;
    if !combat && preventable.of(game.state(), game.table(), to) {
        shared_shield::deal_each(game, (source, Preventable::Yes), to, &mut |game, one| {
            let mut together = together.as_deref_mut();
            if let Some(together) = &mut together {
                together.takes_its_share(source, to);
            }
            dealt(game, source, one, amount, false, false, together).map(|_| ())
        })?;
    }
    let proposal = replacement::Damage {
        source,
        to,
        amount,
        dealers: Dealers::ONE,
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
    let one = Dealers::ONE;
    let (amount, to, lifelink) =
        apply::<L, GAIN>(game, source, to, (amount, one), combat, None, None)?;
    Ok((amount, to, shielded, lifelink))
}

/// How much damage was dealt, to what, and who its lifelink gives life to if the caller gains
/// it ([`dealt_gaining`]).
pub(crate) type Dealt<L> = (<L as Layout>::Count, Recipient<L>, Option<Seat>);

/// [`Dealt`] with whether a shield counter's prevention effect applied to the damage, in the
/// order [`dealt_gaining`] returns them: amount, recipient, shielded, lifelink.
pub(crate) type Gained<L> = (<L as Layout>::Count, Recipient<L>, bool, Option<Seat>);

/// Deals combat damage from a stacked token source (`mult > 1`) in `Large`, scaling per-token
/// damage, modifiers, and lifelink by `mult` in O(1) without splitting the attacking stack. Returns
/// which of the tokens dealt the damage too.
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
) -> Result<(Gained<L>, Dealers<L>), Full> {
    let replaced = replaced_stacked(
        game,
        source,
        to,
        per_token,
        mult,
        combat,
        Preventable::Yes,
        shielded,
        together,
    )?;
    if replaced.amount.is_zero() {
        let none = (L::Count::ZERO, replaced.to, replaced.shielded, None);
        return Ok((none, Dealers::ONE));
    }
    let (amount, to, lifelink) = apply::<L, GAIN>(
        game,
        replaced.source,
        replaced.to,
        (replaced.amount, replaced.dealers),
        replaced.combat,
        None,
        None,
    )?;
    let gained = (amount, to, replaced.shielded, lifelink);
    Ok((gained, replaced.dealers))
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
    preventable: Preventable,
    shielded: bool,
    together: Option<&mut Prevented<L>>,
) -> Result<replacement::Damage<L>, Full> {
    // A redirection of the next damage counts that of every token too.
    let whole = game.state().has_prevention_shields()
        || (mult > 1 && game.state().has_damage_effects())
        || replacement::puts_counters(
            game.state(),
            game.table(),
            to,
            combat,
            preventable.of(game.state(), game.table(), to),
        );
    let proposal = replacement::Damage {
        source,
        to,
        amount: if whole {
            stacks::scale_damage::<L>(per_token, mult)
        } else {
            per_token
        },
        dealers: if whole {
            Dealers::of(mult, per_token.to_u64())
        } else {
            Dealers::ONE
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
        None => (Prevented::while_replacing(game)).map(|prevented| own.insert(prevented)),
        together => together,
    };
    if let Some(prevented) = &mut together {
        if whole {
            prevented.of_stack(proposal.dealers);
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
    // Prevented damage leaves fewer tokens that dealt any: as many as deal what is left.
    if whole && replaced.amount < proposal.amount && replaced.dealers == proposal.dealers {
        let each = proposal.dealers.each(proposal.amount.to_u64());
        replaced.dealers = Dealers::dividing(replaced.amount.to_u64(), each, 0);
    }
    if !whole && !replaced.amount.is_zero() {
        replaced.dealers = Dealers::of(mult, replaced.amount.to_u64());
        replaced.amount = stacks::scale_damage::<L>(replaced.amount, mult);
    }
    Ok(replaced)
}

/// Deals `amount` damage, already past its replacement and prevention effects, from `source`
/// to `to`: what [`dealt`] and [`dealt_stacked`] both do once they know how much is dealt.
/// Returns how much was dealt and to what (to each token of a stack, unless it is combat damage: see
/// [`to_each_token`]), none to a permanent that has left the battlefield,
/// and without `GAIN` the player its lifelink gives life to, which the caller gains. `dealers` says
/// which tokens of a stack deal it.
#[inline]
fn apply<L: Layout, const GAIN: bool>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    (amount, dealers): (L::Count, Dealers<L>),
    combat: bool,
    combined_loss: Option<LifeLoss<L>>,
    as_though: Option<bool>,
) -> Result<Dealt<L>, Full> {
    // Whom each creature damaged is kept by source, so the tokens that deal it leave their stack.
    let source = match to {
        Recipient::Player(_) => records::dealing_apart(game, source, dealers.tokens())?,
        Recipient::Permanent(_) => source,
    };
    // Read before the damage: a player's lower life total may make a static ability's layer
    // results stale (`Inputs::LIFE`), and lifelink uses the source as it was when it dealt the
    // damage.
    let (keywords, lifelink) = source_abilities(game.state, game.table, source);
    let keywords = as_counters::as_though(game, keywords, to, as_though)?;
    let as_counters = deals_counters(keywords);
    // Read before the damage too: whose damage of which colors this is, in a game that counts it.
    let by_color = by_color::before(game, source, combat);
    let excess = excess::before(game, source, to, combat);
    let hit_excess = (combat && game.table.can(Capability::ExcessDamage))
        .then(|| excess::lethal(game.state, game.table, source, to))
        .flatten();
    let watched = excess_this_turn::Watched::before(game, source, to, combat);
    // Whose source of damage this is, read before the damage as well.
    let source_of = dealer::controller_to_note(game.state, game.table, source);
    let mut counters_on = None;
    // The player who lost life to noncombat damage, and how much, in a game with a trigger on it.
    let mut lost_life = None;
    // A planeswalker's loyalty before noncombat damage, in a game with a trigger on losing it.
    let mut loyalty = None;
    // What one token of a stack was dealt, where the damage went to several of them.
    let mut on_stack = None;
    let mut battle = false; // whether a permanent dealt damage may be a battle
    // What was dealt the damage: some tokens of a stack are split from it to be dealt it all.
    let mut taker = to;
    let mut e = match to {
        Recipient::Player(p) => {
            let hurts = if keywords.contains(Keywords::INFECT) {
                L::Count::ZERO
            } else {
                amount
            };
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
                on_stack = game
                    .table
                    .can(Capability::GreatestDamage)
                    .then(|| most_on_one_token(game, permanent, amount, keywords));
                let (e, tokens, counters) = mark_stacked_blocker_damage(
                    game,
                    source,
                    permanent,
                    (amount, dealers),
                    combat,
                    keywords,
                )?;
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
            if !as_counters && !stacked && game.table.can(Capability::MarksDamageBySource) {
                records::note_marked_by(
                    game.state,
                    source,
                    permanent.slot(),
                    (amount, dealers),
                    combat,
                )?;
            }
            if leaves_one && let Recipient::Permanent(dealt) = taker {
                game.state.leave_one_loyalty(dealt.slot);
            }
            e
        }
    };
    if let (Some(lethal), vellum_kernel::event::Event::Damage { excess, .. }) = (hit_excess, &mut e)
    {
        let tokens = tokens_of(game.state, lethal.permanent);
        let past = amount
            .to_u64()
            .saturating_sub(lethal.amount.saturating_mul(tokens));
        *excess = L::Count::try_from_u64(past).ok_or_else(Full::here)?;
    }
    name_dealers(&mut e, dealers);
    excess_this_turn::Watched::dealt(watched, game, taker, amount)?;
    // What the source dealt in all: noncombat `amount` is that of each token of a stack.
    let all = to_each_token(game.state, taker, amount, combat);
    if let Some(dealer) = by_color {
        by_color::note(game, dealer, all)?;
    }
    // Before the event settles, which recomputes the layers that read the mark: an ability that
    // triggers on this damage sees a source that has dealt damage.
    if game.table.can(Capability::DealtDamageMark) {
        dealer::mark(game.state, source)?;
    }
    if combat && game.table.can(Capability::ReadsDealtCombatDamage) {
        dealer::note_combat(game.state, source)?;
    }
    if let Some(player) = source_of {
        dealer::record(game, source, player)?;
    }
    records::note_by_source(game.state, game.table, source, source_of, all)?;
    if game.table.can(Capability::GreatestDamage) {
        records::note_greatest(game, amount, dealers, on_stack)?;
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
            life::gain(game, controller, all.to_layout().ok_or(Full::here())?)?;
            None
        }
        later => later,
    };
    if combat && let Recipient::Player(player) = to {
        // Toxic adds to combat damage dealt to a player (see CR 702.164c).
        if game.table.can(Capability::DamageKeywords) && !held_poison::holds(game.table) {
            toxic(game, source, player, amount, dealers.tokens())?;
        }
        // Combat damage from a commander counts toward the 21 that loses the game (see
        // CR 903.10a). The card is the commander, so a copy of one, another object, counts
        // nothing.
        if crate::state::State::<L>::KEEPS_COMMAND_ZONE && game.state.has_commanders() {
            commander_damage(game.state, player, source.slot, amount.to_u64());
        }
    }
    Ok((amount, taker, lifelink))
}

/// Counts `amount` combat damage to `victim` for each commander card of the permanent in
/// `source`: a merged one can have two.
#[cold]
#[inline(never)]
fn commander_damage<L: Layout>(s: &mut State<L>, victim: Seat, source: L::Slot, amount: u64) {
    // Counting damage changes no pile, so the walk can start over past the last commander.
    let mut counted = 0;
    loop {
        let next = s.commanders_in(source).nth(counted);
        let Some(card) = next else { break };
        s.add_commander_damage(victim, card, amount);
        counted += 1;
    }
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
    } else if to == Recipients::RandomOpponent {
        players = Some(random_opponent::pick(run)?);
    } else if to == Recipients::CARRIED_TARGET && carries_an_object(run) {
        // An ability about a permanent is about no player, even once that permanent has left.
        players = None;
    } else if to == Recipients::DAMAGED && carries_an_object(run) {
        players = None;
        among = Some(one_of(run, Objects::TriggeredOn)?);
    }
    let amount = run.scene().amount(amount)?;
    deal_to(run, players, among, permanents, amount)
}

/// [`instruction`]'s damage to `players` alone, all at once: `amount` from the source of what is
/// resolving to each.
pub(crate) fn to_players<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: PlayerSet,
    amount: L::Count,
) -> Result<Outcome<L>, Full> {
    deal_to(run, Some(players), None, None, amount)
}

/// [`instruction`] once what is dealt `amount` damage is settled: `players`, and the permanents
/// found `among` or else those `permanents` names.
pub(crate) fn deal_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Option<PlayerSet>,
    among: Option<Bitboard<L::Slot>>,
    permanents: Option<Objects>,
    amount: L::Count,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let mut damaged = Bitboard::EMPTY;
    let mut gain = OneGain::new(run.game());
    let mut to_players = PlayerSet::NOBODY;
    let mut left = (among.map(|found| run.state().permanents_in(found)))
        .or_else(|| permanents.map(|objects| run.permanents(objects)));
    if let Some(targets) = &mut left {
        shared_shield::split_targets(run.game(), source, Preventable::Yes, targets)?;
    }
    gain.share_among(run.game(), &[(source, amount, 1)], (players, left))?;
    if let Some(players) = players {
        for player in run.state().players_in_turn_order(players) {
            let (damage, to) = gain.deal(run.game(), source, Recipient::Player(player), amount)?;
            note_player::<L>(&mut to_players, damage, to);
            note_hit::<L>(&mut damaged, damage, to);
        }
    }
    let mut excess = excess::Excess::new(run.game().table);
    if let Some(mut left) = left {
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            let to = Recipient::Permanent(permanent.into());
            let game = run.game();
            let lethal = gain.lethal(&excess, game, source, to);
            let (damage, to) = gain.deal(game, source, to, amount)?;
            excess.note(lethal, damage, to)?;
            note_player::<L>(&mut to_players, damage, to);
            note_hit::<L>(&mut damaged, damage, to);
        }
    }
    gain.note_parted(&mut damaged, &mut to_players);
    let dealt = gain.dealt();
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    // "If a player is dealt damage this way": what it did is damage to a player, not to a
    // permanent.
    run.dealt_to_players(to_players);
    Ok(Outcome {
        did: !to_players.is_empty(),
        ..Outcome::of_count(damaged, dealt)
    })
}

/// The one permanent that `objects` names, split from the rest of its stack: an ability that
/// triggers once for each token of a stack is about one of them each time.
#[cold]
#[inline(never)]
fn one_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut named = run.permanents(objects);
    let Some(permanent) = run.state().next_permanent(&mut named) else {
        return Ok(Bitboard::EMPTY);
    };
    let game = run.game();
    let one = crate::zones::tokens::stack::split_permanent(game.state, game.sink, permanent)?;
    Ok(Bitboard::single(one.slot()))
}

/// Whether what is resolving is a triggered ability that carries an object.
fn carries_an_object<L: Layout>(run: &Run<'_, '_, L>) -> bool {
    (run.resolution().entry.info()).is_some_and(|info| info.object.is_some())
}

/// Adds what was dealt `damage` to the permanents an instruction dealt damage to, if it is one
/// and was dealt some.
#[inline]
pub(super) fn note_hit<L: Layout>(
    damaged: &mut Bitboard<L::Slot>,
    damage: L::Count,
    to: Recipient<L>,
) {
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
        Recipients::AttackedBy(_)
        | Recipients::TargetAndCreatures(_)
        | Recipients::RandomOpponent => (None, None),
        Recipients::PlayersWho(players, condition) => {
            (Some(run.scene().players_who(players, condition)?), None)
        }
    })
}
