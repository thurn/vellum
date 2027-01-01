//! Late board-state openings appended after earlier positions so existing scenario numbering stays
//! intact. Covers untap targets and groups, aura/modal regeneration shields, stolen permanents,
//! extra turns, and distinct multi-target assignments.

use std::cell::Cell;

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, ControlSpan, Effect, FaceIx, Filter, ModeCount, Node,
    Objects, Players, Subject, Subtype, TargetKind, TriggerEvent, TurnEffect, Types, Words,
};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};
use vellum_scenario_types::ME;

use super::has_effect;
use super::sequences::{add_mana_lands, find_safe_permanent};
use crate::derive::play::{Stimulus, direct_action};
use crate::derive::position::apart::opponents_artifact_apart;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, matches};
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    untap_openings(def, out);
    aura_regenerate_openings(def, out);
    modal_regenerate_openings(def, out);
    stolen_permanent_openings(def, out);
    extra_turn_openings(def, out);
    multi_target_distinct_openings(def, out);
    extra_turn_after_control_openings(def, out);
}

pub(super) fn ensure_tapped(opening: &mut Opening, player: vellum_card::Seat, card: &'static str) {
    let setup = &mut opening.start.setup.players[player.index()];
    let mut board = setup.permanents.to_vec();
    if let Some(existing) = board.iter_mut().find(|p| p.card == card) {
        existing.tapped = true;
    } else {
        let mut perm = Permanent::new(card);
        perm.tapped = true;
        board.push(perm);
    }
    setup.permanents = Vec::leak(board);
}

fn ensure_permanent(opening: &mut Opening, player: vellum_card::Seat, card: &'static str) {
    let setup = &mut opening.start.setup.players[player.index()];
    if !setup.permanents.iter().any(|p| p.card == card) {
        opening.permanent(player, card);
    }
}

/// The objects the first untap instruction of `ability` untaps.
fn untapped_by(ability: &Ability) -> Option<Objects> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let objects = Cell::new(None);
    effect.any(&|e| {
        if let Effect::Untap(untapped) = *e {
            objects.set(Some(untapped));
        }
        objects.get().is_some()
    });
    objects.get()
}

/// Put a tapped creature and a tapped noncreature permanent on player 0's battlefield before
/// running an `Effect::Untap` ability so untapping changes tapped state and distinguishes types.
fn untap_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some(objects) = untapped_by(ability) else {
            continue;
        };
        let (place, action) = if let Some(pair) = direct_action(def, i) {
            pair
        } else if ability
            .trigger()
            .is_some_and(|t| t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This))
        {
            (Place::Hand, Action::cast(P0, def.name))
        } else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            place,
            "untap with tapped creature and noncreature permanents",
        );
        let tapped_creature = props::GREEN_CREATURE.card;
        ensure_tapped(&mut opening, P0, tapped_creature);
        ensure_tapped(&mut opening, P0, props::ARTIFACT.card);
        // Include tapped Forest and Island when the untap object filter mentions a land subtype.
        let mut land_subtype = false;
        if let Objects::All { filter, .. } = objects {
            filter.walk(&mut |node| {
                if let Node::Filter(Filter::SubtypeWord(word)) = node
                    && matches!(
                        word.read(&Words::NONE),
                        Subtype::Forest
                            | Subtype::Island
                            | Subtype::Plains
                            | Subtype::Swamp
                            | Subtype::Mountain
                    )
                {
                    land_subtype = true;
                }
            });
        }
        if land_subtype {
            ensure_tapped(&mut opening, P0, names::DRYAD_ARBOR);
            opening.admit(def, names::DRYAD_ARBOR);
            ensure_tapped(&mut opening, P0, names::FOREST);
            ensure_tapped(&mut opening, P0, names::ISLAND);
        }
        // If another step in the same sequence modifies a subtype group (e.g. Samurai creatures),
        // include a tapped creature of that subtype so both steps have distinct observable effects.
        let modify_filter = Cell::new(None);
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|e| {
                if let Effect::Modify {
                    objects:
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter,
                        },
                    ..
                } = *e
                {
                    let mut has_subtype = false;
                    filter.walk(&mut |node| {
                        if matches!(node, Node::Filter(Filter::SubtypeWord(_))) {
                            has_subtype = true;
                        }
                    });
                    if has_subtype {
                        modify_filter.set(Some(filter));
                        return true;
                    }
                }
                false
            });
        }
        if let Some(filter) = modify_filter.get()
            && let Some(sub_card) =
                find_safe_permanent(def, |c| matches(filter, c, P0, Zone::Battlefield))
        {
            ensure_tapped(&mut opening, P0, sub_card);
            opening.admit(def, sub_card);
        }
        opening.start = opponents_artifact_apart(def, ability, &opening.start);
        opening.stimuli.push(Stimulus::Try(action));
        if let [target] = ability.targets()
            && target.kind == TargetKind::Permanent
            && CARDS
                .get(tapped_creature)
                .is_some_and(|c| matches(target.filter, c, P0, Zone::Battlefield))
        {
            opening.aim(P0, tapped_creature);
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Follow an Aura's or granted ability's `Effect::Regenerate` with Day of Judgment so the
/// regeneration shield is actually consumed.
fn aura_regenerate_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let face = def.front();
    let is_aura = face.subtypes.read(&Words::NONE).contains(Subtype::Aura);
    if is_aura {
        let wearer = props::GREEN_CREATURE.card;
        for (granted, abilities) in [(false, face.abilities), (true, face.grants)] {
            for (i, ability) in abilities.iter().enumerate() {
                if ability.kind() != AbilityKind::Activated
                    || !ability.zones().contains(Zone::Battlefield)
                    || !has_effect(ability, &|e| matches!(e, Effect::Regenerate(_)))
                {
                    continue;
                }
                let index = u8::try_from(i).expect("a face has fewer than 256 abilities");
                let action = if granted {
                    Action::activate_granted(P0, wearer, index)
                } else {
                    Action::activate(P0, def.name, index)
                };
                let mut opening = Opening::new(
                    def,
                    Place::Hand,
                    format!("regenerate enchanted creature via ability {i} then sweep"),
                );
                ensure_permanent(&mut opening, P0, wearer);
                add_mana_lands(&mut opening, P0, ability.cost().mana);
                for _ in 0..4 {
                    opening.permanent(P0, names::PLAINS);
                }
                opening.cast(def, P0, def.name);
                opening.aim(P0, wearer);
                opening.stimuli.push(Stimulus::Try(action));
                opening.cast(def, P0, names::DAY_OF_JUDGMENT);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
    } else {
        for (i, ability) in face.grants.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated
                || !ability.zones().contains(Zone::Battlefield)
                || !has_effect(ability, &|e| matches!(e, Effect::Regenerate(_)))
            {
                continue;
            }
            let index = u8::try_from(i).expect("a face has fewer than 256 abilities");
            let mut opening = Opening::new(
                def,
                Place::Battlefield(FaceIx::FRONT),
                format!("activate granted regenerate ability {i} then sweep"),
            );
            add_mana_lands(&mut opening, P0, ability.cost().mana);
            for _ in 0..4 {
                opening.permanent(P0, names::PLAINS);
            }
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate_granted(P0, def.name, index)));
            opening.cast(def, P0, names::DAY_OF_JUDGMENT);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Follow a modal spell's `Effect::Regenerate` mode with Day of Judgment so the shield is used.
fn modal_regenerate_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if let Some(modal) = def.front().spell_ability().and_then(Ability::modes) {
        for (index, mode) in modal.modes.iter().enumerate() {
            if !mode
                .effect
                .any(&|e| matches!(e, Effect::Regenerate(Objects::Target(_))))
            {
                continue;
            }
            let Some(target) = mode.targets.first() else {
                continue;
            };
            let Some(creature) = find_safe_permanent(def, |c| {
                c.front().types.contains(Types::CREATURE)
                    && matches(target.filter, c, P0, Zone::Battlefield)
            }) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                Place::Hand,
                format!("regenerate via mode {index} then sweep"),
            );
            opening.permanent(P0, creature);
            opening.admit(def, creature);
            for _ in 0..4 {
                opening.permanent(P0, names::PLAINS);
            }
            opening.stimuli.push(Stimulus::Try(ME.casts(def.name)));
            if modal.choose == ModeCount::ONE {
                opening.stimuli.push(Stimulus::Aim(
                    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 }),
                ));
            }
            opening.aim(P0, creature);
            opening.cast(def, P0, names::DAY_OF_JUDGMENT);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Steal an opponent's permanent (Dryad Arbor for land targets, Flier for creature targets)
/// with Control Magic so its controller (player 0) and owner (player 1) differ.
fn stolen_permanent_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let Some(target) = ability
            .targets()
            .iter()
            .find(|t| t.kind == TargetKind::Permanent)
        else {
            continue;
        };
        let is_flicker = has_effect(ability, &|e| matches!(e, Effect::Exile(_)))
            && has_effect(ability, &|e| matches!(e, Effect::PutOntoBattlefield(_)));
        let mut uses_target_controller = false;
        ability.walk(&mut |node| {
            if matches!(
                node,
                Node::Players(Players::ControllerOf(Objects::Target(_)))
            ) {
                uses_target_controller = true;
            }
        });
        if !is_flicker && !uses_target_controller {
            continue;
        }
        let mut opening = Opening::new(def, place, "target a permanent stolen from the opponent");
        let mine = opening.start.setup.players[P0.index()].permanents;
        let theirs = opening.start.setup.players[P1.index()].permanents;
        // Both casts name the permanent. A second copy can leave that name ambiguous once
        // Control Magic takes the first one and the two have different controllers.
        let stolen = [names::DRYAD_ARBOR, props::FLIER.card]
            .into_iter()
            .find(|&name| {
                name != def.name
                    && !mine.iter().any(|p| p.card == name)
                    && theirs.iter().filter(|p| p.card == name).count() <= 1
                    && CARDS
                        .get(name)
                        .is_some_and(|c| matches(target.filter, c, P0, Zone::Battlefield))
            });
        let Some(stolen) = stolen else {
            continue;
        };
        if !theirs.iter().any(|p| p.card == stolen) {
            opening.permanent(P1, stolen);
        }
        opening.admit(def, stolen);
        for land in [names::ISLAND, names::ISLAND, names::PLAINS, names::PLAINS] {
            opening.permanent(P0, land);
        }
        opening.cast(def, P0, names::CONTROL_MAGIC);
        opening.aim(P0, stolen);
        opening.stimuli.push(Stimulus::Try(action));
        opening.aim(P0, stolen);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Advance into the extra turn so which player takes it is visible in the final snapshot.
fn extra_turn_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let takes_one = |e: &Effect| {
            matches!(
                e,
                Effect::Turn(TurnEffect::ExtraTurn(..))
                    | Effect::Keyword(vellum_card::KeywordEffect::ExtraTurn(_))
            )
        };
        if !has_effect(ability, &takes_one) {
            continue;
        }
        let mut opening = Opening::new(def, place, "advance into the extra turn");
        opening.stimuli.extend([
            Stimulus::Try(action),
            Stimulus::PassUntil(TURN + 1, TurnStep::PrecombatMain),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// Cast a card whose own cast trigger controls an opponent's next turn and gives them another, and
/// advance past the controlled turn, so that the final position shows whose turn follows it.
fn extra_turn_after_control_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let gives_one = |e: &Effect| {
        matches!(
            e,
            Effect::Turn(TurnEffect::ControlPlayer(_, ControlSpan::NextTurnThenExtra))
        )
    };
    let on_cast = def.front().abilities.iter().any(|ability| {
        ability.kind() == AbilityKind::Triggered
            && ability.zones().contains(Zone::Stack)
            && has_effect(ability, &gives_one)
    });
    if !on_cast {
        return;
    }
    let mut opening = Opening::new(def, Place::Hand, "advance past the controlled turn");
    add_mana_lands(&mut opening, P0, def.front().cost);
    opening.stimuli.extend([
        Stimulus::Try(Action::cast(P0, def.name)),
        Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Aim three or more permanent targets at distinct creatures so swapping target indices
/// produces a different final board state.
fn multi_target_distinct_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Some((place, action)) = direct_action(def, i) else {
            continue;
        };
        let targets = ability.targets();
        if targets.len() < 3 || !targets.iter().all(|t| t.kind == TargetKind::Permanent) {
            continue;
        }
        let bodies = [
            props::GREEN_CREATURE.card,
            props::VANILLA.card,
            props::FLIER.card,
        ];
        if !targets.iter().zip(bodies).all(|(t, name)| {
            CARDS
                .get(name)
                .is_some_and(|c| matches(t.filter, c, P0, Zone::Battlefield))
        }) {
            continue;
        }
        let mut opening = Opening::new(def, place, "aim three targets at distinct creatures");
        for body in bodies {
            ensure_permanent(&mut opening, P0, body);
        }
        opening.stimuli.push(Stimulus::Try(action));
        for body in bodies {
            opening.aim(P0, body);
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}
