//! Late openings for temporary modification durations across extra turns and cleanup,
//! exert expiry and temporary protection expiry.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, CardDef, Colors, Duration, Effect, FaceIx, Filter, Modification, Node,
    Objects, Players, Protection, Subject, TriggerEvent, Types,
};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use crate::derive::play::Stimulus;
use crate::derive::position::partners::{candidate, matches, printed};
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{CARDS, names, props};

const ZERO_POWER_ATTACKER: &[Permanent] = &[Permanent::new(names::AEGIS_AUTOMATON)];

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    blocking_duration_openings(def, out);
    exert_modify_openings(def, out);
    protection_duration_openings(def, out);
}

fn has_eot_modify(ability: &Ability) -> bool {
    ability.data_effects().any(|effect| {
        effect.any(&|e| {
            matches!(
                e,
                Effect::Modify {
                    duration: Duration::EndOfTurn,
                    ..
                }
            )
        })
    })
}

fn filter_has_blocking(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| {
        if matches!(
            node,
            Node::Filter(Filter::Blocking | Filter::InCombatWith(..))
        ) {
            found = true;
        }
    });
    found
}

fn ability_affects_blocking(ability: &Ability) -> bool {
    if ability
        .targets()
        .iter()
        .any(|t| filter_has_blocking(t.filter))
    {
        return true;
    }
    ability.data_effects().any(|effect| {
        effect.any(&|e| match *e {
            Effect::Modify {
                objects:
                    Objects::All { filter, .. }
                    | Objects::InZoneOf { filter, .. }
                    | Objects::Matching(_, filter),
                ..
            } => filter_has_blocking(filter),
            _ => false,
        })
    })
}

fn give_p1_time_warp(def: &'static CardDef, opening: &mut Opening) {
    for _ in 0..5 {
        opening.permanent(P1, names::ISLAND);
    }
    opening.hand(P1, names::TIME_WARP);
    opening.admit(def, names::TIME_WARP);
}

/// On player 1's turn, have player 1 cast Time Warp targeting themselves so the following
/// turn (`LAST_TURN + 1`) is still player 1's turn rather than player 0's next turn. An
/// `EndOfTurn` modification applied during `LAST_TURN` (from a `Blocks` trigger, an
/// opponent-turn activation on an own-end-step permanent, or a blocking-creature spell or
/// ability) expires at `LAST_TURN` cleanup while `UntilYourNextTurn` and `Indefinite` stay
/// active into `LAST_TURN + 1` upkeep.
fn blocking_duration_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::TIME_WARP || def.name == names::AEGIS_AUTOMATON {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        blocking_trigger_extra_turn(def, place, ix, out);
        own_end_step_extra_turn(def, place, ix, out);
        blocking_ability_extra_turn(def, place, ix, out);
    }
    blocking_spell_extra_turn(def, out);
}

fn blocking_trigger_extra_turn(
    def: &'static CardDef,
    place: Place,
    ix: FaceIx,
    out: &mut Vec<Opening>,
) {
    let face = def.face(ix);
    let blocks_eot = face.types.contains(Types::CREATURE)
        && face.abilities.iter().any(|a| {
            has_eot_modify(a)
                && a.trigger().is_some_and(|t| {
                    !t.delayed
                        && matches!(t.subject, Subject::This)
                        && matches!(
                            t.event,
                            TriggerEvent::Blocks { .. }
                                | TriggerEvent::BlocksOrBecomesBlocked { .. }
                        )
                })
        });
    if !blocks_eot {
        return;
    }
    let mut opening = Opening::new(
        def,
        place,
        "block on opponent's turn before opponent's extra turn",
    );
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    opening.start.setup.players[P1.index()].permanents = ZERO_POWER_ATTACKER;
    opening.admit(def, names::AEGIS_AUTOMATON);
    give_p1_time_warp(def, &mut opening);
    opening.stimuli.extend([
        Stimulus::Try(Action::cast(P1, names::TIME_WARP)),
        Stimulus::Aim(THEM.targets_player(THEM)),
        Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

fn own_end_step_extra_turn(
    def: &'static CardDef,
    place: Place,
    ix: FaceIx,
    out: &mut Vec<Opening>,
) {
    let face = def.face(ix);
    let source = source_name(def, place);
    let has_own_end_step = face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            !t.delayed
                && t.whose == Players::You
                && matches!(
                    t.event,
                    TriggerEvent::Step(TurnStep::End) | TriggerEvent::FirstStep(TurnStep::End)
                )
        })
    });
    if !has_own_end_step {
        return;
    }
    for (i, ability) in face.abilities.iter().enumerate() {
        if ability.kind() != AbilityKind::Activated || !has_eot_modify(ability) {
            continue;
        }
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            place,
            format!("activate {index} on opponent's turn before extra turn"),
        );
        opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
        give_p1_time_warp(def, &mut opening);
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P1, names::TIME_WARP)),
            Stimulus::Aim(THEM.targets_player(THEM)),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(Action::activate(P0, source, index)),
            Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

fn blocking_ability_extra_turn(
    def: &'static CardDef,
    place: Place,
    ix: FaceIx,
    out: &mut Vec<Opening>,
) {
    if def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let face = def.face(ix);
    let source = source_name(def, place);
    for (i, ability) in face.abilities.iter().enumerate() {
        if ability.kind() != AbilityKind::Activated
            || !has_eot_modify(ability)
            || !ability_affects_blocking(ability)
        {
            continue;
        }
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            place,
            format!("activate {index} on blocker before opponent's extra turn"),
        );
        opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
        opening.start.setup.players[P1.index()].permanents = ZERO_POWER_ATTACKER;
        opening.admit(def, names::AEGIS_AUTOMATON);
        opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        give_p1_time_warp(def, &mut opening);
        opening.stimuli.extend([
            Stimulus::Try(Action::cast(P1, names::TIME_WARP)),
            Stimulus::Aim(THEM.targets_player(THEM)),
            Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
            Stimulus::PassPriorityTo(P0),
            Stimulus::Try(Action::activate(P0, source, index)),
        ]);
        if !ability.targets().is_empty() {
            opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        }
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

fn blocking_spell_extra_turn(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let Some(spell) = def.front().spell_ability() else {
        return;
    };
    if !has_eot_modify(spell) || !ability_affects_blocking(spell) {
        return;
    }
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast on blocker before opponent's extra turn",
    );
    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
    opening.start.setup.players[P1.index()].permanents = ZERO_POWER_ATTACKER;
    opening.admit(def, names::AEGIS_AUTOMATON);
    opening.permanent(P0, names::INDOMITABLE_ANCIENTS);
    opening.admit(def, names::INDOMITABLE_ANCIENTS);
    give_p1_time_warp(def, &mut opening);
    opening.stimuli.extend([
        Stimulus::Try(Action::cast(P1, names::TIME_WARP)),
        Stimulus::Aim(THEM.targets_player(THEM)),
        Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
    ]);
    if !spell.targets().is_empty() {
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Attack and exert into an empty opposing battlefield, stopping at `TURN` end of combat so
/// the exerted creature's `EndOfTurn` P/T modification is visible before cleanup; then
/// `past_effect_modifications` appends `LAST_TURN` upkeep to expose `EndOfTurn` vs
/// `UntilYourNextTurn` and `Indefinite`.
fn exert_modify_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.types.contains(Types::CREATURE) {
            continue;
        }
        let exerts = face.abilities.iter().any(Ability::is_exert);
        let modifies = face.abilities.iter().any(has_eot_modify);
        if !exerts || !modifies {
            continue;
        }
        let mut opening = Opening::new(def, place, "attack and exert for temporary modification");
        opening.start.setup.players[P1.index()].permanents = &[];
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// A single-color instant that targets a creature, used after cleanup to test whether
/// `Duration::EndOfTurn` protection has expired.
fn probe_spell_for(color: Colors) -> (&'static str, &'static str) {
    if color.contains(Colors::WHITE) {
        (props::REGENERATION.card, names::PLAINS)
    } else if color.contains(Colors::RED) {
        (names::LIGHTNING_BOLT, names::MOUNTAIN)
    } else if color.contains(Colors::BLUE) {
        (names::BOOMERANG, names::ISLAND)
    } else if color.contains(Colors::GREEN) {
        (names::GIANT_GROWTH, names::FOREST)
    } else {
        (names::LAST_KISS, names::SWAMP)
    }
}

fn eot_protection_color(ability: &Ability) -> Option<Colors> {
    let found = std::cell::Cell::new(None);
    for effect in ability.data_effects() {
        effect.any(&|e| {
            if let Effect::Modify {
                duration: Duration::EndOfTurn,
                modifications,
                ..
            } = e
            {
                for m in *modifications {
                    match *m {
                        Modification::AddProtection(
                            Protection::ChosenColor
                            | Protection::ColorlessOrChosenColor
                            | Protection::ArtifactOrChosenColor,
                        ) => {
                            // The generator picks White as the first chosen color.
                            found.set(Some(Colors::WHITE));
                        }
                        Modification::AddProtection(Protection::ColorWords(words)) => {
                            let c = words.read(&Words::NONE);
                            if !c.is_empty() {
                                found.set(Some(c));
                            }
                        }
                        _ => {}
                    }
                }
            }
            false
        });
    }
    found.get()
}

/// Pick a distinct creature for player 0 that `filter` accepts and that is not already on the
/// starting battlefield, preferring `props::GREEN_CREATURE` so it has no protection or shroud.
fn protection_target(def: &'static CardDef, filter: Filter, opening: &Opening) -> &'static str {
    let green = Permanent::new(props::GREEN_CREATURE.card);
    let already = |name: &str| {
        opening
            .start
            .setup
            .players
            .iter()
            .any(|p| p.permanents.iter().any(|perm| perm.card == name))
    };
    if !already(green.card)
        && CARDS.get(green.card).is_some_and(|card| {
            matches(filter, P0, &|part| {
                printed(part, green, card.face(FaceIx::FRONT), Zone::Battlefield)
            }) == Some(true)
        })
    {
        return green.card;
    }
    candidate(def, filter, &|n| n == def.name || already(n))
        .map_or(props::GREEN_CREATURE.card, |(_, p)| p.card)
}

fn add_protection_probe(
    def: &'static CardDef,
    opening: &mut Opening,
    color: Colors,
    target: &'static str,
) -> bool {
    let (spell, land) = probe_spell_for(color);
    if def.name == spell {
        return false;
    }
    for _ in 0..3 {
        opening.permanent(P0, land);
    }
    opening.hand(P0, spell);
    opening.admit(def, spell);
    opening.stimuli.extend([
        Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, spell)),
    ]);
    opening.aim(P0, target);
    opening.stimuli.push(Stimulus::Keep);
    true
}

/// Protection is not part of `PermanentState`, so `EndOfTurn` vs `UntilYourNextTurn` and
/// `Indefinite` look identical at `LAST_TURN` upkeep unless a spell of the protected color
/// targets the creature there. Under `EndOfTurn`, protection has expired and the probe spell
/// resolves; under longer durations, the target is illegal and the scenario fails.
fn protection_duration_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    protection_hand_duration_openings(def, out);
    protection_activated_duration_openings(def, out);
}

fn protection_hand_duration_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.front();
    if let Some(spell) = front.spell_ability()
        && let Some(color) = eot_protection_color(spell)
    {
        let mut opening = Opening::new(
            def,
            Place::Hand,
            "cast temporary protection then target on next turn",
        );
        let target = spell
            .targets()
            .first()
            .map_or(props::GREEN_CREATURE.card, |t| {
                protection_target(def, t.filter, &opening)
            });
        opening.permanent(P0, target);
        opening.admit(def, target);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        if !spell.targets().is_empty() {
            opening.aim(P0, target);
        }
        if add_protection_probe(def, &mut opening, color, target) {
            out.push(opening);
        }
    }

    for ability in front.abilities {
        let Some(trigger) = ability.trigger() else {
            continue;
        };
        if trigger.delayed {
            continue;
        }
        let Some(color) = eot_protection_color(ability) else {
            continue;
        };
        if matches!(trigger.event, TriggerEvent::Enters) && matches!(trigger.subject, Subject::This)
        {
            let mut opening = Opening::new(
                def,
                Place::Hand,
                "enter for temporary protection then target on next turn",
            );
            let target = ability
                .targets()
                .first()
                .map_or(props::GREEN_CREATURE.card, |t| {
                    protection_target(def, t.filter, &opening)
                });
            opening.permanent(P0, target);
            opening.admit(def, target);
            if front.types.contains(Types::LAND) {
                opening.stimuli.push(Stimulus::Try(ME.plays(def.name)));
            } else {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast(P0, def.name)));
            }
            if !ability.targets().is_empty() {
                opening.aim(P0, target);
            }
            if add_protection_probe(def, &mut opening, color, target) {
                out.push(opening);
            }
        }
    }
}

fn protection_activated_duration_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        let source = source_name(def, place);
        for (i, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let Some(color) = eot_protection_color(ability) else {
                continue;
            };
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} temporary protection then target on next turn"),
            );
            let target = if ability.targets().is_empty() {
                source
            } else {
                ability
                    .targets()
                    .first()
                    .map_or(props::GREEN_CREATURE.card, |t| {
                        protection_target(def, t.filter, &opening)
                    })
            };
            if target != source {
                opening.permanent(P0, target);
                opening.admit(def, target);
            }
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            if !ability.targets().is_empty() {
                opening.aim(P0, target);
            }
            if add_protection_probe(def, &mut opening, color, target) {
                out.push(opening);
            }
        }
    }
}
