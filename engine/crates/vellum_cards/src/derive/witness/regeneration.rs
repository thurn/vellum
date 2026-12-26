//! The witnesses for a destroy effect's "can't be regenerated", and the positions that use a
//! regeneration shield after an ability makes one.

use std::cell::RefCell;

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, CostPart, Filter, Modification, Node, Seat, Subject, Subtype,
    TriggerEvent, Zone,
};
use vellum_engine::TurnStep;
use vellum_engine::card::{CardDef, Condition, Effect, FaceIx, Objects};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::partners::{candidate, matches, printed};
use crate::derive::position::{Place, TURN, start, with_filter_partners};
use crate::derive::recipe::{Opening, source_name};
use crate::{CARDS, names, props};

/// `Effect::Destroy`'s `regeneration`: regeneration shields from Death Ward on permanents a
/// destroy effect may take, so that "can't be regenerated" changes what it destroys. With
/// `Regeneration::Allowed` a shield applies and the permanent stays; with `Forbidden` it is
/// destroyed ([CR 701.19c]): "they cause regeneration shields to not be applied."
///
/// A destroy effect's filter decides which of them it can take, so the shields go where the
/// common filters reach: player 0's Dryad Arbor, a creature that is also a land; and two of
/// player 1's, Ornithopter, a colorless artifact creature with flying and mana value 0, and
/// Juggernaut, an artifact creature with power 5. A shield on player 0's creature alone never
/// meets "target creature an opponent controls", "target creature with flying", "target
/// creature with power 4 or greater" or "target artifact".
///
/// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
pub(super) const REGENERATION_SHIELDS: Witness = Witness {
    words: "with regeneration shields",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::DRYAD_ARBOR),
    ],
    theirs: &[
        Permanent::new(names::ORNITHOPTER),
        Permanent::new(names::JUGGERNAUT),
    ],
    hand: &[
        props::REGENERATION.card,
        props::REGENERATION.card,
        props::REGENERATION.card,
    ],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(props::REGENERATION.card),
        ME.targets(names::DRYAD_ARBOR),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::ORNITHOPTER),
        Resolve,
        ME.casts(props::REGENERATION.card),
        ME.targets(names::JUGGERNAUT),
        Resolve,
    ],
};

/// Four Plains, Ornithopter and Day of Judgment for player 0, who casts it once a regeneration ability of the
/// card has resolved. A shield on a permanent leaves nothing in the snapshot until it is used:
/// "The next time [it] would be destroyed this turn, instead remove all damage marked on it and
/// tap it" ([CR 701.19a]). Destroying every creature uses the shield, so the creature it
/// protects stays, tapped, while every other creature dies. A definition that shields another
/// object (`Objects::AttachedTo` for `Objects::This`, the source for a target) ends with a
/// different creature on the battlefield. Ornithopter, an artifact creature, is a target that
/// both "target artifact" and "target creature" can take and Day of Judgment destroys.
///
/// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
pub(super) const DESTROY_ALL_CREATURES: Witness = Witness {
    words: "then destroy all creatures",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::ORNITHOPTER),
    ],
    theirs: &[],
    hand: &[names::DAY_OF_JUDGMENT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The permanents of [`REGENERATION_SHIELDS`] with their controllers.
fn shielded() -> impl Iterator<Item = (Seat, Permanent)> {
    let mine = REGENERATION_SHIELDS.mine.iter().map(|&p| (P0, p));
    mine.chain(REGENERATION_SHIELDS.theirs.iter().map(|&p| (P1, p)))
        .filter(|(_, p)| p.card != names::PLAINS)
}

/// The filter of each object a destroy instruction of `def` may take, its target's or its
/// group's, and whether the ability's cost has its controller choose a permanent ("Sacrifice a
/// Goblin"), which only the positions with filter partners supply.
fn destroyed_filters(def: &CardDef) -> Vec<(Filter, bool)> {
    let found = RefCell::new(Vec::new());
    let abilities = def
        .faces
        .iter()
        .flat_map(|f| f.abilities.iter().chain(f.grants));
    for ability in abilities {
        let chooses = (ability.cost().parts().iter()).any(|p| matches!(p, CostPart::Chosen(..)));
        for (effect, targets) in crate::derive::instructions(ability) {
            effect.any(&|e| {
                let filter = match e {
                    Effect::Destroy {
                        objects: Objects::Target(spec),
                        ..
                    } => targets.get(spec.index()).map(|t| t.filter),
                    // A spell can target any permanent but check its color at resolution.
                    Effect::If {
                        condition: Condition::Is(Objects::Target(spec), filter),
                        then:
                            Effect::Destroy {
                                objects: Objects::Target(destroyed),
                                ..
                            },
                        ..
                    } if spec == destroyed && targets[spec.index()].filter == Filter::Any => {
                        Some(*filter)
                    }
                    Effect::Destroy {
                        objects: Objects::All { filter, .. },
                        ..
                    } => Some(*filter),
                    _ => None,
                };
                let mut found = found.borrow_mut();
                if let Some(filter) = filter.filter(|&f| !found.contains(&(f, chooses))) {
                    found.push((filter, chooses));
                }
                false
            });
        }
    }
    found.into_inner()
}

/// For each object a destroy instruction of `def` may take that no permanent of
/// [`REGENERATION_SHIELDS`] is, as an Equipment, an enchantment, a land or a tapped creature: a
/// permanent the filter accepts, which player 0 shields with Reknit, "Regenerate target
/// permanent". Then "can't be regenerated" changes whether its actual target or group member
/// stays, in either direction: a mutant that forbids regeneration destroys it, and one that
/// allows it keeps it. An ability whose cost chooses a permanent gets one even where those
/// permanents are, since its witness position lacks what pays that cost.
pub(super) fn target_shields(def: &'static CardDef) -> Vec<&'static Witness> {
    let destroyed = destroyed_filters(def);
    if destroyed.is_empty() {
        return Vec::new();
    }
    let accepts = |filter: Filter, seat: Seat, permanent: Permanent| {
        CARDS.get(permanent.card).is_some_and(|card| {
            let face = card.face(FaceIx::FRONT);
            matches(filter, seat, &|part| {
                printed(part, permanent, face, Zone::Battlefield)
            }) == Some(true)
        })
    };
    let present: Vec<&str> = (Place::of(def).into_iter())
        .flat_map(|place| {
            let base = start(def, place, None);
            let partners = with_filter_partners(def, place, &base).unwrap_or(base);
            (partners.setup.players.into_iter())
                .flat_map(|player| player.permanents.iter().map(|p| p.card))
                .collect::<Vec<_>>()
        })
        .chain(SHIELD_MANA.iter().map(|p| p.card))
        .collect();
    let mut out = Vec::new();
    for (filter, chooses) in destroyed {
        if !chooses && shielded().any(|(seat, p)| accepts(filter, seat, p)) {
            continue;
        }
        if super::requires_aura(filter)
            && def.name != names::HOLY_STRENGTH
            && def.name != names::REKNIT
        {
            out.push(&SHIELDED_AURA);
            continue;
        }
        // Reknit and the destroy effect can only name a permanent no other permanent shares a
        // name with, such as a basic land paying for spells.
        let used =
            |name: &str| name == def.name || name == names::REKNIT || present.contains(&name);
        // Prefer shielding the noncreature artifact already on the battlefield.
        // Another artifact can introduce an ability that changes the opening.
        let artifact = Permanent::new(props::ARTIFACT.card);
        let (seat, permanent, added) = if def.name != artifact.card && accepts(filter, P1, artifact)
        {
            (P1, artifact, &[][..])
        } else if let Some((seat, permanent)) = candidate(def, filter, &used) {
            (seat, permanent, leak(vec![permanent]))
        } else {
            continue;
        };
        let (mine, theirs): (&'static [Permanent], &'static [Permanent]) = if seat == P0 {
            (leak([SHIELD_MANA, added].concat()), &[])
        } else {
            (SHIELD_MANA, added)
        };
        let prelude = Vec::leak(vec![
            ME.casts(names::REKNIT),
            ME.targets(permanent.card),
            Resolve,
        ]);
        out.push(&*Box::leak(Box::new(Witness {
            // The permanent is chosen from every card there is, so a new card can change it.
            // Naming it would rename the scenario.
            words: "with a regeneration shield on a filter partner",
            mine,
            theirs,
            hand: &[names::REKNIT],
            theirs_graveyard: &[],
            mine_graveyard: &[],
            mine_library: &[],
            prelude,
        })));
    }
    out
}

/// What pays for Reknit, {1}{G/W}.
const SHIELD_MANA: &[Permanent] = &[Permanent::new(names::FOREST), Permanent::new(names::FOREST)];

/// An Aura cast onto a creature and shielded with Reknit, for abilities that destroy an Aura.
const SHIELDED_AURA: Witness = Witness {
    words: "with a regeneration shield on an attached Aura",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::FOREST),
        Permanent::new(names::FOREST),
        Permanent::new(props::THIEF.card),
    ],
    theirs: &[],
    hand: &[names::HOLY_STRENGTH, names::REKNIT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[
        ME.casts(names::HOLY_STRENGTH),
        ME.targets(props::THIEF.card),
        Resolve,
        ME.casts(names::REKNIT),
        ME.targets(names::HOLY_STRENGTH),
        Resolve,
    ],
};

/// Shield a matching permanent with Reknit and then destroy `def` when `def` has a `Dies`
/// trigger that destroys a permanent, so `Regeneration::Allowed` vs `Forbidden` is observed.
pub(super) fn dies_destroy_shield_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::REKNIT || def.name == names::GET_LOST {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for ability in def.face(ix).abilities {
            let is_dies = ability.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            });
            if !is_dies {
                continue;
            }
            for (effect, targets) in crate::derive::instructions(ability) {
                let filter = std::cell::Cell::new(None);
                effect.any(&|e| {
                    let found = match e {
                        Effect::Destroy {
                            objects: Objects::Target(spec),
                            ..
                        } => targets.get(spec.index()).map(|t| t.filter),
                        Effect::Destroy {
                            objects: Objects::All { filter, .. },
                            ..
                        } => Some(*filter),
                        _ => None,
                    };
                    if found.is_some() {
                        filter.set(found);
                    }
                    found.is_some()
                });
                let Some(filter) = filter.get() else {
                    continue;
                };
                let used = |name: &str| {
                    name == def.name
                        || name == names::REKNIT
                        || name == names::GET_LOST
                        || name == props::ARTIFACT.card
                        || name == props::VANILLA.card
                        || name == props::FLIER.card
                        || name == props::THIEF.card
                };
                let Some((seat, permanent)) = candidate(def, filter, &used) else {
                    continue;
                };
                // Only a token that this card makes is sure to be known in the game.
                if permanent.token && !def.tokens.iter().any(|t| t.name == permanent.card) {
                    continue;
                }
                let mut opening = Opening::new(
                    def,
                    place,
                    "shield target with Reknit then die to trigger destroy",
                );
                opening.permanent(P0, names::FOREST);
                opening.permanent(P0, names::FOREST);
                opening.permanent(P0, names::PLAINS);
                opening.permanent(P0, names::PLAINS);
                let setup = &mut opening.start.setup.players[seat.index()];
                setup.permanents = Vec::leak([setup.permanents, &[permanent]].concat());
                if !permanent.token {
                    opening.admit(def, permanent.card);
                }
                opening.cast(def, P0, names::REKNIT);
                opening.aim(P0, permanent.card);
                opening.cast(def, P0, names::GET_LOST);
                opening.aim(P0, source);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
    }
    equipment_attack_destroy_shield_openings(def, out);
    combat_destroy_shield_openings(def, out);
    destroy_and_shrink_shield_openings(def, out);
}

fn destroy_target_filter(ability: &Ability) -> Option<Filter> {
    for (effect, targets) in crate::derive::instructions(ability) {
        let filter = std::cell::Cell::new(None);
        effect.any(&|e| {
            let found = match e {
                Effect::Destroy {
                    objects: Objects::Target(spec),
                    ..
                } => targets.get(spec.index()).map(|t| t.filter),
                Effect::Destroy {
                    objects: Objects::All { filter, .. },
                    ..
                } => Some(*filter),
                _ => None,
            };
            if found.is_some() {
                filter.set(found);
            }
            found.is_some()
        });
        if let Some(f) = filter.get() {
            return Some(f);
        }
    }
    None
}

/// Shield a permanent with Reknit, equip an Equipment whose equipped-creature attack trigger
/// destroys a permanent (such as Argentum Armor or Ultima Weapon), and attack so
/// `Regeneration::Allowed` vs `Forbidden` is observed.
fn equipment_attack_destroy_shield_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::REKNIT || def.name == names::ORNITHOPTER {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face
            .subtypes
            .read(&Words::NONE)
            .contains(Subtype::Equipment)
        {
            continue;
        }
        let Some(equip_ix) = face.abilities.iter().position(|a| {
            a.kind() == AbilityKind::Activated
                && a.data_effects()
                    .any(|e| e.any(&|i| matches!(i, Effect::Attach { .. })))
        }) else {
            continue;
        };
        let Ok(equip_ix) = u8::try_from(equip_ix) else {
            continue;
        };
        let Some(filter) = face.abilities.iter().find_map(|a| {
            let matches_trigger = a.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::AttachedTo)
                    && matches!(t.event, TriggerEvent::Attacks)
            });
            matches_trigger.then(|| destroy_target_filter(a)).flatten()
        }) else {
            continue;
        };
        let used = |n: &str| {
            n == def.name
                || n == names::REKNIT
                || n == props::GREEN_CREATURE.card
                || n == props::VANILLA.card
                || n == props::FLIER.card
                || n == props::THIEF.card
                || n == props::ARTIFACT.card
        };
        let ornithopter = Permanent::new(names::ORNITHOPTER);
        let target = if CARDS.get(ornithopter.card).is_some_and(|card| {
            matches(filter, P1, &|part| {
                printed(
                    part,
                    ornithopter,
                    card.face(FaceIx::FRONT),
                    Zone::Battlefield,
                )
            }) == Some(true)
        }) {
            names::ORNITHOPTER
        } else if let Some((_, p)) = candidate(def, filter, &used) {
            p.card
        } else {
            names::ORNITHOPTER
        };
        let source = source_name(def, place);
        let mut opening = Opening::new(
            def,
            place,
            "shield target with Reknit then equip and attack to trigger destroy",
        );
        opening.permanent(P0, names::FOREST);
        opening.permanent(P0, names::FOREST);
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.admit(def, props::GREEN_CREATURE.card);
        opening.permanent(P1, target);
        opening.admit(def, target);
        opening.cast(def, P0, names::REKNIT);
        opening.aim(P0, target);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(P0, source, equip_ix)));
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening
            .stimuli
            .push(Stimulus::PassUntil(TURN, TurnStep::EndOfCombat));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Shield an attacking or blocking creature with Death Ward before casting or activating a
/// combat-only destroy effect (such as Immolating Glare, Divine Verdict or Vanquish), so
/// `Regeneration::Allowed` vs `Forbidden` is observed.
fn combat_destroy_shield_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    const VANILLA_PERMANENT: &[Permanent] = &[Permanent::new(props::VANILLA.card)];
    if def.name == props::REGENERATION.card || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let combat_role = |filter: Filter| {
        let (mut attacking, mut blocking) = (false, false);
        filter.walk(&mut |node| match node {
            Node::Filter(Filter::Attacking) => attacking = true,
            Node::Filter(Filter::Blocking | Filter::InCombatWith(..)) => blocking = true,
            _ => {}
        });
        (attacking, blocking)
    };
    let mut emit = |place: Place, label: String, action: Action, filter: Filter| {
        let (attacking, blocking) = combat_role(filter);
        if !attacking && !blocking {
            return;
        }
        if attacking {
            let mut opening =
                Opening::new(def, place, format!("{label} against shielded attacker"));
            opening.permanent(P0, names::PLAINS);
            opening.permanent(P0, props::VANILLA.card);
            opening.admit(def, props::VANILLA.card);
            opening.cast(def, P0, props::REGENERATION.card);
            opening.aim(P0, props::VANILLA.card);
            opening
                .stimuli
                .push(Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers));
            opening.stimuli.push(Stimulus::Try(action));
            opening.aim(P0, props::VANILLA.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        } else if blocking {
            let mut opening = Opening::new(def, place, format!("{label} against shielded blocker"));
            opening.permanent(P0, names::PLAINS);
            opening.hand(P0, props::REGENERATION.card);
            opening.admit(def, props::REGENERATION.card);
            opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
            opening.admit(def, names::INDOMITABLE_ANCIENTS);
            opening.start.setup.players[P1.index()].permanents = VANILLA_PERMANENT;
            opening.admit(def, props::VANILLA.card);
            opening.stimuli.extend([
                Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(Action::cast(P0, props::REGENERATION.card)),
            ]);
            opening.aim(P0, props::VANILLA.card);
            opening.stimuli.push(Stimulus::Try(action));
            opening.aim(P0, props::VANILLA.card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    };
    if let Some(spell) = def.front().spell_ability()
        && let Some(filter) = destroy_target_filter(spell)
    {
        emit(
            Place::Hand,
            "cast".to_owned(),
            Action::cast(P0, def.name),
            filter,
        );
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let Some(filter) = destroy_target_filter(ability) else {
                continue;
            };
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            emit(
                place,
                format!("activate {index}"),
                Action::activate(P0, source, index),
                filter,
            );
        }
    }
}

/// For a spell that both destroys a creature and shrinks toughness (such as Blight Grenade),
/// shield a 2/10 (`INDOMITABLE_ANCIENTS`) so the regenerated creature survives the follow-up
/// toughness reduction.
fn destroy_and_shrink_shield_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::REKNIT || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let Some(spell) = def.front().spell_ability() else {
        return;
    };
    let has_destroy = spell
        .data_effects()
        .any(|e| e.any(&|i| matches!(i, Effect::Destroy { .. })));
    let has_shrink = spell.data_effects().any(|e| {
        e.any(&|i| {
            matches!(i, Effect::Modify { modifications, .. }
                if modifications.iter().any(|m| matches!(m, Modification::ModifyPt(_, t) if *t < 0)))
        })
    });
    if !has_destroy || !has_shrink {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "shield large creature with Reknit before destroy and shrink",
    );
    opening.permanent(P0, names::FOREST);
    opening.permanent(P0, names::FOREST);
    opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
    opening.admit(def, names::INDOMITABLE_ANCIENTS);
    opening.cast(def, P0, names::REKNIT);
    opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

fn leak(permanents: Vec<Permanent>) -> &'static [Permanent] {
    Vec::leak(permanents)
}
