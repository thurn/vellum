//! Combat requirements, restrictions and costs to attack in force (see [CR 508.1c], see
//! [CR 508.1d], see [CR 509.1b], see [CR 509.1c]): the rule changes the declarations of
//! attackers and blockers obey, found on the creature they are about or for the player they
//! apply to. A game whose cards have none asks one test of its table.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Reads combat rule changes for the declarations that obey them.

use vellum_card::{AbilityKind, Governed, Keywords, ManaCost, Objects, Words};

use super::rule_change::{
    groups, maker_of, object_rules, own_condition_holds, restricted_by_an_effect,
};

mod blocked_by;
mod counted_cost;
mod counter_tax;
mod defender_against;
mod landwalk;
mod named_player;
pub(crate) mod phyrexian;
mod reach;
mod shadow;
mod tapped;
mod totals;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, RuleId, RuleKind, Rules, State};
use crate::table::{Capability, GameTable};
pub use blocked_by::blocker_bounds;
pub(crate) use blocked_by::{one_blocker_requirements, refuses_blocker};
pub(crate) use counter_tax::{
    attacks_for_free, tax_per_counter, tax_per_counter_in_force, tax_per_counter_possible,
};
pub(crate) use defender_against::{defender_waived_against, partial_defender_waiver};
pub(crate) use landwalk::blocks_despite_landwalk;
pub(crate) use named_player::must_attack_named_player;
pub(crate) use reach::reaches;
pub use shadow::blocks_shadow;
pub use tapped::blocks_though_tapped;
pub(crate) use totals::{add_checked, times};

/// The combat requirements and restrictions in force about the creature in `slot`
/// ([`RuleKind::OF_A_CREATURE_IN_COMBAT`]), which the declarations of attackers and blockers
/// obey (see [CR 508.1c], see [CR 508.1d], see [CR 509.1b], see [CR 509.1c]): "The defending
/// player checks each creature they control to see whether it's affected by any requirements
/// (effects that say a creature must block, or that it must block if some condition is
/// met)." One test in a game whose cards have none ([`Capability::CombatRequirements`]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[inline]
pub fn combat_rules_on<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    if !t.can(Capability::CombatRequirements) {
        return Rules::NONE;
    }
    combat_rules_in_force(s, t, slot)
}

/// The number of live effects and static abilities that make the given requirements about one
/// creature. Each counts even when it has the same rule ID as another (see [CR 509.1c]):
/// "If the number of requirements that are being obeyed is fewer than the maximum possible
/// number of requirements that could be obeyed without disobeying any restrictions, the
/// declaration of blockers is illegal."
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[inline]
pub(crate) fn combat_requirement_count<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    rules: Rules,
) -> usize {
    if rules.is_empty() {
        return 0;
    }
    count_requirements_in_force(s, t, slot, rules)
}

#[cold]
#[inline(never)]
fn count_requirements_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    rules: Rules,
) -> usize {
    let made_by = |maker, about| {
        s.abilities(t, maker)
            .filter(|&(index, ability)| {
                ability.kind() == AbilityKind::Static
                    && ability.rule().is_some_and(|rule| {
                        rule.what.about() == Some(about)
                            && t.rule_id(rule).is_some_and(|id| rules.contains(id))
                    })
                    && crate::interpret::static_condition_holds(s, t, maker, index, ability)
            })
            .count()
    };
    let attached: usize = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&maker| s.object(maker).attached_to() == Some(slot))
        .map(|maker| made_by(maker, Objects::AttachedTo))
        .sum();
    made_by(slot, Objects::This)
        + attached
        + s.effect_rule_ids_on(s.object_ref(slot))
            .filter(|&id| rules.contains(id))
            .count()
}

/// [`combat_rules_on`] in a game whose cards have a combat rule. A rule is about the creature
/// when one of these makes it:
/// - a static ability of its own whose condition holds and that it still has, about
///   [`vellum_card::Objects::This`];
/// - a static ability of an Aura or Equipment attached to it whose condition holds and that
///   the Aura or Equipment still has, about [`vellum_card::Objects::AttachedTo`];
/// - a resolved effect that started it about the creature, for as long as it lasts
///   ([`State::effect_rules_on`]).
#[cold]
#[inline(never)]
fn combat_rules_in_force<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    let kinds = (RuleKind::OF_A_CREATURE_IN_COMBAT.iter())
        .fold(Rules::NONE, |rules, &kind| rules.union(t.rules_of(kind)));
    if kinds.is_empty() {
        return Rules::NONE;
    }
    let made_by = |maker: L::Slot, about: vellum_card::Objects| {
        let made = object_rules(s, t, maker).common(kinds);
        made.iter()
            .filter(|&id| {
                t.rule(id).what.about() == Some(about)
                    && (!s.abilities_may_be_lost() || maker_of(s, t, maker, id).is_some())
                    && own_condition_holds(s, t, maker, id)
            })
            .fold(Rules::NONE, Rules::with)
    };
    let attached = (s.battlefield().iter())
        .filter(|&&permanent| s.object(permanent).attached_to() == Some(slot))
        .fold(Rules::NONE, |rules, &permanent| {
            rules.union(made_by(permanent, vellum_card::Objects::AttachedTo))
        });
    let started = s.effect_rules_on(s.object_ref(slot)).common(kinds);
    made_by(slot, vellum_card::Objects::This)
        .union(attached)
        .union(started)
}

/// Whether an Aura or Equipment attached to the creature in `slot` bans it from attacking or
/// blocking, as Pacifism's "Enchanted creature can't attack or block." does, or keeps it from
/// untapping, as Watery Grasp does: a rule of `of_kind` ([`RuleKind::CantAttack`],
/// [`RuleKind::CantBlock`] or [`RuleKind::StaysTapped`]) about
/// [`vellum_card::Objects::AttachedTo`] that a static ability of the attached permanent still
/// makes and whose condition holds. These are restrictions (see [CR 508.1c]): "effects that say
/// a creature can't attack, or that it can't attack unless some condition is met", and (see
/// [CR 509.1b]) "effects that say a creature can't block, or that it can't block unless some
/// condition is met". One walk of the kind's rules while no card of the game says it of an
/// attached creature.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[inline]
pub(crate) fn attached_ban<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    let about_attached = (of_kind.iter())
        .filter(|&id| t.rule(id).what.about() == Some(Objects::AttachedTo))
        .fold(Rules::NONE, Rules::with);
    !about_attached.is_empty() && attached_ban_in_force(s, t, slot, about_attached)
}

/// Which parts of combat something other than a creature's own abilities bans it from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombatBans {
    pub attack: bool,
    pub block: bool,
}

/// What an attached Aura or Equipment, or a resolved effect, bans the creature in `slot` from,
/// for the table to mark on it. These are restrictions on attacking (see [CR 508.1c]) and on
/// blocking (see [CR 509.1b]): "effects that say a creature can't block, or that it can't block
/// unless some condition is met". A ban that the creature's own text prints is left out.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[must_use]
pub fn combat_bans_from_effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> CombatBans {
    let banned = |kind| {
        let of_kind = t.rules_of(kind);
        !of_kind.is_empty()
            && (attached_ban(s, t, slot, of_kind) || restricted_by_an_effect(s, slot, of_kind))
    };
    let with_others = |kind| groups::started_on(s, t, slot, kind);
    let started = |controller| s.started_rules_for(controller);
    CombatBans {
        attack: banned(RuleKind::CantAttack)
            || with_others(RuleKind::CreaturesCantAttack)
            || forbidden_for_controller(s, t, slot, started),
        block: banned(RuleKind::CantBlock) || with_others(RuleKind::CantBlock),
    }
}

/// [`attached_ban`] in a game whose cards say it of an attached creature.
#[cold]
#[inline(never)]
fn attached_ban_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    about_attached: Rules,
) -> bool {
    (s.battlefield().iter())
        .filter(|&&permanent| s.object(permanent).attached_to() == Some(slot))
        .any(|&permanent| {
            (object_rules(s, t, permanent).common(about_attached).iter()).any(|id| {
                (!s.abilities_may_be_lost() || maker_of(s, t, permanent, id).is_some())
                    && own_condition_holds(s, t, permanent, id)
                    // Its controller may have paid to ignore it (see CR 116.2d).
                    && !crate::game::ignoring::ignores(s, t, permanent, s.controller(slot))
            })
        })
}

/// Whether defender keeps the creature in `slot` from attacking (see [CR 702.3b]): "A creature
/// with defender can't attack." A creature with defender can attack if a static ability or
/// resolved effect says it can attack as though it didn't have defender
/// ([`RuleKind::IgnoresDefender`]), read as attackers are declared (see [CR 508.1c]). When no
/// card in the game waives defender, this is only the keyword test plus one empty-set test
/// behind it.
///
/// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[inline]
pub fn defender_stops<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    if !s.derived(slot).keywords.contains(Keywords::DEFENDER) {
        return false;
    }
    let of_kind = t.rules_of(RuleKind::IgnoresDefender);
    if !of_kind.is_empty() && ignores_defender(s, t, slot, of_kind) {
        return false;
    }
    let against = t.rules_of(RuleKind::IgnoresDefenderAgainst);
    against.is_empty() || defender_waived_against(s, t, slot).is_empty()
}

/// Whether an [`RuleKind::IgnoresDefender`] rule in force on `slot` waives defender: its own
/// static ability, an Aura's or Equipment's about it, a resolved effect on it
/// ([`combat_rules_on`]), or a permanent's or emblem's static ability about the creatures a
/// filter accepts (such as High Alert's "Each creature you control can attack as though it
/// didn't have defender.").
#[cold]
#[inline(never)]
pub(super) fn ignores_defender<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    any_rule_in_force(s, t, slot, of_kind, &mut |_, _, _| true)
}

/// What [`any_rule_in_force`] asks of a rule: with the permanent that says it, and the player and
/// words that its filter is read for.
type Visit<'a, L> = dyn FnMut(RuleId, (Option<<L as Layout>::Slot>, Seat), &Words) -> bool + 'a;

/// Whether `visit` says yes of any rule of `of_kind` in force on `creature`, with the permanent
/// that says it (`creature` for one of its own, none for an emblem's) and the player and words its
/// filter is read for. A rule is the creature's own ([`combat_rules_on`]: its
/// own static ability, an Aura's or Equipment's about it, or one a resolved effect started),
/// read for the creature's controller; or a static ability of a permanent or an emblem says it
/// of the creatures a filter accepts, read for that permanent's controller or the emblem's
/// holder, as the Ring's "Your Ring-bearer ... can't be blocked by creatures with greater
/// power." and "Each creature assigns combat damage equal to its toughness rather than its
/// power." are (see CR 114.4).
pub(crate) fn any_rule_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creature: L::Slot,
    of_kind: Rules,
    visit: &mut Visit<'_, L>,
) -> bool {
    let own = combat_rules_on(s, t, creature).common(of_kind);
    if !own.is_empty() {
        let you = s.controller(creature);
        let words = s.words_of(creature);
        if own
            .iter()
            .any(|id| visit(id, (Some(creature), you), &words))
        {
            return true;
        }
    }
    // A permanent's own "this creature ..." is about it alone, and was read above, as was an Aura's
    // or Equipment's rule. With no rule about the creatures a filter accepts, no permanent or
    // emblem is asked.
    let of_kind = (of_kind.iter())
        .filter(|&id| matches!(t.rule(id).what.about(), Some(Objects::All { .. })))
        .fold(Rules::NONE, Rules::with);
    if of_kind.is_empty() {
        return false;
    }
    let mut said = |id, maker, you: Seat, words: &Words| {
        let what = t.rule(id).what;
        let Some(Objects::All { filter, .. }) = what.about() else {
            return false;
        };
        filter.matches(s, t, creature, you, words) && visit(id, (maker, you), words)
    };
    let lost = s.any_abilities_lost();
    let by_permanent = s.permanents_with_derived().any(|(maker, d)| {
        object_rules(s, t, maker).common(of_kind).iter().any(|id| {
            (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
                && said(id, Some(maker), d.controller, &s.words_of(maker))
        })
    });
    by_permanent
        || s.players().in_seat_order().any(|holder| {
            s.player(holder).emblems().iter().any(|&card| {
                let rules = crate::definition::Definition::<L>::of_card(card).rules(t);
                (rules.common(of_kind).iter()).any(|id| said(id, None, holder, &Words::NONE))
            })
        })
}

/// Whether each blocking restriction on `blocker` allows it to block `attacker`
/// (see [CR 509.1b]): "If any restrictions are being disobeyed, the declaration of
/// blockers is illegal." Each rule's filter is read against the attacker's current
/// characteristics, for the controller and with the words of the permanent whose static ability
/// makes the rule: the blocker, or each Aura or Equipment attached to it (see CR 109.5). A rule that
/// a resolved effect started on the blocker is read for the controller of that effect, whom each
/// such effect keeps ([`Continuous::RuleBy`](crate::state::Continuous::RuleBy)), and the card table
/// accepts no filter that uses words in one.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
pub(crate) fn blocks_only_allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::BlocksOnly);
    if of_kind.is_empty() {
        return true;
    }
    !any_rule_in_force(s, t, blocker, of_kind, &mut |id, (_, you), words| {
        let Governed::BlocksOnly {
            blockers,
            attackers,
        } = t.rule(id).what
        else {
            unreachable!("a rule restricting a blocker's attackers");
        };
        if *attackers == vellum_card::Filter::NO_STRONGER_THAN_THIS {
            return s.power(t, attacker) > s.power(t, blocker);
        }
        if blockers == Objects::AttachedTo {
            return !attached_makers(s, t, blocker, id).all(|maker| {
                attackers.matches(s, t, attacker, s.controller(maker), &s.words_of(maker))
            });
        }
        if !matches!(blockers, Objects::This | Objects::All { .. }) {
            return (s.object_rule_numbers(s.object_ref(blocker), Rules::NONE.with(id)))
                .filter_map(|seat| Seat::ALL.get(usize::try_from(seat).ok()?).copied())
                .any(|you| !attackers.matches(s, t, attacker, you, words));
        }
        !attackers.matches(s, t, attacker, you, words)
    })
}

/// Each requirement on this attacker names a set of possible blockers. See CR 509.1c:
/// "The defending player checks each creature they control to see whether it's affected
/// by any requirements". The declaration decides which of these creatures can actually block.
#[cold]
pub(crate) fn required_blockers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    defender: Seat,
    rules: Rules,
) -> Vec<crate::bitboard::Bitboard<L::Slot>> {
    let mut sets = Vec::new();
    for id in rules.common(t.rules_of(RuleKind::RequireBlock)).iter() {
        let Governed::RequireBlock {
            attackers,
            blockers: &Objects::All { filter, .. },
        } = t.rule(id).what
        else {
            unreachable!("only a battlefield filter is registered");
        };
        let mut add = |maker| {
            let candidates = s.permanents().slots().filter(|slot| {
                s.controller(slot) == defender
                    && s.derived(slot).types.contains(vellum_card::Types::CREATURE)
                    && filter.matches(s, t, slot, s.controller(maker), &s.words_of(maker))
            });
            if !candidates.is_empty() {
                sets.push(candidates);
            }
        };
        if attackers == Objects::AttachedTo {
            attached_makers(s, t, attacker, id).for_each(add);
        } else {
            add(attacker);
        }
    }
    sets
}

/// The Auras and Equipment attached to the creature in `slot` that make the rule `id` about it
/// now: each still has the static ability, whose condition holds.
pub(super) fn attached_makers<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
    id: RuleId,
) -> impl Iterator<Item = L::Slot> + 'a {
    s.battlefield().iter().copied().filter(move |&permanent| {
        s.object(permanent).attached_to() == Some(slot)
            && object_rules(s, t, permanent).contains(id)
            && (!s.abilities_may_be_lost() || maker_of(s, t, permanent, id).is_some())
            && own_condition_holds(s, t, permanent, id)
    })
}

/// The combat rules in force for `player` ([`RuleKind::CombatLimit`], [`RuleKind::AttackCost`]
/// and [`RuleKind::BlockCost`]): how many creatures may attack or block each combat, what
/// blocking costs and what attacking `player` costs (see [CR 508.1c], see [CR 508.1h]): "If any of the chosen creatures
/// require paying costs to attack, or if any optional costs to attack were chosen, the active
/// player determines the total cost to attack." They are kept current with the other rules
/// for players ([`State::rules_for`]). One test in a game whose cards have no combat rule.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
#[inline]
pub fn combat_rules_for<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Rules {
    if !t.can(Capability::CombatRequirements) {
        return Rules::NONE;
    }
    combat_player_rules(s, t, player)
}

/// [`combat_rules_for`] in a game whose cards have a combat rule.
#[cold]
#[inline(never)]
fn combat_player_rules<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Rules {
    let kinds = t
        .rules_of(RuleKind::CombatLimit)
        .union(t.rules_of(RuleKind::AttackCost))
        .union(t.rules_of(RuleKind::BlockCost));
    s.rules_for(player).common(kinds)
}

/// What one creature attacking `defending` costs its controller under the rule changes in force
/// for `defending` ([`RuleKind::AttackCost`]), as "Creatures can't attack you unless their
/// controller pays {2} for each creature they control that's attacking you." says: the sum
/// over every permanent that makes such a change for them, so two of them cost {4} a creature
/// (see [CR 508.1h]): "If any of the chosen creatures require paying costs to attack, or if any
/// optional costs to attack were chosen, the active player determines the total cost to
/// attack."
/// Zero, after one test, in a game whose cards have no combat rule. [`Full`] if the sum has
/// more of a symbol than a cost holds.
///
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
#[inline]
pub(crate) fn attack_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
) -> Result<ManaCost, Full> {
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    if in_force.is_empty() {
        return Ok(ManaCost::NONE);
    }
    attack_cost_of_makers(s, t, defending, in_force, false)
}

/// Whether some card of the game makes attacking a planeswalker cost something
/// ([`Governed::AttackCostWithPlaneswalkers`], [`Governed::AttackTaxPerCounter`],
/// [`Governed::WalkerAttackTax`]).
#[inline]
pub(crate) fn planeswalkers_may_cost(t: &GameTable) -> bool {
    t.rules_of(RuleKind::AttackCost).iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::AttackCostWithPlaneswalkers(_)
                | Governed::AttackCostWithPlaneswalkersBy(_)
                | Governed::AttackTaxPerCounter
                | Governed::WalkerAttackTax(_)
        )
    })
}

/// What one creature attacking a planeswalker that `defending` controls costs its controller:
/// the sum of the costs that name planeswalkers too, as "Creatures can't attack you or
/// planeswalkers you control unless their controller pays {1} for each of those creatures."
/// does. Each of those is also part of what attacking `defending` costs ([`attack_cost`]), but a cost
/// that names planeswalkers alone ([`Governed::WalkerAttackTax`]) is not, so attacking the
/// planeswalker may cost more than attacking the player.
pub(crate) fn planeswalker_attack_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
) -> Result<ManaCost, Full> {
    if !planeswalkers_may_cost(t) {
        return Ok(ManaCost::NONE);
    }
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    attack_cost_of_makers(s, t, defending, in_force, true)
}

/// What one creature attacking `target` costs its controller: a battle nothing, and neither does
/// what has left the battlefield.
pub(crate) fn attack_cost_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: AttackTarget<L>,
) -> Result<ManaCost, Full> {
    match target {
        AttackTarget::Player(player) => attack_cost(s, t, player),
        AttackTarget::Planeswalker(slot) => planeswalker_attack_cost(s, t, s.controller(slot)),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            Ok(ManaCost::NONE)
        }
    }
}

/// What one creature blocking costs `player` ([`RuleKind::BlockCost`]), as "As long as this
/// creature is attacking, creatures can't block unless their controller pays {1} for each of
/// those creatures." says: the sum over every permanent that makes such a change now, whoever
/// controls it, so two of them cost {2} a creature (see [CR 509.1d]): "If any of the chosen
/// creatures require paying costs to block, the defending player determines the total cost to
/// block." Zero, after one test, in a game whose cards have no combat rule. [`Full`] if the sum
/// has more of a symbol than a cost holds.
///
/// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
#[inline]
pub(crate) fn block_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<ManaCost, Full> {
    let in_force = combat_rules_for(s, t, player).common(t.rules_of(RuleKind::BlockCost));
    if in_force.is_empty() {
        return Ok(ManaCost::NONE);
    }
    cost_of_makers(s, t, in_force, |_, _, what| {
        let Governed::BlockCost(cost) = what else {
            unreachable!("a rule change of the kind that makes blocking cost mana");
        };
        Ok(cost)
    })
}

/// Whether some card of the game makes attacking or blocking cost mana on specific creatures
/// ([`RuleKind::CombatCostOn`]).
#[inline]
pub(crate) fn combat_cost_on_possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::CombatCostOn).is_empty()
}

/// What attacking or blocking with the creature in `slot` costs its controller from per-creature
/// combat cost rules ([`RuleKind::CombatCostOn`]), as "Enchanted creature can't attack or block
/// unless its controller pays {3}." and "This creature can't attack or block unless you pay {2}."
/// say: the sum over each such ability of its own and every permanent attached
/// to `slot` that makes such a rule (see [CR 508.1h], see [CR 509.1d]). Of a stack of tokens, what
/// one of them costs. Zero, after one test,
/// in a game with no such card.
///
/// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
/// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
#[inline]
pub(crate) fn combat_cost_on<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<ManaCost, Full> {
    let kind = t.rules_of(RuleKind::CombatCostOn);
    if kind.is_empty() {
        return Ok(ManaCost::NONE);
    }
    combat_cost_on_creature(s, t, slot, kind)
}

#[cold]
#[inline(never)]
fn combat_cost_on_creature<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: Rules,
) -> Result<ManaCost, Full> {
    let mut total = ManaCost::NONE;
    for id in kind.iter() {
        let what = t.rule(id).what;
        let cost_by = |maker| counted_cost::on_a_creature(s, t, maker, what);
        if what.about() == Some(Objects::This) {
            let cost = cost_by(slot)?;
            let abilities = combat_requirement_count(s, t, slot, Rules::NONE.with(id));
            let abilities = u64::try_from(abilities).map_err(|_| Full::here())?;
            total = add_checked(total, times::<u8>(cost, abilities)?)?;
            continue;
        }
        for maker in attached_makers(s, t, slot, id) {
            total = add_checked(total, times::<u8>(cost_by(maker)?, s.multiplicity(maker))?)?;
        }
    }
    Ok(total)
}

/// Whether some creature `player` controls costs mana to attack or block with
/// ([`combat_cost_on`]). A cost too large to count is one.
#[inline]
pub(crate) fn any_combat_cost_on<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    combat_cost_on_possible(t) && any_combat_cost_on_player(s, t, player)
}

#[cold]
#[inline(never)]
fn any_combat_cost_on_player<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.permanents_with_derived().any(|(slot, derived)| {
        derived.controller == player
            && derived.types.contains(vellum_card::Types::CREATURE)
            && combat_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero())
    })
}

/// [`attack_cost`] while a cost to attack `defending` is in force: the permanents that make
/// one of `in_force` for them, each counted once for each such rule it makes. A rule change
/// is numbered once for the game, so the permanents are counted, not the rules. With
/// `planeswalkers`, only the costs that attacking a planeswalker of `defending` has.
#[cold]
#[inline(never)]
fn attack_cost_of_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
    in_force: Rules,
    planeswalkers: bool,
) -> Result<ManaCost, Full> {
    cost_of_makers(s, t, in_force, |maker, controller, what| {
        // The card table accepts attack costs only for the controller of the ability.
        Ok(if controller != defending {
            ManaCost::NONE
        } else if let Governed::AttackCostWithPlaneswalkers(cost) = what {
            cost
        } else if let Governed::AttackCostWithPlaneswalkersBy(&amount) = what {
            counted_cost::generic_of(s, t, maker, amount)?
        } else if let Governed::WalkerAttackTax(cost) = what
            && planeswalkers
        {
            ManaCost::generic(cost)
        } else if let Governed::AttackCost(cost) = what
            && !planeswalkers
        {
            cost
        } else {
            ManaCost::NONE
        })
    })
}

/// The sum, over each permanent that makes one of `in_force` now, of what `cost` says that rule
/// change adds for the permanent's controller.
fn cost_of_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    in_force: Rules,
    cost: impl Fn(L::Slot, Seat, Governed) -> Result<ManaCost, Full>,
) -> Result<ManaCost, Full> {
    let lost = s.any_abilities_lost();
    let mut total = ManaCost::NONE;
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(in_force).iter() {
            let cost = cost(maker, d.controller, t.rule(id).what)?;
            if cost.is_zero() {
                continue;
            }
            if (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
            {
                total = add_checked(total, cost)?;
            }
        }
    }
    Ok(total)
}

/// Whether a static ability of some permanent says the creature in `slot` can't attack, as
/// "Creatures you control can't attack." says ([`RuleKind::CreaturesCantAttack`], see
/// [CR 508.1c]): "The active player checks each creature they control to see whether it's
/// affected by any restrictions". The filter is read for the controller of the permanent with
/// the ability, through the words of its text. One test while no card of the game says it.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[inline]
pub(crate) fn forbidden_by_a_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CreaturesCantAttack);
    let by_group = !of_kind.is_empty()
        && (groups::includes(s, t, slot, RuleKind::CreaturesCantAttack)
            || forbidden_in_this_phase(s, t, slot, of_kind));
    by_group || forbidden_for_controller(s, t, slot, |controller| s.rules_for(controller))
}

/// Whether a player rule ([`RuleKind::PlayerCantAttack`]) among those that `rules` gives for the
/// controller of `slot` keeps it from attacking (see [CR 508.1c]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[inline]
fn forbidden_for_controller<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    rules: impl Fn(crate::ids::Seat) -> Rules,
) -> bool {
    let of_kind = t.rules_of(RuleKind::PlayerCantAttack);
    if of_kind.is_empty() {
        return false;
    }
    let controller = s.controller(slot);
    rules(controller).common(of_kind).iter().any(|id| {
        let Governed::Attack(vellum_card::Objects::All { filter, .. }) = t.rule(id).what else {
            return false;
        };
        filter.matches(s, t, slot, controller, &vellum_card::Words::NONE)
    })
}

/// Whether a restriction that came with this combat phase says the creature in `slot` can't
/// attack, as "Only land creatures can attack during that combat phase." says of the creatures
/// that aren't lands (see CR 508.1c). The filter is read for the player whose spell or ability
/// added the phase.
fn forbidden_in_this_phase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> bool {
    s.phase_rules().any(|(you, id)| {
        let Governed::Attack(vellum_card::Objects::All { filter, .. }) = t.rule(id).what else {
            return false;
        };
        of_kind.contains(id) && filter.matches(s, t, slot, you, &vellum_card::Words::NONE)
    })
}

/// Whom the rule changes of [`RuleKind::CantAttackYou`] keep the creature in `slot` from
/// attacking (see [CR 508.1c]).
pub(crate) struct Barring {
    /// The controllers of the permanents that say it can't attack them or their planeswalkers, and
    /// its owner, if it says that it can't attack them or theirs.
    pub(crate) with_planeswalkers: crate::PlayerSet,
    /// Those of them whose permanents say it can't attack any permanent they control.
    pub(crate) with_permanents: crate::PlayerSet,
    /// Its owner, if it says that it can't attack its owner, and the players it attacked this turn,
    /// if it says that it can't attack them again.
    pub(crate) alone: crate::PlayerSet,
}

/// The players the creature in `slot` can't attack ([`Barring`]): those whose permanents' static
/// abilities make one of `of_kind`, not empty, whose condition holds, and which is about the
/// creature: its filter, read for that controller, accepts the creature, or it is about the creature
/// the permanent is attached to. Also the creature's owner, if an ability of its own says so.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(crate) fn players_barring<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> Barring {
    let lost = s.any_abilities_lost();
    let mut with_planeswalkers = crate::PlayerSet::default();
    let mut with_permanents = crate::PlayerSet::default();
    let mut alone = crate::PlayerSet::default();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(of_kind).iter() {
            let holds = || {
                (!lost || maker_of(s, t, maker, id).is_some())
                    && own_condition_holds(s, t, maker, id)
            };
            let what = t.rule(id).what;
            if let Governed::AttackYouOrYourPlaneswalkers(Objects::All { filter, .. }) = what {
                if holds() && filter.matches(s, t, slot, d.controller, &s.words_of(maker)) {
                    with_planeswalkers.insert(d.controller);
                }
            } else if let Governed::AttackYouOrYourPlaneswalkers(Objects::AttachedTo) = what {
                // "Enchanted creature can't attack you or planeswalkers you control": "you" is
                // whoever controls the Aura now (see [CR 109.5]).
                if s.object(maker).attached_to() == Some(slot) && holds() {
                    with_planeswalkers.insert(d.controller);
                }
            } else if let Governed::AttackYouOrYourPermanents(Objects::All { filter, .. }) = what {
                if holds() && filter.matches(s, t, slot, d.controller, &s.words_of(maker)) {
                    with_planeswalkers.insert(d.controller);
                    with_permanents.insert(d.controller);
                }
            } else if let Governed::AttackYou(Objects::All { filter, .. }) = what {
                if holds() && filter.matches(s, t, slot, d.controller, &s.words_of(maker)) {
                    alone.insert(d.controller);
                }
            } else if let Governed::AttackItsOwner(Objects::This) = what {
                if maker == slot
                    && holds()
                    && let Some(owner) = s.object(slot).owner()
                {
                    alone.insert(owner);
                }
            } else if let Governed::AttackItsOwnerOrPlaneswalkers(Objects::This) = what {
                if maker == slot
                    && holds()
                    && let Some(owner) = s.object(slot).owner()
                {
                    with_planeswalkers.insert(owner);
                }
            } else if matches!(what, Governed::CannotRepeatDefender) {
                // See CR 508.6: the players it was declared attacking this turn, of whom a
                // planeswalker's controller is none.
                if maker == slot && holds() {
                    alone = alone.union(s.players_attacked(slot));
                }
            } else if let Governed::AttackNearest(_) = what {
                // `combat::direction` reads it for the creature's controller.
            } else {
                unreachable!("a rule change of the kind that keeps creatures from attacking you");
            }
        }
    }
    Barring {
        with_planeswalkers,
        with_permanents,
        alone,
    }
}
