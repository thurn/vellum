//! Additional gated openings for temporary modifications, grants, combat triggers,
//! token-sacrifice costs, 0/0 tokens and Aura step triggers.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, CostPart, CounterKind, Duration, Filter, Modification, Node, Players,
    Subject, Subtype, TriggerEvent, Types,
};
use vellum_engine::TurnStep;
use vellum_engine::card::{Behavior, CardDef, Effect};
use vellum_scenario::{Action, P0, P1, Permanent};

use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{names, props};

const ELEMENTAL: &str = cards_2013::m14::young_pyromancer::ELEMENTAL.name;

pub(super) fn extra_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    while_source_shrink_openings(def, out);
    blocking_modify_openings(def, out);
    opponent_turn_end_step_modify_openings(def, out);
    temporary_grant_openings(def, out);
    dies_shrink_openings(def, out);
    token_sacrifice_modify_openings(def, out);
    multi_blocker_openings(def, out);
    zero_toughness_token_openings(def, out);
    aura_step_trigger_openings(def, out);
}

/// Like `while_source_openings` for a `Duration::WhileSource(_)` modification that lowers
/// toughness: aim at a 2/10 (`INDOMITABLE_ANCIENTS`) so it survives `-1` toughness until
/// Boomerang bounces the source.
fn while_source_shrink_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::BOOMERANG || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let has_shrink = |ability: &Ability| {
        matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
            matches!(e, Effect::Modify { duration: Duration::WhileSource(_), modifications, .. }
                if modifications.iter().any(|m| matches!(m, Modification::ModifyPt(_, t) if *t < 0)))
        }))
    };
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !has_shrink(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} on surviving creature then remove source"),
            );
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P0, names::ISLAND);
            opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
            opening.admit(def, names::INDOMITABLE_ANCIENTS);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            opening.aim(P0, names::INDOMITABLE_ANCIENTS);
            opening.cast(def, P0, names::BOOMERANG);
            opening.aim(P0, source);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Block a 0-power ground attacker (`AEGIS_AUTOMATON`, 0/3) on the opponent's turn when a
/// creature has a `TriggerEvent::Blocks` trigger, so even a 1/1 blocker survives combat to
/// expose its P/T modification and duration past cleanup.
fn blocking_modify_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    const ZERO_POWER_ATTACKER: &[Permanent] = &[Permanent::new(names::AEGIS_AUTOMATON)];
    if def.name == names::AEGIS_AUTOMATON {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.types.contains(Types::CREATURE) {
            continue;
        }
        let triggers_on_block = face.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::This)
                    && matches!(
                        t.event,
                        TriggerEvent::Blocks { .. } | TriggerEvent::BlocksOrBecomesBlocked { .. }
                    )
            })
        });
        if !triggers_on_block {
            continue;
        }
        let mut opening = Opening::new(def, place, "block a 0-power attacker");
        opening.start.setup.players[P1.index()].permanents = ZERO_POWER_ATTACKER;
        opening.admit(def, names::AEGIS_AUTOMATON);
        opening.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// Activate an `EndOfTurn` modification on the opponent's turn when the permanent has a
/// "beginning of your end step" trigger (such as returning itself to hand), so the permanent
/// survives the opponent's cleanup step and exposes `EndOfTurn` vs `UntilYourNextTurn` and
/// `Indefinite`.
fn opponent_turn_end_step_modify_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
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
            continue;
        }
        let source = source_name(def, place);
        for (i, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let has_eot_modify = matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
                matches!(e, Effect::Modify { duration: Duration::EndOfTurn, .. })
            }));
            if !has_eot_modify {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening =
                Opening::new(def, place, format!("activate {index} on opponent's turn"));
            opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
            opening.stimuli.extend([
                Stimulus::PassPriorityTo(P0),
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::PassUntil(LAST_TURN + 1, TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}

/// Activate an activated ability temporarily granted by an `Effect::Modify`
/// (`Modification::Grant(ix)`), so dropping the grant or mutating the granted ability's P/T
/// shift or duration is observed.
fn temporary_grant_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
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
            let grants_activated = matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
                matches!(e, Effect::Modify { modifications, .. }
                    if modifications.iter().any(|m| matches!(m, Modification::Grant(g)
                        if face.grants.get(g.index()).is_some_and(|ga| ga.kind() == AbilityKind::Activated))))
            }));
            if !grants_activated {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} then activate its temporarily granted ability"),
            );
            opening.permanent(P0, props::VANILLA.card);
            opening.admit(def, props::VANILLA.card);
            for land in [
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ] {
                opening.permanent(P0, land);
            }
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            if !ability.targets().is_empty() {
                opening.aim(P0, props::VANILLA.card);
            }
            opening.stimuli.push(Stimulus::Try(Action::activate_granted(
                P0,
                props::VANILLA.card,
                0,
            )));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Destroy a permanent whose `Dies` trigger applies a negative-toughness `Effect::Modify`
/// while a creature large enough to survive `-(n + 1)` toughness is on the battlefield.
fn dies_shrink_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::GURMAG_ANGLER {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let lowered = std::cell::Cell::new(0u8);
        for ability in def.face(ix).abilities {
            let is_dies = ability.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            });
            if !is_dies {
                continue;
            }
            if let Behavior::Data(effect) = ability.body() {
                effect.any(&|e| {
                    if let Effect::Modify { modifications, .. } = e {
                        for m in *modifications {
                            if let Modification::ModifyPt(_, t) = m
                                && *t < 0
                            {
                                lowered.set(lowered.get().max(t.unsigned_abs()));
                            }
                        }
                    }
                    false
                });
            }
        }
        let lowered = lowered.get();
        if lowered == 0 {
            continue;
        }
        let source = source_name(def, place);
        let counters = (lowered + 2).saturating_sub(5);
        let mut opening = Opening::new(def, place, "die beside a large creature");
        let setup = &mut opening.start.setup.players[P1.index()];
        setup.permanents = Vec::leak(
            [
                setup.permanents,
                &[Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, counters)],
            ]
            .concat(),
        );
        opening.admit(def, names::GURMAG_ANGLER);
        opening.permanent(P0, names::PLAINS);
        opening.permanent(P0, names::PLAINS);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, source);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Supply a creature token for an activated ability whose cost chooses a token
/// (`CostPart::Chosen(_, Filter::Token)`).
fn token_sacrifice_modify_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let wants_token = ability.cost().parts().iter().any(|p| {
                let CostPart::Chosen(_, chosen) = p else {
                    return false;
                };
                let mut token = false;
                chosen.filter.walk(&mut |node| {
                    if matches!(node, Node::Filter(Filter::Token)) {
                        token = true;
                    }
                });
                token
            });
            if !wants_token {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening =
                Opening::new(def, place, format!("activate {index} sacrificing a token"));
            let setup = &mut opening.start.setup.players[P0.index()];
            setup.permanents =
                Vec::leak([setup.permanents, &[Permanent::token(ELEMENTAL)]].concat());
            opening.hand(P0, names::YOUNG_PYROMANCER);
            opening.admit(def, names::YOUNG_PYROMANCER);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, index)));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Attack into two distinct 0-power ground blockers (`AEGIS_AUTOMATON` and `SINISTER_STARFISH`)
/// when a creature triggers on becoming blocked (such as rampage), so it is double-blocked and
/// survives combat.
fn multi_blocker_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::AEGIS_AUTOMATON || def.name == names::SINISTER_STARFISH {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.types.contains(Types::CREATURE) {
            continue;
        }
        let wants_multi = face.abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                !t.delayed
                    && matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::BecomesBlocked { .. })
            })
        });
        if !wants_multi {
            continue;
        }
        let mut opening = Opening::new(def, place, "attack into two 0-power blockers");
        opening.permanent(P1, names::AEGIS_AUTOMATON);
        opening.permanent(P1, names::SINISTER_STARFISH);
        opening.admit(def, names::AEGIS_AUTOMATON);
        opening.admit(def, names::SINISTER_STARFISH);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// Put Glorious Anthem on player 0's battlefield when a card creates a 0-toughness token (such
/// as living weapon's 0/0 Phyrexian Germ), so creating two tokens leaves two surviving tokens
/// rather than one dying to state-based actions.
fn zero_toughness_token_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::GLORIOUS_ANTHEM {
        return;
    }
    let has_zero_token = def
        .tokens
        .iter()
        .any(|t| t.front().types.contains(Types::CREATURE) && t.front().toughness == Some(0));
    if !has_zero_token {
        return;
    }
    let mut opening = Opening::new(def, Place::Hand, "cast with Glorious Anthem for 0/0 token");
    opening.permanent(P0, names::GLORIOUS_ANTHEM);
    opening.admit(def, names::GLORIOUS_ANTHEM);
    opening
        .stimuli
        .extend([Stimulus::Try(Action::cast(P0, def.name)), Stimulus::Keep]);
    out.push(opening);
}

/// Cast an Aura with a step trigger (such as "at the beginning of your upkeep") onto a
/// creature and pass to the next matching step so the trigger fires.
fn aura_step_trigger_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    let face = def.front();
    if !face.subtypes.read(&Words::NONE).contains(Subtype::Aura) {
        return;
    }
    for ability in face.abilities {
        let Some(trigger) = ability.trigger() else {
            continue;
        };
        if trigger.delayed {
            continue;
        }
        let (TriggerEvent::Step(step) | TriggerEvent::FirstStep(step)) = trigger.event else {
            continue;
        };
        let turn = if trigger.whose == Players::You {
            TURN + 2
        } else {
            LAST_TURN
        };
        let mut opening = Opening::new(
            def,
            Place::Hand,
            format!("enchant creature and pass to {step:?} of turn {turn}"),
        );
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.admit(def, props::GREEN_CREATURE.card);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.aim(P0, props::GREEN_CREATURE.card);
        opening
            .stimuli
            .extend([Stimulus::PassUntil(turn, step), Stimulus::Keep]);
        out.push(opening);
    }
}
