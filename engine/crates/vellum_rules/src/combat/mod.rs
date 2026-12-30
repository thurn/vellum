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
use crate::continuous::{combat_rules, layers, rule_change};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{EventKind, Sink};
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
pub(crate) mod attackable;
pub(crate) mod attacks_others;
pub(crate) mod attacks_permanent;
pub(crate) mod attacks_player;
mod banding;
pub(crate) mod battles;
pub(crate) mod block_cost;
mod blocks;
pub(crate) mod crowded;
pub mod damage;
pub(super) mod defenders;
mod departed;
pub(crate) mod direction;
mod evasion;
mod finish;
mod prune;
pub(crate) mod requirements;
pub(super) mod stacks;
mod unattackable;
pub(crate) mod undeclared;

pub(crate) use assignment::damage_may_ask;
pub use assignment::first_strike_step;
pub use assignment::{assigned, assigner, combat_damage_shares, preferred_damage};
pub use assignment::{begin_damage, divide};
pub(crate) use assignment::{division_decision, exact_decision, settle_damage, settle_exact};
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

/// The active player's creatures that can still be declared as attackers.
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
    let active = s.turn().active();
    let restricted = rule_change::attacks_restricted(t);
    // A game with no attack restriction, no card with defender and no battle asks each
    // creature one test here, and the rest is out of line, so the loop stays small enough to
    // inline.
    let gated = restricted || t.can_either(Capability::CombatRequirements, Capability::Battles);
    s.permanents_with_derived()
        .filter_map(move |(slot, derived)| {
            let o = s.object(slot);
            (derived.controller == active
                && derived.types.contains(Types::CREATURE)
                && !o.is_tapped()
                && (!o.is_summoning_sick() || derived.keywords.contains(Keywords::HASTE))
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
/// is a decision.
pub fn can_declare_attackers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    eligible_attackers::<L, false>(s, t).next().is_some()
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
    if o.is_summoning_sick() && !derived.keywords.contains(Keywords::HASTE) {
        return Some(crate::decision::Refusal::SummoningSickness);
    }
    if t.can(Capability::CombatRequirements)
        && (combat_rules::defender_stops(s, t, slot)
            || attack_parts::cant_pay(s, t, slot)
            || attackable::cant_pay(s, t, slot)
            || (crowded::possible(t) && crowded::nowhere_to_attack(s, t, slot)))
    {
        return Some(crate::decision::Refusal::CantAttack);
    }
    if rule_change::attacks_restricted(t) {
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
    if can_declare_attackers(s, t) {
        s.ask(Pending::DeclareAttackers {
            attacker: None,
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
pub fn attack_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: Option<L::Slot>,
) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let player = s.turn().active();
    let (decider, kind, part) = if attacker.is_none() {
        if t.can(Capability::CombatRequirements) {
            requirements::attack_options(s, t, &mut list)?;
        } else {
            list.push(Opt::Done)?;
            let eligible: Bitboard<L::Slot> = eligible_attackers::<L, false>(s, t).collect();
            let attackers = collapse(s, eligible);
            let groups = s.profile().group_picks.contains(s.turn().active())
                && eligible.count() > attackers.count()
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
            defenders::ask_attackers(s, Some(slot));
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
            defenders::ask_attackers(s, None);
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
            defenders::ask_attackers(s, None);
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
            || (evasion.contains(Keywords::SHADOW)
                && !(t.can(Capability::CombatRequirements)
                    && combat_rules::blocks_shadow(s, t, blocker)))
                == has(s, blocker, Keywords::SHADOW))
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

/// The declare blockers step's turn-based action begins ([CR 509.1]): "First, the defending player
/// declares blockers. This turn-based action doesn't use the stack." With more than one
/// defending player, the first who can block declares first (see CR 802.4).
///
/// [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
///
/// With no player able to declare a blocker, the declaration is complete at once, so an
/// "attacks and isn't blocked" ability of each attacker triggers then (see CR 509.3g).
pub(crate) fn begin_blockers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let first = defenders::next_blocking_player(s, t, PlayerSet::NOBODY);
    if let Some((_, done)) = first {
        s.ask(Pending::DeclareBlockers {
            blocker: None,
            done,
            most: u8::MAX,
        });
    }
    // No attacker is unblocked while the question is open, and each is from now on without one.
    s.unblocked_changed();
    layers::refresh(s, t, sink)?;
    if first.is_none() && t.listens_anywhere().hears(EventKind::Blocked) {
        blocks::raise_blocked_pairs(s, t)?;
    }
    Ok(())
}

/// The next pick of the block declaration: a creature or done, or, for the creature just
/// chosen, the attacker it blocks. Evasion prunes both. If the game has extra
/// blocking restrictions or requirements, each pick must leave a legal completion
/// that obeys the most requirements (see CR 509.1b, see CR 509.1c). The blocks are the defending
/// player's whoever chooses them ([`defenders::chooser`]).
pub fn block_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: Option<L::Slot>,
) -> Result<Decision<L>, Full> {
    if let Some(blocker) = blocker {
        let player = s.controller(blocker);
        let candidates = if t.can(Capability::CombatRequirements) {
            requirements::block_targets(s, t, blocker)?
        } else {
            let legal = s
                .battlefield()
                .iter()
                .copied()
                .filter(|&a| can_block(s, t, blocker, a));
            let attackers = if rule_change::multiple_blocks_possible(t) {
                legal.filter(|&a| !s.object(blocker).blocks(a)).collect()
            } else {
                legal.collect()
            };
            collapse(s, attackers)
        };
        return Ok(Decision {
            player,
            decider: defenders::chooser(s, t, player),
            kind: DecisionKind::BlockTarget,
            candidates: Candidates::Objects(candidates),
            // The creature just chosen is the one being aimed.
            prompt: Prompt::new(Purpose::Block).part(Part::Aim),
            about: Bitboard::single(blocker),
            filter: None,
        });
    }
    let player = blocking_player(s).expect("a block declaration has a defending player");
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if t.can(Capability::CombatRequirements) {
        requirements::block_options(s, t, player, &mut list)?;
    } else {
        list.push(Opt::Done)?;
        let able = eligible_blockers(s, t, player).collect();
        Candidates::<L>::extend_options(&mut list, collapse(s, able), |out, slot| {
            out.push(Opt::Block(slot))
        })?;
    }
    Ok(Decision {
        player,
        decider: defenders::chooser(s, t, player),
        kind: DecisionKind::Blocker,
        candidates: Candidates::Options(list),
        prompt: Prompt::new(Purpose::Block),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Chooses the next blocker or finishes the declaration ([CR 509.1a]):
/// "The defending player chooses which creatures they control, if any, will block."
///
/// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
pub fn choose_blocker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    option: Opt<L>,
) -> Result<(), Full> {
    match option {
        Opt::Block(slot) => {
            let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
            block_with(s, s.permanent_at(slot).expect("a declared blocker"));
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
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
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
        | Opt::PayLifeForMana { .. }
        | Opt::Companion => finish_blocks(s, t, sink),
    }
}

/// Declares a blocker, whose attacker is the next pick.
///
/// [CR 509.1g](https://yawgatog.com/resources/magic-rules/#R5091g): "Each chosen creature still
/// controlled by the defending player becomes a blocking creature."
fn block_with<L: Layout>(s: &mut State<L>, blocker: Permanent<L>) {
    if !s.object(blocker.slot()).is_blocking() {
        s.declare_blocker(blocker);
    }
    s.ask(Pending::DeclareBlockers {
        blocker: Some(blocker.slot()),
        done: defenders::done(s),
        most: defenders::most(s),
    });
}

/// Has the blocker just declared block `attacker`.
///
/// [CR 509.1h](https://yawgatog.com/resources/magic-rules/#R5091h): "An attacking creature with one
/// or more creatures declared as blockers for it becomes a blocked creature". It becomes blocked as
/// soon as its first blocker is chosen, so a blocked and an unblocked attacker are never offered as
/// interchangeable to the next blocker.
pub fn block_attacker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
) -> Result<(), Full> {
    let Pending::DeclareBlockers {
        blocker: Some(blocker),
        done,
        most,
    } = *s.pending()
    else {
        unreachable!("a block target without a blocker");
    };
    let attacker = crate::zones::tokens::stack::split_one(s, sink, attacker)?;
    let blocker = s.permanent_at(blocker).expect("a declared blocker");
    let attacker = s.permanent_at(attacker).expect("a declared attacker");
    s.block(blocker, attacker)?;
    if t.can(Capability::Banding) && !t.can(Capability::CombatRequirements) {
        banding::spread_block(s, blocker, attacker)?;
    }
    // The next creature may block unasked, before the engine's loop refreshes: a static ability
    // of "creatures blocking this creature" applies from this block on.
    layers::refresh(s, t, sink)?;
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most,
    });
    Ok(())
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
