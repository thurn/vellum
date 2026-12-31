//! Independent counts of combat requirements in force (see CR 508.1d and see CR 509.1c).
//!
//! Implements: none. Supplies inputs to the enumerating reference.

use crate::continuous::combat_rules::partners_needed;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::{AbilityKind, Governed, Objects, Players, Types, Words};
use vellum_kernel::effects::{Affects, Payload};

/// Counts each effect and static ability on a creature as a requirement, independently of the
/// search's rule set. Requirements to attack a particular player are scored by the destination
/// in [`super::goad_requirements`].
pub(super) fn creature_requirements<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: RuleKind,
) -> usize {
    requirements_among(s, t, slot, t.rules_of(kind), t.group_rules_of(kind))
}

/// [`creature_requirements`] of the rule changes `ids`, of which `groups` are about the creatures a
/// filter accepts.
pub(super) fn requirements_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ids: Rules,
    groups: Rules,
) -> usize {
    if ids.is_empty() {
        return 0;
    }
    let object = s.object_ref(slot);
    let effects = s
        .effects()
        .iter()
        .filter(|effect| {
            effect.affected.as_object() == Some(object)
                && !effect.duration.is_waiting()
                && matches!(
                    effect.payload,
                    Payload::Rule(id) | Payload::RuleBy(id, _) | Payload::RuleWith(id, _)
                        if ids.contains(id)
                            && !matches!(t.rule(id).what, Governed::AttacksPlayerIfAble(_))
                )
        })
        .count();
    let mut count = effects;
    for &maker in s.battlefield() {
        for (index, ability) in s.abilities(t, maker) {
            if ability.kind() != AbilityKind::Static {
                continue;
            }
            let Some(rule) = ability.rule() else {
                continue;
            };
            // One to attack some players counts only toward them ([`aimed_requirements`]).
            if !t.rule_id(rule).is_some_and(|id| ids.contains(id))
                || matches!(rule.what, Governed::AttacksPlayerIfAble(_))
            {
                continue;
            }
            let applies = if let Some(group) = rule.what.group() {
                (!group.other || maker != slot || s.multiplicity(slot) > 1)
                    && group.filter.matches_x(
                        s,
                        t,
                        slot,
                        s.controller(maker),
                        &s.words_of(maker),
                        crate::filter::names_as_x(s, t, maker, &group.filter),
                    )
            } else {
                match rule.what.about() {
                    Some(Objects::This) => maker == slot,
                    Some(Objects::AttachedTo) => s.object(maker).attached_to() == Some(slot),
                    _ => false,
                }
            };
            if applies && crate::interpret::static_condition_holds(s, t, maker, index, ability) {
                count += 1;
            }
        }
    }
    for you in s.seated().in_seat_order() {
        count += s
            .started_rules_each(you, groups)
            .filter(|&(id, by)| {
                t.rule(id)
                    .what
                    .started_group()
                    .is_some_and(|filter| filter.matches_x(s, t, slot, you, &Words::NONE, by))
            })
            .count();
    }
    count
}

/// Resolved requirements the attack obeys by going to this player (see CR 508.1d).
pub(super) fn aimed_requirements<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> usize {
    let object = s.object_ref(slot);
    let owner = s.object(slot).owner();
    let ids = t.rules_of(RuleKind::MustAttack);
    s.effects()
        .iter()
        .filter(|effect| {
            if effect.affected.as_object() != Some(object)
                || effect.duration.is_waiting()
            {
                return false;
            }
            let (Payload::Rule(id) | Payload::RuleBy(id, _) | Payload::RuleWith(id, _)) =
                effect.payload
            else {
                return false;
            };
            if !ids.contains(id) || !matches!(t.rule(id).what, Governed::AttacksPlayerIfAble(_)) {
                return false;
            }
            let players = t.rule(id).players;
            if matches!(
                players,
                Players::ThatPlayer | Players::You | Players::Chosen | Players::Target(_)
            ) {
                matches!(effect.payload, Payload::RuleBy(_, seat) if seat as usize == player.index())
            } else if players == Players::EachOpponent {
                owner.is_some_and(|you| s.opponents_of(you).contains(player))
            } else {
                players == Players::EachPlayer && owner.is_some() && s.players().contains(player)
            }
        })
        .count()
        + noted_requirements(s, t, slot, player)
}

/// The creature's own static requirements to attack a player its controller noted.
fn noted_requirements<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> usize {
    let controller = s.controller(slot);
    if !t.has_draft_notes(controller) {
        return 0;
    }
    (s.abilities(t, slot))
        .filter(|(_, ability)| {
            ability.rule().is_some_and(|rule| {
                matches!(rule.players, Players::NotedInDraft(card)
                    if t.draft_notes(controller, card).players & (1 << player.index()) != 0)
                    && matches!(rule.what, Governed::AttacksPlayerIfAble(_))
            })
        })
        .count()
}

/// How many other creatures must attack for the creature in `slot` to, or with `attacks` false block,
/// by the restriction that asks for the most (see CR 508.1c and see CR 509.1b).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other rule change asks for company"
)]
pub(super) fn others_needed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attacks: bool,
) -> usize {
    let mut most = 0;
    for id in crate::continuous::combat_rules::combat_rules_on(s, t, slot).iter() {
        let (says, others) = match t.rule(id).what {
            Governed::Alone { attack, block, .. } | Governed::UnlessAlso { attack, block, .. } => {
                (if attacks { attack } else { block }, 1)
            }
            Governed::UnlessOthers {
                attack,
                block,
                others,
                ..
            } => (if attacks { attack } else { block }, usize::from(others)),
            _ => (false, 0),
        };
        if says {
            most = most.max(others);
        }
    }
    most
}

/// For each creature that the one at `at` in `creatures` can't attack without, or with `attacks` false
/// block without (see CR 508.1c and see CR 509.1b), those of the others that are one, a bit for each.
/// Tokens of a stack are listed one by one.
pub(super) fn partners_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creatures: &[L::Slot],
    at: usize,
    attacks: bool,
) -> Vec<usize> {
    (partners_needed(s, t, creatures[at], attacks).iter())
        .map(|partner| {
            (creatures.iter().enumerate())
                .filter(|&(other, &slot)| other != at && partner.is(s, t, slot))
                .fold(0, |mask, (other, _)| mask | 1 << other)
        })
        .collect()
}

/// How many requirements the creature in `slot` has to attack that ask nothing until some creature
/// attacks: those of every creature its controller has, and its own.
pub(super) fn once_any_attacks<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
    if s.shares_turns() {
        // A teammate's attack asks nothing of them, so [`together`] has these.
        return 0;
    }
    all_attack_if_any_does(s, t)
        + creature_requirements(s, t, slot, RuleKind::AttacksIfOthersAttack)
}

/// How many effects ask the creatures of the controller of the one in `slot` to attack `player`, who
/// controlled the effect or is the other player it named, read of the effects themselves.
pub(super) fn of_controllers_effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
) -> u32 {
    let whose = s.controller(slot);
    let mut count = 0;
    for effect in s.effects() {
        let Payload::RuleBy(id, by) = effect.payload else {
            continue;
        };
        count += u32::from(
            matches!(
                t.rule(id).what,
                Governed::PlayersCreaturesAttackYouIfAble | Governed::AttackEachOther
            ) && effect.affected == Affects::Player(whose)
                && !effect.duration.is_waiting()
                && by as usize == player.index(),
        );
    }
    count
}

/// A requirement of some creatures that counts once one of others, or of themselves, attacks.
pub(super) struct Together<L: Layout> {
    pub(super) creatures: Vec<L::Slot>,
    pub(super) causes: Vec<L::Slot>,
}

/// For each ability that has some creatures all attack if one of them does, which of the active
/// player's creatures those are. Where teams share their turns, also each requirement that only one
/// player's creatures set off for that player's creatures.
pub(super) fn together<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<Together<L>> {
    let mut together = Vec::new();
    if s.shares_turns() {
        for player in s.active_players().in_seat_order() {
            of_each_player(s, t, player, &mut together);
        }
    }
    for &maker in s.battlefield() {
        for (index, ability) in s.abilities(t, maker) {
            let Some(rule) = ability.rule() else {
                continue;
            };
            let Governed::AllAttackIfAnyMatchingDoes(filter) = rule.what else {
                continue;
            };
            if ability.kind() == AbilityKind::Static
                && crate::interpret::static_condition_holds(s, t, maker, index, ability)
            {
                let (you, words) = (s.controller(maker), s.words_of(maker));
                let creatures: Vec<L::Slot> = (s.battlefield().iter().copied())
                    .filter(|&slot| {
                        s.is_active(s.controller(slot))
                            && s.derived(slot).types.contains(Types::CREATURE)
                            && filter.matches(s, t, slot, you, &words)
                    })
                    .collect();
                if !creatures.is_empty() {
                    together.push(Together {
                        causes: creatures.clone(),
                        creatures,
                    });
                }
            }
        }
    }
    together
}

/// Adds to `together` what an attack of one creature of `player` asks of that player's creatures: that
/// all of them attack, by an opponent's ability or its own, or that one that says so does.
fn of_each_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    together: &mut Vec<Together<L>>,
) {
    let theirs: Vec<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| {
            s.controller(slot) == player && s.derived(slot).types.contains(Types::CREATURE)
        })
        .collect();
    let mut add = |creatures: &[L::Slot], causes: &[L::Slot], times: usize| {
        for _ in 0..times {
            together.push(Together {
                creatures: creatures.to_vec(),
                causes: causes.to_vec(),
            });
        }
    };
    if theirs.is_empty() {
        return;
    }
    add(&theirs, &theirs, said_of_all(s, t, player));
    for &slot in &theirs {
        let own = creature_requirements(s, t, slot, RuleKind::AttacksIfOthersAttack);
        add(&[slot], &theirs, own);
        add(&theirs, &[slot], brings_the_others(s, t, slot));
    }
}

/// The attackers of `attackers`, by number, that the creature in `slot` must each block if able, once
/// for each ability that says so of creatures like it (see CR 509.1c).
pub(super) fn matching_blocks<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attackers: &[L::Slot],
) -> Vec<usize> {
    let mut blocks = Vec::new();
    for &maker in s.battlefield() {
        for (index, ability) in s.abilities(t, maker) {
            let Some(rule) = ability.rule() else {
                continue;
            };
            let Governed::MustBlockBy {
                attackers: about,
                blockers,
            } = rule.what
            else {
                continue;
            };
            let attacker = if about == Objects::This {
                Some(maker)
            } else {
                s.object(maker).attached_to()
            };
            let at = attackers.iter().position(|&other| Some(other) == attacker);
            if let Some(at) = at
                && ability.kind() == AbilityKind::Static
                && blockers.matches(s, t, slot, s.controller(maker), &s.words_of(maker))
                && crate::interpret::static_condition_holds(s, t, maker, index, ability)
            {
                blocks.push(at);
            }
        }
    }
    blocks
}

/// The attackers of `attackers`, by number, that the creature in `slot` must each block if able, once
/// for each resolved effect that says so of creatures like it (see CR 509.1c).
pub(super) fn matching_blocks_of_effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    attackers: &[L::Slot],
) -> Vec<usize> {
    let mut blocks = Vec::new();
    for effect in s.effects() {
        let Payload::RuleBy(id, by) = effect.payload else {
            continue;
        };
        let Governed::MustBlockBy { blockers, .. } = t.rule(id).what else {
            continue;
        };
        let at = (attackers.iter())
            .position(|&other| effect.affected.as_object() == Some(s.object_ref(other)));
        if let Some(at) = at
            && let Some(you) = s
                .players()
                .in_seat_order()
                .find(|you| you.index() == by as usize)
            && blockers.matches(s, t, slot, you, &Words::NONE)
        {
            blocks.push(at);
        }
    }
    blocks
}

/// How many abilities say that all of the active player's creatures attack if one does. None where
/// teams share their turns ([`together`]).
pub(super) fn all_attack_if_any_does<L: Layout>(s: &State<L>, t: &GameTable) -> usize {
    if s.shares_turns() {
        0
    } else {
        said_of_all(s, t, s.turn().active())
    }
}

/// How many abilities say that all of `player`'s creatures attack if one does.
fn said_of_all<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> usize {
    let mut count = 0;
    for &maker in s.battlefield() {
        for (index, ability) in s.abilities(t, maker) {
            let Some(rule) = ability.rule() else {
                continue;
            };
            count += usize::from(
                ability.kind() == AbilityKind::Static
                    && matches!(rule.what, Governed::AllAttackIfAnyDoes)
                    && rule.players == Players::EachOpponent
                    && s.are_opponents(s.controller(maker), player)
                    && crate::interpret::static_condition_holds(s, t, maker, index, ability),
            );
        }
    }
    count
}

/// Whether an ability of an opponent's permanent says that `player` must attack with at least one
/// creature.
pub(super) fn one_attacker_demanded<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&maker| {
        s.are_opponents(s.controller(maker), player)
            && s.abilities(t, maker).any(|(index, ability)| {
                ability.kind() == AbilityKind::Static
                    && ability.rule().is_some_and(|rule| {
                        matches!(rule.what, Governed::AtLeastOneAttacker)
                            && rule.players == Players::EachOpponent
                    })
                    && crate::interpret::static_condition_holds(s, t, maker, index, ability)
            })
    })
}

/// How many abilities of the creature in `slot` say that every creature of its controller attacks if
/// it does. None where teams share their turns ([`together`]).
pub(super) fn brings_every_creature<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> usize {
    if s.shares_turns() {
        0
    } else {
        brings_the_others(s, t, slot)
    }
}

fn brings_the_others<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> usize {
    (s.abilities(t, slot))
        .filter(|&(index, ability)| {
            ability.kind() == AbilityKind::Static
                && (ability.rule())
                    .is_some_and(|rule| matches!(rule.what, Governed::AllAttackIfThisDoes))
                && crate::interpret::static_condition_holds(s, t, slot, index, ability)
        })
        .count()
}
