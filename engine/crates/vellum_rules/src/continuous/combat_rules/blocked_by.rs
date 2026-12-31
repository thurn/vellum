//! The restrictions on which creatures may block an attacker and how many
//! ([`vellum_card::Governed::BlockedBy`]), in force as blockers are declared (see [CR 509.1b]):
//! "The defending player checks each creature they control to see whether it's affected by any
//! restrictions (effects that say a creature can't block, or that it can't block unless some
//! condition is met). If any restrictions are being disobeyed, the declaration of blockers is
//! illegal." A game whose cards say none asks one test of its table.
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the restrictions for the declaration of blockers.

use vellum_card::{BlockedBy, Comparison, Filter, Governed, Stat, StatValue, Words};
use vellum_kernel::Number as _;

use super::any_rule_in_force;
use super::landwalk::{blocks_despite_landwalk, is_landwalk};
use super::reach::{accepts_reach, reaches};
use crate::card::Types;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::interpret::amount_for;
use crate::layout::Layout;
use crate::state::{AttackTarget, RuleId, RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether a restriction on `attacker` refuses `blocker` as one of its blockers: "can't be
/// blocked by Walls" of a Wall, "can't be blocked except by creatures with flying" of a
/// creature without flying, or "can't be blocked by creatures with greater power" of one with
/// greater power, or its mirror with less power than the attacker or than the permanent that says it
/// (see [CR 509.1b]), or "only by creatures in the same sector" of one in another. Read as blockers are declared, so a blocker whose power
/// or types change afterwards stays blocking. One test while no card of the game says it.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[inline]
pub(crate) fn refuses_blocker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::BlockedBy);
    let by_sector = t.rules_of(RuleKind::BlocksSameSector);
    !of_kind.is_empty() && refused_in_force(s, t, attacker, blocker, of_kind)
        || !by_sector.is_empty() && in_another_sector(s, attacker, blocker, by_sector)
}

/// Whether a rule of `of_kind` in force lets `attacker` be blocked only by creatures in its own
/// sector and `blocker` is not in it ([`RuleKind::BlocksSameSector`], see CR 702.158e). An attacker
/// with no sector is in none of them, so the rule says nothing of it.
#[cold]
#[inline(never)]
fn in_another_sector<L: Layout>(
    s: &State<L>,
    attacker: L::Slot,
    blocker: L::Slot,
    of_kind: Rules,
) -> bool {
    let in_force = s.rules_for(s.controller(attacker)).common(of_kind);
    !in_force.is_empty()
        && (s.sector_of(attacker)).is_some_and(|sector| s.sector_of(blocker) != Some(sector))
}

#[cold]
#[inline(never)]
fn refused_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
    of_kind: Rules,
) -> bool {
    any_in_force(
        s,
        t,
        attacker,
        of_kind,
        |id, by, (maker, you), words| match by {
            BlockedBy::Matching(_) if by.targeted_blocker().is_some() => s
                .rule_partners(s.object_ref(attacker), id)
                .any(|partner| partner == s.object_ref(blocker)),
            BlockedBy::Matching(_) if by.names_a_chosen_color() => {
                // The color is the one each effect on the attacker began with.
                let of_this = Rules::NONE.with(id);
                (s.object_rule_numbers(s.object_ref(attacker), of_this))
                    .any(|color| u32::from(s.colors(t, blocker).0) & color != 0)
            }
            BlockedBy::Matching(_) if by.names_a_chosen_player() => {
                // The player is the one each effect on the attacker began with, whose creatures
                // are read as blockers are declared (see CR 509.1b).
                let controller = u32::from(s.controller(blocker).get());
                (s.object_rule_numbers(s.object_ref(attacker), Rules::NONE.with(id)))
                    .any(|player| player == controller)
            }
            // "Creatures with power less than the number of Islands you control": the number
            // is counted as blockers are declared, with the rule's "you" (see CR 509.1b).
            BlockedBy::Matching(&Filter::Stat {
                stat: Stat::Power,
                cmp: Comparison::LessThan,
                value: StatValue::Amount(amount),
            }) => amount_for(s, t, maker.unwrap_or(attacker), you, *amount)
                .is_ok_and(|count| s.power(t, blocker).to_i64() < i64::from(count)),
            BlockedBy::Matching(filter) => filter.matches(s, t, blocker, you, words),
            BlockedBy::OnlyMatching(filter) => {
                !(filter.matches(s, t, blocker, you, words)
                    || (reaches(s, t, blocker, attacker) && accepts_reach(filter)))
            }
            // The labels are those the attacker has now, and a blocker is in the piles it was put
            // into and has not changed controller since.
            BlockedBy::OnlyMatchingOrInPile(filter) => {
                s.label_refuses(attacker, blocker)
                    && !(filter.matches(s, t, blocker, you, words)
                        || (reaches(s, t, blocker, attacker) && accepts_reach(filter)))
            }
            BlockedBy::GreaterPower => greater_power_cant_block(s, t, attacker, blocker),
            BlockedBy::LesserPower => s.power(t, blocker) < s.power(t, attacker),
            BlockedBy::SourceLesserPower => {
                maker.is_some_and(|maker| s.power(t, blocker) < s.power(t, maker))
            }
            BlockedBy::AtLeast(_)
            | BlockedBy::AtMost(_)
            | BlockedBy::AllDefendingCreatures
            | BlockedBy::ExactlyOneIfAble
            | BlockedBy::AtLeastIfAble(_) => false,
            BlockedBy::UnlessAttackingOwner => !attacks_its_owner(s, attacker),
            BlockedBy::DefendingPlayerControls(filter) => {
                !(blocks_despite_landwalk(s, t, blocker) && is_landwalk(filter))
                    && defender_controls(s, t, attacker, filter, (you, words))
            }
        },
    )
}

/// Whether `blocker` has greater power than `attacker`, which "can't be blocked by creatures
/// with greater power" refuses ([`BlockedBy::GreaterPower`]). Power is compared as blockers
/// are declared.
fn greater_power_cant_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    blocker: L::Slot,
) -> bool {
    s.power(t, blocker) > s.power(t, attacker)
}

/// Whether the player `attacker` attacks, or whose planeswalker or battle it attacks, controls a
/// permanent `filter` accepts ([`BlockedBy::DefendingPlayerControls`], see CR 702.14c). With no
/// defending player there is nothing to block it.
fn defender_controls<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    filter: &vellum_card::Filter,
    (you, words): (Seat, &Words),
) -> bool {
    s.defending_player(attacker).is_some_and(|defender| {
        s.battlefield()
            .iter()
            .any(|&p| s.controller(p) == defender && filter.matches(s, t, p, you, words))
    })
}

/// Whether `attacker` attacks its owner, or a planeswalker or a battle that its owner controls
/// ([`BlockedBy::UnlessAttackingOwner`]). One whose planeswalker or battle has left combat attacks
/// nothing (see CR 506.4c).
fn attacks_its_owner<L: Layout>(s: &State<L>, attacker: L::Slot) -> bool {
    let defender = match s.object(attacker).attack_target() {
        Some(AttackTarget::Player(player)) => player,
        Some(AttackTarget::Planeswalker(permanent) | AttackTarget::Battle(permanent)) => {
            s.controller(permanent)
        }
        Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)) | None => return false,
    };
    s.object(attacker).owner() == Some(defender)
}

/// How many creatures the player `attacker` attacks controls, or whose planeswalker or battle it
/// attacks: as many as must block it where all of them must
/// ([`BlockedBy::AllDefendingCreatures`]). A tapped one counts, though it can't block, so that
/// nothing can then block the attacker.
fn defending_creatures<L: Layout>(s: &State<L>, attacker: L::Slot) -> u16 {
    let Some(defender) = s.defending_player(attacker) else {
        return 0;
    };
    let theirs = (s.permanents_with_derived())
        .filter(|(_, d)| d.controller == defender && d.types.contains(Types::CREATURE))
        .map(|(slot, _)| slot)
        .collect();
    u16::try_from(s.each_token(theirs).count()).unwrap_or(u16::MAX)
}

/// The fewest and the most creatures that may block `attacker` under its restrictions, menace
/// aside: the largest "except by N or more creatures", all the defending player's creatures
/// counting as one such number, and the smallest "by more than N
/// creatures" (see [CR 509.1b]). `(1, u16::MAX)` while no restriction says either. With a
/// minimum above the maximum, no creature can block it.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[inline]
pub fn blocker_bounds<L: Layout>(s: &State<L>, t: &GameTable, attacker: L::Slot) -> (u16, u16) {
    let of_kind = t.rules_of(RuleKind::BlockedBy);
    if of_kind.is_empty() {
        return (1, u16::MAX);
    }
    bounds_in_force(s, t, attacker, of_kind)
}

#[cold]
#[inline(never)]
fn bounds_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    of_kind: Rules,
) -> (u16, u16) {
    let (mut least, mut most) = (1, u16::MAX);
    any_in_force(s, t, attacker, of_kind, |_, by, _, _| {
        match by {
            BlockedBy::AtLeast(n) => least = least.max(u16::from(n)),
            BlockedBy::AtMost(n) => most = most.min(u16::from(n)),
            BlockedBy::AllDefendingCreatures => least = least.max(defending_creatures(s, attacker)),
            BlockedBy::Matching(_)
            | BlockedBy::OnlyMatching(_)
            | BlockedBy::OnlyMatchingOrInPile(_)
            | BlockedBy::GreaterPower
            | BlockedBy::LesserPower
            | BlockedBy::SourceLesserPower
            | BlockedBy::DefendingPlayerControls(_)
            | BlockedBy::UnlessAttackingOwner
            | BlockedBy::ExactlyOneIfAble
            | BlockedBy::AtLeastIfAble(_) => {}
        }
        false
    });
    (least, most)
}

/// The rule changes of the game that say an attacker must be blocked by exactly one creature if
/// able ([`BlockedBy::ExactlyOneIfAble`]), each a requirement and no restriction (see
/// [CR 509.1c]): "The defending player checks each creature they control to see whether it's
/// affected by any requirements". One test while no card of the game restricts its blockers.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[inline]
pub(crate) fn one_blocker_requirements(t: &GameTable) -> Rules {
    (t.rules_of(RuleKind::BlockedBy).iter())
        .filter(|&id| {
            matches!(
                t.rule(id).what,
                Governed::BlockedBy {
                    by: BlockedBy::ExactlyOneIfAble,
                    ..
                }
            )
        })
        .fold(Rules::NONE, Rules::with)
}

/// The rule changes of the game that say an attacker must be blocked by some number of creatures or
/// more if able ([`BlockedBy::AtLeastIfAble`]), each with that number. Each is a requirement, as
/// [`one_blocker_requirements`] are. One test while no card of the game restricts its blockers.
#[inline]
pub(crate) fn crowd_requirements(t: &GameTable) -> impl Iterator<Item = (RuleId, u16)> {
    (t.rules_of(RuleKind::BlockedBy).iter()).filter_map(|id| {
        if let Governed::BlockedBy {
            by: BlockedBy::AtLeastIfAble(least),
            ..
        } = t.rule(id).what
        {
            Some((id, u16::from(least)))
        } else {
            None
        }
    })
}

/// Whether `visit` says yes of any [`Governed::BlockedBy`] restriction in force on `attacker`
/// ([`any_rule_in_force`]), with the permanent whose ability says it (the attacker for one that is
/// its own or that an effect gave it, none for an emblem's), and the player and words its filter is
/// read for.
fn any_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    of_kind: Rules,
    mut visit: impl FnMut(RuleId, BlockedBy, (Option<L::Slot>, Seat), &Words) -> bool,
) -> bool {
    any_rule_in_force(s, t, attacker, of_kind, &mut |id, by_whom, words| {
        let Governed::BlockedBy { by, .. } = t.rule(id).what else {
            unreachable!("a rule of kind `BlockedBy`");
        };
        visit(id, by, by_whom, words)
    })
}
