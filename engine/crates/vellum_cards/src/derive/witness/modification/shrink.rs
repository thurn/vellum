//! Late openings for multi-target and triggered toughness reduction, filtered while-source
//! abilities, large-power crew, enlist power contrast, descend targeting and lifelink
//! opponent damage.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, CostPart, CounterKind, Duration, Effect, FaceIx, Filter,
    Keywords, Measure, Modification, Node, Players, PtSigns, Recipients, Subject, Subtype,
    Supertypes, Tally, TriggerEvent,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Permanent};

use crate::derive::play::Stimulus;
use crate::derive::position::partners::candidate;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    multi_target_shrink_openings(def, out);
    etb_shrink_openings(def, out);
    while_source_filtered_openings(def, out);
    crew_large_openings(def, out);
    enlist_distinct_power_openings(def, out);
    descended_target_openings(def, out);
    lifelink_opponent_damage_openings(def, out);
}

fn max_negative_toughness(ability: &Ability) -> u8 {
    let lowered = std::cell::Cell::new(0u8);
    for effect in ability.data_effects() {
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
    lowered.get()
}

/// For a multi-target or modal spell that lowers toughness (such as Agony Warp or Artful
/// Takedown), put two large creatures on player 1's battlefield so every target survives
/// `-(lowered + 1)` toughness and exposes both its P/T delta and its duration past cleanup.
fn multi_target_shrink_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INDOMITABLE_ANCIENTS || def.name == names::GURMAG_ANGLER {
        return;
    }
    let Some(spell) = def.front().spell_ability() else {
        return;
    };
    let lowered = max_negative_toughness(spell);
    if lowered == 0 {
        return;
    }
    let multi = spell.targets().len() >= 2 || spell.modes().is_some_and(|m| m.modes.len() >= 2);
    if !multi {
        return;
    }
    let angler_counters = (lowered + 2).saturating_sub(5);
    let ancients_counters = (lowered + 2).saturating_sub(10);
    let mut opening = Opening::new(
        def,
        Place::Hand,
        "cast multi-target shrink against two large creatures",
    );
    let setup = &mut opening.start.setup.players[P1.index()];
    setup.permanents = Vec::leak(vec![
        Permanent::new(names::INDOMITABLE_ANCIENTS)
            .counters(CounterKind::PlusOne, ancients_counters),
        Permanent::new(names::GURMAG_ANGLER).counters(CounterKind::PlusOne, angler_counters),
    ]);
    opening.admit(def, names::INDOMITABLE_ANCIENTS);
    opening.admit(def, names::GURMAG_ANGLER);
    opening
        .stimuli
        .push(Stimulus::Try(Action::cast(P0, def.name)));
    if spell.targets().len() >= 2 {
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.aim(P0, names::GURMAG_ANGLER);
    }
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Trigger an "another artifact/creature you control enters" shrink ability with Ornithopter
/// (a 0-mana artifact creature) beside Indomitable Ancients (2/10), so the shrunk creature
/// survives `-(lowered + 1)` toughness and exposes its P/T delta and duration past cleanup.
fn etb_shrink_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INDOMITABLE_ANCIENTS || def.name == names::ORNITHOPTER {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        let triggers = face.abilities.iter().any(|a| {
            max_negative_toughness(a) > 0
                && a.trigger().is_some_and(|t| {
                    !t.delayed
                        && matches!(t.event, TriggerEvent::Enters)
                        && matches!(t.subject, Subject::Another(_))
                })
        });
        if !triggers {
            continue;
        }
        let mut opening = Opening::new(
            def,
            place,
            "enter Ornithopter to trigger shrink on large creature",
        );
        opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening.cast(def, P0, names::ORNITHOPTER);
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// For `Duration::WhileSource(_)` activated abilities whose target is a creature you control
/// (with negative toughness, such as Ashnod's Battle Gear) or a filtered permanent that
/// `props::FLIER` does not match (such as Willow Satyr's legendary creature or Cytoplast
/// Manipulator's creature with a +1/+1 counter), supply a surviving matching target. For
/// negative-toughness own-creature abilities, emit both a stop with the source still on the
/// battlefield (exposing the P/T delta) and one after Boomerang bounces the source (exposing
/// `WhileSource` vs `Indefinite`).
fn while_source_filtered_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::BOOMERANG || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let has_while_source = |ability: &Ability| {
        ability.data_effects().any(|e| {
            e.any(&|i| {
                matches!(
                    i,
                    Effect::Modify {
                        duration: Duration::WhileSource(_),
                        ..
                    }
                )
            })
        })
    };
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !has_while_source(ability) {
                continue;
            }
            let Some(target_spec) = ability.targets().first() else {
                continue;
            };
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let shrinks = max_negative_toughness(ability) > 0;
            let mut own_target = false;
            let mut needs_counter = false;
            let mut needs_legendary = false;
            target_spec.filter.walk(&mut |node| match node {
                Node::Filter(Filter::Whose(
                    Players::You | Players::YouAnd(Players::EachTeammate),
                )) => own_target = true,
                Node::Filter(Filter::WithCounter(Some(CounterKind::PlusOne))) => {
                    needs_counter = true;
                }
                Node::Filter(Filter::Supertypes(s)) if s.contains(Supertypes::LEGENDARY) => {
                    needs_legendary = true;
                }
                _ => {}
            });
            if shrinks && own_target {
                emit_own_while_source_shrink(def, place, source, index, out);
            } else if needs_counter || needs_legendary {
                let target_perm = if needs_counter {
                    Permanent::new(props::VANILLA.card).counters(CounterKind::PlusOne, 1)
                } else if let Some((_, p)) = candidate(def, target_spec.filter, &|n| n == def.name)
                {
                    p
                } else {
                    continue;
                };
                let mut opening = Opening::new(
                    def,
                    place,
                    format!("activate {index} on filtered target then remove source"),
                );
                opening.permanent(P0, names::ISLAND);
                opening.permanent(P0, names::ISLAND);
                let setup = &mut opening.start.setup.players[P1.index()];
                setup.permanents = Vec::leak([setup.permanents, &[target_perm]].concat());
                opening.admit(def, target_perm.card);
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, index)));
                opening.aim(P0, target_perm.card);
                opening.cast(def, P0, names::BOOMERANG);
                opening.aim(P0, source);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
    }
}

fn emit_own_while_source_shrink(
    def: &'static CardDef,
    place: Place,
    source: &'static str,
    index: u8,
    out: &mut Vec<Opening>,
) {
    let mut active = Opening::new(
        def,
        place,
        format!("activate {index} on own large creature"),
    );
    active.permanent(P0, names::INDOMITABLE_ANCIENTS);
    active.admit(def, names::INDOMITABLE_ANCIENTS);
    active
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, source, index)));
    active.aim(P0, names::INDOMITABLE_ANCIENTS);
    active.stimuli.push(Stimulus::Keep);
    out.push(active);

    let mut bounced = Opening::new(
        def,
        place,
        format!("activate {index} on own large creature then remove source"),
    );
    bounced.permanent(P0, names::ISLAND);
    bounced.permanent(P0, names::ISLAND);
    bounced.permanent(P0, names::INDOMITABLE_ANCIENTS);
    bounced.admit(def, names::INDOMITABLE_ANCIENTS);
    bounced
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, source, index)));
    bounced.aim(P0, names::INDOMITABLE_ANCIENTS);
    bounced.cast(def, P0, names::BOOMERANG);
    bounced.aim(P0, source);
    bounced.stimuli.push(Stimulus::Keep);
    out.push(bounced);
}

/// For Vehicles with Crew > 5 (such as Consulate Dreadnought) or a static negative-P/T
/// modification (such as The Last Ride), supply Enchanted Evening and two 5/5 creatures
/// (and lower life when static P/T subtracts life) so crewing succeeds and keeps Enchantment
/// type under `AddTypes` vs `SetTypes`.
fn crew_large_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::ENCHANTED_EVENING || def.name == names::GURMAG_ANGLER {
        return;
    }
    let face = def.front();
    if !face.subtypes.read(&Words::NONE).contains(Subtype::Vehicle) {
        return;
    }
    let high_crew = face.abilities.iter().enumerate().find_map(|(i, a)| {
        let power = a.cost().parts().iter().find_map(|p| match *p {
            CostPart::Chosen(_, chosen) => match chosen.measure {
                Measure::TotalPower(power) => Some(power),
                _ => None,
            },
            _ => None,
        })?;
        Some((u8::try_from(i).ok()?, power))
    });
    let Some((crew_ix, power)) = high_crew else {
        return;
    };
    let negative_static_pt = face.abilities.iter().any(|a| {
        a.layer().is_some_and(|l| {
            l.modifications.iter().any(|m| {
                matches!(
                    m,
                    Modification::ModifyPtBy {
                        signs: PtSigns::Minus,
                        ..
                    }
                )
            })
        })
    });
    if power <= 5 && !negative_static_pt {
        return;
    }
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut opening = Opening::new(
        def,
        place,
        "crew with Enchanted Evening and large creatures",
    );
    if negative_static_pt {
        opening.start.setup.players[P0.index()].life = 5;
    }
    opening.permanent(P0, names::ENCHANTED_EVENING);
    opening.admit(def, names::ENCHANTED_EVENING);
    opening.permanent(P0, names::GURMAG_ANGLER);
    opening.permanent(P0, names::GURMAG_ANGLER);
    opening.admit(def, names::GURMAG_ANGLER);
    opening
        .stimuli
        .push(Stimulus::Try(Action::activate(P0, def.name, crew_ix)));
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// For an Enlist creature whose printed power is 3 (the same as Hill Giant in
/// `ENLIST_PARTNERS`), enlist a 6/4 Craw Wurm so `Power(This)` differs from `Power(Enlisted)`.
fn enlist_distinct_power_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::CRAW_WURM {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if face.power != Some(3) || !face.abilities.iter().any(Ability::is_enlist) {
            continue;
        }
        let mut opening = Opening::new(def, place, "attack and enlist a 6-power creature");
        opening.permanent(P0, names::CRAW_WURM);
        opening.admit(def, names::CRAW_WURM);
        opening.start.setup.players[P1.index()].permanents = &[];
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
            Stimulus::Keep,
        ]);
        out.push(opening);
    }
}

/// For a noncreature permanent with a `Tally::Descended` trigger that targets a creature you
/// control (such as Canonized in Blood), supply a creature on player 0's battlefield and mill
/// exactly one permanent card with Mental Note before passing to the end step, so both the
/// placed counter kind and the `>= 1` descend threshold are exercised.
fn descended_target_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::MENTAL_NOTE || def.name == names::LIGHTNING_BOLT {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        let has_targeted_descend = face.abilities.iter().any(|a| {
            if a.trigger().is_none() || a.targets().is_empty() {
                return false;
            }
            let mut descended = false;
            a.walk(&mut |node| {
                if let Node::Amount(Amount::Tally(_, Tally::Descended, _)) = node {
                    descended = true;
                }
            });
            descended
        });
        if !has_targeted_descend {
            continue;
        }
        let mut opening = Opening::new(
            def,
            place,
            "mill one permanent card before end step with a creature to target",
        );
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.admit(def, props::GREEN_CREATURE.card);
        opening.start = opening.start.library(
            P0,
            &[
                props::VANILLA.card,
                names::LIGHTNING_BOLT,
                names::LIGHTNING_BOLT,
                names::LIGHTNING_BOLT,
                names::LIGHTNING_BOLT,
            ],
        );
        opening.admit(def, names::LIGHTNING_BOLT);
        opening.cast(def, P0, names::MENTAL_NOTE);
        opening
            .stimuli
            .extend([Stimulus::PassUntil(TURN, TurnStep::End), Stimulus::Keep]);
        out.push(opening);
    }
}

/// A creature with lifelink dealing damage to each opponent leaves the same life totals under
/// `EachPlayer` as under `EachOpponent` (the damage to you is cancelled by the extra life
/// gained). Put Rampaging Ferocidon ("Players can't gain life") on the battlefield so the
/// extra self-damage is visible.
fn lifelink_opponent_damage_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::RAMPAGING_FEROCIDON {
        return;
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        if !face.keywords.contains(Keywords::LIFELINK) {
            continue;
        }
        let source = source_name(def, place);
        for (i, ability) in face.abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated {
                continue;
            }
            let hits_each_opponent = ability.data_effects().any(|effect| {
                effect.any(&|e| {
                    matches!(
                        e,
                        Effect::DealDamage {
                            to: Recipients::Players(Players::EachOpponent),
                            ..
                        }
                    )
                })
            });
            if !hits_each_opponent {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            let mut opening = Opening::new(
                def,
                place,
                format!("activate {index} under Rampaging Ferocidon"),
            );
            opening.permanent(P1, names::RAMPAGING_FEROCIDON);
            opening.admit(def, names::RAMPAGING_FEROCIDON);
            opening.stimuli.extend([
                Stimulus::Try(Action::activate(P0, source, index)),
                Stimulus::Keep,
            ]);
            out.push(opening);
        }
    }
}
