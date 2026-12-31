//! Combat: declaring attackers and blockers one pick at a time, assigning combat damage
//! and ending combat (architecture §11, decision D8).
//!
//! Declarations and damage divisions are explicit machines whose step lives in
//! [`Pending`]; every candidate offered is legal, so a declaration never has to be undone
//! (CR 508.1, 509.1 return the game to before an illegal one).
//!
//! Implements: CR 506.2, CR 506.4, CR 508.1, CR 508.3a, CR 509.1, CR 509.3a, CR 702.3b, CR 702.9b, CR 702.10b, CR 702.28b

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Keywords, Part, Prompt, Purpose, Types};
use crate::continuous::{combat_rules, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::replacement::protection;
use crate::state::{AttackTarget, CombatRole, Pending, State, TurnStep};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::Permanent;

mod assignment;
pub(crate) use assignment::life_lost;
pub(crate) mod attack_agreement;
pub(crate) mod attack_choices;
pub(crate) mod attack_cost;
pub(crate) mod attack_parts;
mod attack_untapped;
pub(crate) mod attackable;
pub(crate) mod attacks_others;
pub(crate) mod attacks_permanent;
pub(crate) mod attacks_player;
mod banding;
pub(crate) mod battles;
pub(crate) mod block_cost;
mod block_picks;
mod block_team;
pub(crate) mod blocks;
pub(crate) mod crowded;
pub mod damage;
pub(super) mod defenders;
mod departed;
pub(crate) mod direction;
mod evasion;
mod finish;
mod prune;
pub(crate) mod requirements;
pub(crate) mod shared_attack;
pub(super) mod stacks;
mod unattackable;
pub(crate) mod undeclared;

pub(crate) use assignment::damage_may_ask;
pub use assignment::first_strike_step;
pub use assignment::{assigned, assigner, combat_damage_shares, preferred_damage};
pub use assignment::{begin_damage, divide};
pub(crate) use assignment::{division_decision, exact_decision, settle_damage, settle_exact};
pub(crate) use block_picks::begin_blockers;
pub use block_picks::{block_attacker, block_decision, choose_blocker};
use blocks::blocks_declared;
pub use blocks::finish_blocks;
pub(crate) use crowded::player_room;
pub use defenders::blocking_player;
pub(crate) use departed::withdraw_blocks;
pub(crate) use departed::{pass_over, settle_attack, settle_block_payment, settle_blocks};
pub(crate) use departed::{
    settle_attack_agreement, settle_block_agreement, settle_choice, settle_payment,
};
use finish::finish_attack;
pub(crate) use prune::prune;
pub use requirements::only_attacks_alone;
pub use shared_attack::attacking_player;
pub use unattackable::cant_be_attacked;
pub(crate) use unattackable::room;
pub(crate) use undeclared::block_undeclared;

fn has<L: Layout>(s: &State<L>, slot: L::Slot, keyword: Keywords) -> bool {
    s.derived(slot).keywords.contains(keyword)
}

/// Whether the object in `slot` is attacking or blocking.
fn in_combat_now<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    !matches!(s.object(slot).combat(), CombatRole::None)
}

/// The creatures blocking an attacker.
fn blockers_of<L: Layout>(s: &State<L>, attacker: L::Slot) -> Bitboard<L::Slot> {
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.object(slot).blocks(attacker))
        .collect()
}

/// The active player's creatures that can still be declared as attackers, or those of the active team
/// where teams share their turns ([`shared_attack`]): also those of a teammate who has declared, which
/// count for what the whole attack could obey.
///
/// [CR 508.1a](https://yawgatog.com/resources/magic-rules/#R5081a): "The active player chooses
/// which creatures that they control, if any, will attack. The chosen creatures must be untapped,
/// they can't also be battles, and each one must either have haste or have been controlled by the
/// active player continuously since the turn began."
/// [CR 702.10b](https://yawgatog.com/resources/magic-rules/#R70210b): "If a creature has haste,
/// it can attack even if it hasn't been controlled by its controller continuously since their
/// most recent turn began."
/// [CR 702.3b](https://yawgatog.com/resources/magic-rules/#R7023b): "A creature with defender
/// can't attack." Only a game with a card that has or grants defender sets
/// [`Capability::CombatRequirements`], so no other game reads the keyword here.
///
/// Nor may a creature that a restriction keeps from attacking every player it could
/// ([`rule_change::cant_attack`]), read only when some card of the game says one
/// (`restricted`, [`rule_change::attacks_restricted`]). In a two-player game every
/// planeswalker it could attack is the one defending player's, so a restriction read for that
/// player is the whole check.
fn eligible_attackers<'a, L: Layout, const NEW_COMBAT: bool>(
    s: &'a State<L>,
    t: &'a GameTable,
) -> impl Iterator<Item = L::Slot> + 'a {
    let (active, shared) = (s.turn().active(), s.shares_turns());
    let restricted = rule_change::attacks_restricted(t);
    // A game with no attack restriction, no card with defender and no battle asks each
    // creature one test here, and the rest is out of line, so the loop stays small enough to
    // inline.
    let gated = restricted || t.can_either(Capability::CombatRequirements, Capability::Battles);
    s.permanents_with_derived()
        .filter_map(move |(slot, derived)| {
            let o = s.object(slot);
            ((derived.controller == active || (shared && s.is_active(derived.controller)))
                && derived.types.contains(Types::CREATURE)
                && !o.is_tapped()
                && !combat_rules::sickness_stops(s, t, slot, derived.keywords)
                && (NEW_COMBAT || !o.is_attacking())
                && !(gated && kept_from_attacking::<L, NEW_COMBAT>(s, t, slot, restricted)))
            .then_some(slot)
        })
}

/// Whether defender ([CR 702.3b]: "A creature with defender can't attack."), a restriction a
/// card of the game says (`restricted`, [`rule_change::cant_attack`]), or being a battle too
/// (see CR 508.1a: "they can't also be battles"), or a cost to attack that its controller can't
/// pay with permanents ([`attack_parts`]), or having only places to attack that no more creatures
/// can ([`crowded`]) keeps the creature in `slot` from attacking. No creature has defender in a game without
/// [`Capability::CombatRequirements`], so [`eligible_attackers`] asks only behind it.
///
/// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
#[cold]
#[inline(never)]
fn kept_from_attacking<L: Layout, const NEW_COMBAT: bool>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    restricted: bool,
) -> bool {
    combat_rules::defender_stops(s, t, slot)
        || s.derived(slot).types.contains(Types::BATTLE)
        || (restricted && rule_change::cant_attack(s, t, slot))
        || attack_parts::cant_pay(s, t, slot)
        // A later combat has room again.
        || (!NEW_COMBAT && crowded::possible(t) && crowded::nowhere_to_attack(s, t, slot))
}

/// Whether the active player has a creature that can attack now, so that declaring attackers
/// is a decision. Where teams share their turns, whether one who is still to declare has.
pub fn can_declare_attackers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    eligible_attackers::<L, false>(s, t).any(|slot| shared_attack::may_declare(s, slot))
}

/// The permanents that limit whom the creature in `slot` may attack to the nearest opponent in a
/// direction, for a client to say on inspection why some players can't be attacked, though the
/// creature may still attack another (see CR 508.1c). None for a permanent that is no creature.
pub fn attack_limit<L: Layout>(
    obs: crate::observation::Observation<'_, L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<direction::AttackLimit<L::Slot>> {
    let s = obs.shown();
    let (_, derived) = s
        .permanents_with_derived()
        .find(|&(perm, _)| perm == slot)?;
    if !derived.types.contains(Types::CREATURE) {
        return None;
    }
    direction::limit(s, t, slot)
}

/// The pile restriction that excludes this creature. Each restriction must be met
/// (see CR 508.1c and CR 509.1b, "checks each creature they control to see whether
/// it's affected by any restrictions"). A source that left still restricts the choice.
fn pile_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attacking: bool,
) -> Option<crate::decision::Refusal<L>> {
    use crate::decision::Refusal;
    use crate::state::RuleKind;
    let kind = if attacking {
        RuleKind::CantAttack
    } else {
        RuleKind::CantBlock
    };
    let player = s.controller(slot);
    let rules = s.started_rules_for(player).common(t.rules_of(kind));
    if rules.is_empty() {
        return None;
    }
    s.pile_restrictions(player, rules)
        .find(|(pile, _)| !pile.contains(slot))
        .map(|(_, by)| {
            if attacking {
                Refusal::CantAttack { by }
            } else {
                Refusal::CantBlock { by }
            }
        })
}

/// Why the viewer's creature is outside the permitted piles of blockers (see CR 509.1b).
pub fn block_refusal<L: Layout>(
    obs: crate::observation::Observation<'_, L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<crate::decision::Refusal<L>> {
    let s = obs.shown();
    let (_, derived) = s
        .permanents_with_derived()
        .find(|&(perm, _)| perm == slot)?;
    if derived.controller != obs.viewer() || !derived.types.contains(Types::CREATURE) {
        return None;
    }
    pile_refusal(s, t, slot, false)
}

/// Why the viewer's creature in `slot` can't be declared as an attacker now, for a client to
/// say why clicking it does nothing ([CR 508.1a], [CR 508.1c]; see [CR 302.6]). None if it can
/// attack, is already attacking, or is not a creature the viewer controls on the battlefield.
/// A creature with defender can't attack ([CR 702.3b]): "A creature with defender can't
/// attack."
///
/// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
/// [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
pub fn attack_refusal<L: Layout>(
    obs: crate::observation::Observation<'_, L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<crate::decision::Refusal<L>> {
    let (s, player) = (obs.shown(), obs.viewer());
    let (_, derived) = s
        .permanents_with_derived()
        .find(|&(perm, _)| perm == slot)?;
    if derived.controller != player || !derived.types.contains(Types::CREATURE) {
        return None;
    }
    let o = s.object(slot);
    if o.is_attacking() {
        return None;
    }
    if o.is_tapped() {
        return Some(crate::decision::Refusal::Tapped);
    }
    if combat_rules::sickness_stops(s, t, slot, derived.keywords) {
        return Some(crate::decision::Refusal::SummoningSickness);
    }
    if t.can(Capability::CombatRequirements)
        && (combat_rules::defender_stops(s, t, slot)
            || attack_parts::cant_pay(s, t, slot)
            || attackable::cant_pay(s, t, slot)
            || (crowded::possible(t) && crowded::nowhere_to_attack(s, t, slot)))
    {
        return Some(crate::decision::Refusal::CantAttack { by: None });
    }
    if rule_change::attacks_restricted(t) {
        if let Some(reason) = pile_refusal(s, t, slot, true) {
            return Some(reason);
        }
        return rule_change::attack_refusal(s, t, slot);
    }
    None
}

/// Whether a later combat would offer an attack from this position. Current combat roles
/// expire before that combat begins (see [CR 511.3]): "all creatures, battles, and planeswalkers
/// are removed from combat."
///
/// [CR 511.3]: https://yawgatog.com/resources/magic-rules/#R5113
pub(crate) fn can_attack_in_later_combat<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    eligible_attackers::<L, true>(s, t).next().is_some()
}

/// The declare attackers step's turn-based action begins ([CR 508.1]): "First, the active player
/// declares attackers. This turn-based action doesn't use the stack."
///
/// [CR 508.1]: https://yawgatog.com/resources/magic-rules/#R5081
pub(crate) fn begin_attackers<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if s.shares_turns() {
        shared_attack::begin(s, t);
    } else if can_declare_attackers(s, t) {
        s.ask(Pending::DeclareAttackers {
            attacker: None,
            done: PlayerSet::NOBODY,
            most: u8::MAX,
        });
    }
}

/// The next pick of the attack declaration: a creature or done, or, for the creature just
/// chosen, what it attacks.
///
/// [CR 508.1b](https://yawgatog.com/resources/magic-rules/#R5081b): the active player "announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking." Offered only
/// when the defending player controls a planeswalker; otherwise the one candidate is applied
/// silently (§7.2). The attack is the active player's, also where another player chooses the creatures
/// ([`defenders::attack_chooser`]). The active player then says, with what a creature attacks, whether
/// it is in a band ([`banding::append_bands_of_chosen`]).
///
/// Where teams share their turns, the player asked is the one whose part of the attack is under way
/// ([`attacking_player`]), and only the creatures they control are offered.
pub fn attack_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: Option<L::Slot>,
) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let player = attacking_player(s);
    let (decider, kind, part) = if attacker.is_none() {
        if t.can(Capability::CombatRequirements) {
            requirements::attack_options(s, t, &mut list)?;
        } else {
            list.push(Opt::Done)?;
            let eligible = eligible_attackers::<L, false>(s, t).collect();
            let eligible = shared_attack::of_player(s, eligible, player);
            let attackers = collapse(s, eligible);
            let groups = s.profile().group_picks.contains(player)
                // Whether some slots are alike. A stack is offered as a group without this.
                && eligible.one_per_stack().count() > attackers.one_per_stack().count()
                && unattackable::declared_targets(s, t)?.len() == 1;
            Candidates::<L>::extend_options(&mut list, attackers, |out, slot| {
                out.push(Opt::attack(slot))?;
                if stacks::offers_attack_all(s, eligible, slot, groups) {
                    out.push(Opt::AttackAll(slot))?;
                }
                Ok(())
            })?;
            if t.can(Capability::Banding) {
                banding::append_attack_options(s, t, attackers, &mut list, |slot, first| {
                    Ok(attackable::may_join(s, t, slot, first))
                })?;
            }
        }
        let chooser = defenders::attack_chooser(s, t);
        if chooser != player && t.can(Capability::Banding) {
            banding::leave_to_active_player(s, t, &mut list);
        }
        (chooser, DecisionKind::Attacker, Part::Pick)
    } else {
        list = unattackable::declared_targets(s, t)?;
        if let Some(attacker) = attacker {
            attackable::keep_targets(s, t, attacker, &mut list)?;
        }
        if attack_cost::possible(t) {
            attack_cost::keep_payable_targets(s, t, &mut list)?;
        }
        // A goaded creature attacks a player other than a goader if able (see CR 701.15b), and
        // a creature required to attack some players or a permanent attacks one of them if able
        // (see CR 508.1d).
        if let Some(attacker) = attacker
            && t.can(Capability::CombatRequirements)
            && !(t.rules_of(crate::state::RuleKind::Goaded))
                .union(t.rules_of(crate::state::RuleKind::MustAttack))
                .union(t.rules_of(crate::state::RuleKind::AttacksOthers))
                .union(t.rules_of(crate::state::RuleKind::AttacksPermanent))
                .union(t.rules_of(crate::state::RuleKind::AttacksHostsController))
                .union(t.rules_of(crate::state::RuleKind::MustAttackYouOrPlaneswalkers))
                .union(t.rules_of(crate::state::RuleKind::PlayerAttackersLimited))
                .is_empty()
            && !requirements::keep_targets(s, t, attacker, &mut list)?
        {
            crate::actions::goad::keep_targets(s, t, attacker, &mut list)?;
        }
        if let Some(attacker) = attacker
            && t.can(Capability::Banding)
            && defenders::attack_chooser(s, t) != player
        {
            banding::append_bands_of_chosen(s, t, attacker, &mut list)?;
        }
        (player, DecisionKind::AttackTarget, Part::Aim)
    };
    Ok(Decision {
        player,
        decider,
        kind,
        candidates: Candidates::Options(list),
        // The creature just chosen is the one being aimed.
        prompt: Prompt::new(Purpose::Attack).part(part),
        about: attacker.map_or(Bitboard::EMPTY, Bitboard::single),
        filter: None,
    })
}

/// The eligible attackers interchangeable with the one in `slot` (§7.2), `slot` included: the
/// creatures [`Opt::AttackAll`] declares.
fn class_of<L: Layout>(
    s: &State<L>,
    eligible: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    eligible.filter(|e| e == slot || interchangeable(s, slot, e))
}

/// What a creature can attack ([CR 506.2]): "that player, planeswalkers they control, and
/// battles they protect may be attacked." The player options come before the planeswalkers
/// and battles ([`battles::push_attackable`]):
/// [`Opt::Defender`]`(None)` for the one defending player of a game of two, or one
/// [`Opt::AttackPlayer`] for each defending player of a game with more (see CR 802.3).
/// [`Full`] if the planeswalkers are more than a fixed layout's list of options holds.
///
/// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
pub(crate) fn attack_targets<L: Layout>(s: &State<L>) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let defending = s.defending_players();
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if defending.count() > 1 {
        defenders::push_players(s, defending, &mut list)?;
    } else {
        list.push(Opt::Defender(None))?;
    }
    for (slot, derived) in s.permanents_with_derived() {
        if !derived
            .types
            .intersects(Types::PLANESWALKER.union(Types::BATTLE))
        {
            continue;
        }
        if derived.types.contains(Types::BATTLE) {
            battles::push_attackable(s, slot, &mut list)?;
        } else if defending.contains(derived.controller) {
            list.push(Opt::Defender(Some(slot)))?;
        }
    }
    Ok(list)
}

/// What `target`, one of [`attack_targets`], is attacked as: `None` where the one defending player
/// has left.
pub(crate) fn target_of<L: Layout>(s: &State<L>, target: Opt<L>) -> Option<AttackTarget<L>> {
    if let Opt::AttackPlayer(player) = target {
        return Some(AttackTarget::Player(player));
    }
    let Opt::Defender(permanent) = target else {
        unreachable!("a defender")
    };
    match permanent {
        Some(permanent) => Some(battles::attacked(s, permanent)),
        None => s.defending_players().sole().map(AttackTarget::Player),
    }
}

/// Applies one pick of the attack declaration.
pub(crate) fn attack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    opt: Opt<L>,
) -> Result<(), Full> {
    match opt {
        Opt::Attack { slot, band: None } => {
            let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            declare_attacker(
                s,
                t,
                sink,
                s.permanent_at(slot).expect("a declared attacker"),
            )?;
            shared_attack::ask_attackers(s, Some(slot));
            Ok(())
        }
        Opt::AttackAll(slot) => stacks::attack_all(s, t, sink, slot),
        Opt::Attack {
            slot,
            band: Some(first),
        } => banding::attack(s, t, sink, slot, first),
        Opt::Defender(target) => {
            let Pending::DeclareAttackers {
                attacker: Some(attacker),
                ..
            } = *s.pending()
            else {
                unreachable!("an attack target without an attacker");
            };
            if let Some(target) = target {
                let attacker = s.permanent_at(attacker).expect("a declared attacker");
                s.choose_attacked(attacker, battles::attacked(s, target));
            }
            shared_attack::ask_attackers(s, None);
            Ok(())
        }
        Opt::AttackPlayer(player) => {
            let Pending::DeclareAttackers {
                attacker: Some(attacker),
                ..
            } = *s.pending()
            else {
                unreachable!("an attack target without an attacker");
            };
            let attacker = s.permanent_at(attacker).expect("a declared attacker");
            s.choose_attacked(attacker, AttackTarget::Player(player));
            shared_attack::ask_attackers(s, None);
            Ok(())
        }
        Opt::Pass
        | Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Cast { .. }
        | Opt::Activate { .. }
        | Opt::Mana { .. }
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::TurnFaceUp(_)
        | Opt::Unlock { .. }
        | Opt::PlotTop(_)
        | Opt::Lock { .. }
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. }
        | Opt::Companion => finish_attack(s, t, sink),
    }
}

/// Makes the chosen creature an attacker. Under [CR 508.1k], "Each chosen creature still
/// controlled by the active player becomes an attacking creature."
///
/// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
#[inline]
fn declare_attacker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    let mut defending = s.players_in_turn_order(s.defending_players());
    let player = defending.next().expect("combat has a defending player");
    s.declare_attacker(attacker, player);
    // An attack another player chose may be taken back, so it is noted once it stands.
    if attack_agreement::possible(t) {
        return Ok(());
    }
    finish::note_declared(s, t, sink, attacker)
}

/// Whether `blocker` may block `attacker`: an attacker attacking the blocker's controller, a
/// planeswalker they control or a battle they protect (one attacking nothing can't be blocked;
/// see CR 802.4a), within
/// its evasion: flying, shadow, its protection, and the keywords of
/// [`Keywords::LIMITS_BLOCKERS`] (landwalk, fear, intimidate, skulk and horsemanship,
/// [`evasion::evaded`]).
///
/// [CR 509.1a](https://yawgatog.com/resources/magic-rules/#R5091a): "For each of the chosen
/// creatures, the defending player chooses one creature for it to block that's attacking that
/// player, a planeswalker they control, or a battle they protect."
///
/// [CR 702.9b](https://yawgatog.com/resources/magic-rules/#R7029b): "A creature with flying can't
/// be blocked except by creatures with flying and/or reach." A blocker may have reach for this
/// attacker alone ([`combat_rules::reaches`]).
///
/// [CR 702.28b](https://yawgatog.com/resources/magic-rules/#R70228b): "A creature
/// with shadow can’t be blocked by creatures without shadow, and a creature without shadow
/// can’t be blocked by creatures with shadow."
///
/// See [CR 702.16f](https://yawgatog.com/resources/magic-rules/#R70216f): "Attacking creatures with
/// protection can’t be blocked by creatures that have the stated quality."
pub fn can_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    let Some(target) = s.object(attacker).attack_target() else {
        return false;
    };
    // See CR 506.4c: an attacker whose planeswalker or battle left combat "may be blocked", by
    // the player who would have defended it. That is the rare case, so it is checked first and
    // out of line, and the common case costs what it did.
    let removed = !matches!(
        target,
        AttackTarget::Player(_) | AttackTarget::Planeswalker(_) | AttackTarget::Battle(_)
    );
    if (removed || L::Slot::PLAYERS > 2) && !defenders::attacks(s, target, s.controller(blocker)) {
        return false;
    }
    let evasion = s.derived(attacker).keywords;
    (!evasion.contains(Keywords::FLYING)
        || has(s, blocker, Keywords::FLYING)
        || has(s, blocker, Keywords::REACH)
        || (t.can(Capability::CombatRequirements)
            && combat_rules::reaches(s, t, blocker, attacker)))
        && !(evasion.intersects(Keywords::LIMITS_BLOCKERS)
            && evasion::evaded(s, t, evasion, target, attacker, blocker))
        && (!t.can(Capability::Shadow)
            || combat_rules::shadow_lets_block(
                s,
                t,
                (
                    evasion.contains(Keywords::SHADOW),
                    has(s, blocker, Keywords::SHADOW),
                ),
                blocker,
            ))
        && !protection::protected(s, t, attacker, blocker)
        && !(t.can(Capability::CombatRequirements) && unblockable(s, t, attacker, blocker))
}

/// Whether a rule says the attacker can't be blocked ([`vellum_card::Governed::BeBlocked`]),
/// or not by `blocker` ([`vellum_card::Governed::BlockedBy`]: "can't be blocked by Walls",
/// "except by creatures with flying", "by creatures with greater power"), a restriction on the
/// declaration of blockers
/// (see [CR 509.1b]): "The defending player checks each creature they control to see whether
/// it's affected by any restrictions".
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
fn unblockable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
) -> bool {
    // See CR 702.147a: "“Decayed” means “This creature can’t block” and “When this creature
    // attacks, sacrifice it at end of combat.”"
    // See CR 701.60c: a suspected creature has "This creature can’t block" too.
    let cant_block = Keywords::DECAYED.union(Keywords::CANT_BLOCK);
    if s.derived(blocker).keywords.intersects(cant_block) {
        return true;
    }
    let kind = t.rules_of(crate::state::RuleKind::BeBlocked);
    (!kind.is_empty()
        && (!combat_rules::combat_rules_on(s, t, attacker)
            .common(kind)
            .is_empty()
            || rule_change::groups::includes(s, t, attacker, crate::state::RuleKind::BeBlocked)))
        || combat_rules::refuses_blocker(s, t, attacker, blocker)
}

/// Untapped creatures of the defending player `player` that can still be assigned a block.
/// A rule change can lift the limit of one block or prevent blocking altogether.
///
/// [CR 509.1a](https://yawgatog.com/resources/magic-rules/#R5091a): "The defending player chooses
/// which creatures they control, if any, will block. The chosen creatures must be untapped and they
/// can't also be battles."
fn eligible_blockers<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = L::Slot> + 'a {
    eligible_blockers_with(s, t, player, move |blocker, already_blocking| {
        s.battlefield().iter().copied().any(|attacker| {
            (!already_blocking || !s.object(blocker).blocks(attacker))
                && can_block(s, t, blocker, attacker)
        })
    })
}

/// Whether being tapped keeps the creature from blocking, "The chosen creatures must be
/// untapped" (see CR 509.1a), which a rule may lift.
#[inline]
pub fn tapped_bars_block<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).is_tapped() && !crate::continuous::combat_rules::blocks_though_tapped(s, t, slot)
}

/// Applies the defending creature's restrictions before asking whether it has a target.
fn eligible_blockers_with<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    has_target: impl Fn(L::Slot, bool) -> bool + 'a,
) -> impl Iterator<Item = L::Slot> + 'a {
    // A battle can't block, even if it is also a creature (see CR 509.1a), and no permanent
    // is a battle in a game without one.
    let barred = if t.can(Capability::Battles) {
        Types::BATTLE
    } else {
        Types::NONE
    };
    s.permanents_with_derived()
        .filter_map(move |(slot, derived)| {
            if derived.controller != player
                || !derived.types.contains(Types::CREATURE)
                || derived.types.intersects(barred)
            {
                return None;
            }
            let o = s.object(slot);
            let can = !tapped_bars_block(s, t, slot)
                && if o.is_blocking() {
                    rule_change::multiple_blocks_possible(t)
                        && can_block_again(s, t, slot)
                        && has_target(slot, true)
                } else {
                    !rule_change::cant_block(s, t, slot) && has_target(slot, false)
                };
            can.then_some(slot)
        })
}

/// Whether the creature can add a block to those already declared (see CR 509.1a).
#[cold]
#[inline(never)]
fn can_block_again<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot) -> bool {
    rule_change::more_blocks(s, t, blocker) > 0 && !rule_change::cant_block(s, t, blocker)
}

/// Whether some defending player has a creature that can block now, so that declaring
/// blockers is a decision.
pub(crate) fn can_declare_blockers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    defenders::next_blocking_player(s, t, PlayerSet::NOBODY).is_some()
}

/// Whether the defending player `player` has a creature that can block now.
fn can_declare_blockers_as<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    if t.can(Capability::CombatRequirements) {
        return requirements::can_declare_blockers(s, t, player);
    }
    eligible_blockers(s, t, player).next().is_some()
}

/// Whether the game is in the combat phase, after attackers may have been declared.
pub(crate) fn in_combat(step: TurnStep) -> bool {
    matches!(
        step,
        TurnStep::DeclareAttackers
            | TurnStep::DeclareBlockers
            | TurnStep::FirstStrikeDamage
            | TurnStep::CombatDamage
            | TurnStep::EndOfCombat
    )
}
