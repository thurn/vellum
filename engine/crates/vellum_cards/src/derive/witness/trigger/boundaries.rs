//! The last trigger openings: games on both sides of a condition's number, and near misses
//! that cause a trigger's event with an object its subject refuses.
//!
//! [`super::condition_contrasts`] plays these after every other opening of the card. A
//! scenario number may already identify an exported play in an oracle report.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, CastingOption, Castings, Comparison, Condition,
    CounterKind, Face, FaceIx, Filter, Objects, Players, Span, Stat, Subject, Subtype, Tally,
    Trigger, TriggerEvent, TurnStep, Types, Zone,
};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent};
use vellum_scenario_types::{ME, THEM};

use super::attached;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{names, props};

mod near_misses;
mod variants;

pub(in crate::derive) use variants::variant_openings;

pub(super) fn openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    if Place::of(def).contains(&Place::Hand) {
        cast_when_attacked(def, &mut out);
        cast_for_a_land(def, &mut out);
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let face = def.face(ix);
        for ability in face.abilities {
            if let Some(condition) = ability.condition() {
                mana_condition(def, place, face, ability, condition, &mut out);
                empty_hand(def, place, face, ability, condition, &mut out);
                either_place(def, place, face, ability, condition, &mut out);
            }
            let Some(t) = ability.trigger() else { continue };
            if t.delayed {
                if ix == FaceIx::FRONT && t.event == TriggerEvent::Step(TurnStep::Upkeep) {
                    out.push(two_upkeeps(def));
                }
                continue;
            }
            if !ability.zones().contains(Zone::Battlefield) {
                continue;
            }
            if let Some(condition) = ability.condition() {
                conditions(def, place, face, t, condition, &mut out);
            }
            near_misses::subjects(def, place, face, ability, t, &mut out);
        }
        for ability in face.grants {
            if ability
                .trigger()
                .is_some_and(|t| t.event == TriggerEvent::Attacks && t.whose == Players::EachPlayer)
            {
                attack_lower_life_attached(def, place, face, &mut out);
            }
        }
    }
    out
}

/// Whether `condition` or a part of it compares this tally of the current turn.
fn tallies(condition: &Condition, want: Tally) -> bool {
    condition.any(&|c| {
        matches!(*c, Condition::Compare(Amount::Tally(_, tally, Span::ThisTurn), _, _) if tally == want)
    })
}

fn push_permanent(opening: &mut Opening, permanent: Permanent) {
    let mine = &mut opening.start.setup.players[P0.index()];
    mine.permanents = Vec::leak([mine.permanents, &[permanent]].concat());
}

/// Give the source exactly these counters, whatever it usually starts with.
fn source_counters(def: &CardDef, opening: &mut Opening, kind: CounterKind, count: u8) {
    let mine = &mut opening.start.setup.players[P0.index()];
    let mut board = mine.permanents.to_vec();
    if let Some(source) = board.iter_mut().find(|p| p.card == def.name) {
        source.counters = None;
        if count > 0 {
            *source = source.counters(kind, count);
        }
    }
    mine.permanents = Vec::leak(board);
}

/// Begin at the declaration of attackers, with no blockers and no cards in hand, so that the
/// attackers can be named one by one.
fn declare(
    def: &'static CardDef,
    place: Place,
    label: &str,
    attackers: &[&'static str],
) -> Opening {
    let mut opening = Opening::new(def, place, label);
    opening.start = opening.start.at(TURN, P0, TurnStep::BeginningOfCombat);
    opening.start.setup.players[P1.index()].permanents = &[];
    for player in &mut opening.start.setup.players {
        player.hand = &[];
    }
    opening.stimuli = attackers
        .iter()
        .map(|&card| Stimulus::Act(ME.attacks_with(card)))
        .collect();
    opening
}

fn stop_at(opening: &mut Opening, step: TurnStep) {
    opening
        .stimuli
        .extend([Stimulus::PassUntil(TURN, step), Stimulus::Keep]);
}

fn conditions(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    this_turn(def, place, t, condition, out);
    source_counter(def, place, face, t, condition, out);
    if let Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1)) =
        condition
    {
        let (objects, other) = match objects {
            Objects::Other(inner) => (*inner, true),
            _ => (*objects, false),
        };
        if let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        } = objects
            && parts.iter().any(|part| {
                matches!(
                    part,
                    Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))
                )
            })
        {
            powerful_creature(def, place, face, t, parts, other, out);
            controlled_land(def, place, t, parts, out);
        }
    }
}

/// "If a creature died this turn", "if you descended this turn" and "if an opponent lost life
/// this turn". Losing one creature of your own is one death that no opponent's creature had,
/// and one permanent card in your graveyard. One damage is the least an opponent can lose.
fn this_turn(
    def: &'static CardDef,
    place: Place,
    t: &Trigger,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    let enters = t.event == TriggerEvent::Enters && matches!(t.subject, Subject::This);
    let end = t.event == TriggerEvent::Step(TurnStep::End);
    if !enters && !end {
        return;
    }
    let place = if enters { Place::Hand } else { place };
    let lost = tallies(condition, Tally::CreaturesDied) || tallies(condition, Tally::Descended);
    if lost && def.name != names::GET_LOST {
        let mut opening = Opening::new(def, place, "lose a creature of your own this turn");
        opening.permanent(P0, props::GREEN_CREATURE.card);
        opening.cast(def, P0, names::GET_LOST);
        opening.aim(P0, props::GREEN_CREATURE.card);
        if enters {
            opening.cast(def, P0, def.name);
            opening.stimuli.push(Stimulus::Keep);
        } else {
            stop_at(&mut opening, TurnStep::End);
        }
        out.push(opening);
    }
    if end && tallies(condition, Tally::LifeLost) {
        let mut opening = Opening::new(def, place, "deal one damage before the end step");
        opening.permanent(P0, names::CUNNING_SPARKMAGE);
        opening.admit(def, names::CUNNING_SPARKMAGE);
        opening.stimuli.extend([
            Stimulus::Try(ME.activates(names::CUNNING_SPARKMAGE, 0)),
            Stimulus::Aim(ME.targets_player(THEM)),
        ]);
        stop_at(&mut opening, TurnStep::End);
        out.push(opening);
    }
}

/// A condition on the counters the source has: undying and persist, graft and vanishing.
fn source_counter(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    let &Condition::Compare(Amount::Counters(Objects::This, kind), comparison, Amount::Fixed(n)) =
        condition
    else {
        return;
    };
    match (t.event, t.subject, comparison, n) {
        // It dies with the counter that stops it from returning.
        (TriggerEvent::Dies, Subject::This, Comparison::Equal, 0) => {
            let mut opening = Opening::new(def, place, "destroy the source with a counter on it");
            source_counters(def, &mut opening, kind, 1);
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, source_name(def, place));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        // With no counter left there is nothing to move, so no choice is offered. The Anthem
        // keeps a 0/0 on the battlefield without its counters.
        (TriggerEvent::Enters, _, Comparison::AtLeast, 1) if kind == CounterKind::PlusOne => {
            for count in [0, 1] {
                let mut opening = Opening::new(
                    def,
                    place,
                    format!("cast a creature with {count} counters on the source"),
                );
                source_counters(def, &mut opening, kind, count);
                if face.types.contains(Types::CREATURE) {
                    opening.permanent(P0, names::GLORIOUS_ANTHEM);
                    opening.admit(def, names::GLORIOUS_ANTHEM);
                }
                opening.cast(def, P0, props::VANILLA.card);
                opening.stimuli.push(Stimulus::Keep);
                out.push(opening);
            }
        }
        // Without a counter only the Fountain triggers. A second trigger would ask for an
        // order, though removing no counter changes nothing.
        (TriggerEvent::Step(TurnStep::Upkeep), _, Comparison::AtLeast, 1) => {
            let mut opening = Opening::new(
                def,
                place,
                "reach upkeep with no counters beside another upkeep trigger",
            );
            source_counters(def, &mut opening, kind, 0);
            opening.permanent(P0, names::FOUNTAIN_OF_RENEWAL);
            opening.admit(def, names::FOUNTAIN_OF_RENEWAL);
            opening.start = opening.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
            opening.stimuli = vec![Stimulus::PassUntil(TURN, TurnStep::Upkeep), Stimulus::Keep];
            out.push(opening);
        }
        _ => {}
    }
}

/// "If you control a creature with power 4 or greater". Craw Wurm is no artifact, so it tells
/// a count of creatures from a count of artifacts. For "another creature", the source has the
/// power and nothing else does.
fn powerful_creature(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    t: &Trigger,
    parts: &[Filter],
    other: bool,
    out: &mut Vec<Opening>,
) {
    let power = parts.iter().find_map(|part| match part {
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: vellum_card::StatValue::Number(n),
        } => Some(*n),
        _ => None,
    });
    let Some(power) = power.filter(|n| (3..=6).contains(n)) else {
        return;
    };
    let wurm = names::CRAW_WURM;
    match (t.event, t.subject) {
        (TriggerEvent::Enters, Subject::This) => {
            let mut opening = Opening::new(def, Place::Hand, "enter beside a powerful creature");
            opening.permanent(P0, wurm);
            opening.admit(def, wurm);
            opening.cast(def, P0, def.name);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
        (TriggerEvent::Attacks, Subject::This) => {
            let source = source_name(def, place);
            let mut opening = declare(def, place, "attack beside a powerful creature", &[source]);
            opening.permanent(P0, wurm);
            opening.admit(def, wurm);
            stop_at(&mut opening, TurnStep::DeclareAttackers);
            out.push(opening);
        }
        (TriggerEvent::Step(step), _) if other => {
            let Some(printed) = face.power.filter(|&printed| printed < power) else {
                return;
            };
            let mut opening = Opening::new(def, place, "have the only powerful creature");
            source_counters(
                def,
                &mut opening,
                CounterKind::PlusOne,
                power.abs_diff(printed),
            );
            opening.start = opening.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
            opening.stimuli.clear();
            stop_at(&mut opening, step);
            out.push(opening);
        }
        _ => {}
    }
}

/// The basic land type `parts` counts, and the basic land that has it.
fn land_type(parts: &[Filter]) -> Option<&'static str> {
    [
        (Subtype::Plains, names::PLAINS),
        (Subtype::Island, names::ISLAND),
        (Subtype::Swamp, names::SWAMP),
        (Subtype::Mountain, names::MOUNTAIN),
        (Subtype::Forest, names::FOREST),
    ]
    .into_iter()
    .find_map(|(subtype, land)| parts.contains(&Filter::Subtype(subtype)).then_some(land))
}

/// Hit the opponent with exactly one land of the type and with none. The usual board has
/// several of most types.
fn controlled_land(
    def: &'static CardDef,
    place: Place,
    t: &Trigger,
    parts: &[Filter],
    out: &mut Vec<Opening>,
) {
    let Some(land) = land_type(parts) else { return };
    if !matches!(t.event, TriggerEvent::DealsDamage { .. }) || !matches!(t.subject, Subject::This) {
        return;
    }
    let source = source_name(def, place);
    for count in [0, 1] {
        let label = format!("deal combat damage controlling {count} matching lands");
        let mut opening = declare(def, place, &label, &[source]);
        let mine = &mut opening.start.setup.players[P0.index()];
        let mut board = mine.permanents.to_vec();
        board.retain(|p| p.card == def.name);
        board.extend(std::iter::repeat_n(Permanent::new(land), count));
        mine.permanents = Vec::leak(board);
        stop_at(&mut opening, TurnStep::EndOfCombat);
        out.push(opening);
    }
}

/// A restricted mana ability that is the only source of mana. Neither oracle reports whether
/// a mana ability is available, but a spell can't be cast without its mana.
fn mana_condition(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    if ability.kind() != AbilityKind::Mana
        || face.abilities.len() != 1
        || !matches!(
            condition,
            Condition::Compare(
                Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )
        )
    {
        return;
    }
    let card = props::EQUIPMENT.card;
    let mut opening = Opening::new(def, place, "lack the permanent the mana needs");
    let mine = &mut opening.start.setup.players[P0.index()];
    mine.permanents = Vec::leak(vec![Permanent::new(def.name)]);
    // With nothing to play the player would never be asked. A land in hand keeps priority.
    mine.hand = Vec::leak(vec![card, names::PLAINS]);
    opening
        .stimuli
        .extend([Stimulus::Act(cast_unavailable(card)), Stimulus::Keep]);
    out.push(opening);
}

/// "Activate only if you have no cards in hand", with a card in hand that is no creature.
fn empty_hand(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    if !matches!(
        condition,
        Condition::Compare(
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                ..
            }),
            Comparison::Equal,
            Amount::Fixed(0),
        )
    ) || !only_activation(face, ability)
    {
        return;
    }
    let mut opening = Opening::new(def, place, "hold a land that forbids the activation");
    opening.start.setup.players[P0.index()].hand = const { &[names::PLAINS] };
    let wastes = std::iter::repeat_n(Permanent::new(names::WASTES), 3);
    for land in wastes {
        push_permanent(&mut opening, land);
    }
    opening.stimuli.extend([
        Stimulus::Act(ME.can_activate(source_name(def, place), false)),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// The oracles check an activation by the permanent's name, so it must have no other.
fn only_activation(face: &Face, ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Activated
        && face
            .abilities
            .iter()
            .filter(|a| a.kind() == AbilityKind::Activated)
            .count()
            == 1
}

/// Whether `condition` or a part of it asks for a Desert card in your graveyard.
fn counts_desert(condition: &Condition) -> bool {
    condition.any(&|c| {
        matches!(
            c,
            Condition::Compare(
                Amount::Count(Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: Players::You,
                    filter,
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ) if *filter == Filter::Subtype(Subtype::Desert)
        )
    })
}

/// "If you control a Desert or there is a Desert card in your graveyard": a Desert in each
/// place alone, and in neither.
fn either_place(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    ability: &Ability,
    condition: &Condition,
    out: &mut Vec<Opening>,
) {
    let Condition::Any([Condition::Compare(..), Condition::Compare(..)]) = condition else {
        return;
    };
    let dies = ability
        .trigger()
        .is_some_and(|t| t.is_this(TriggerEvent::Dies));
    if !counts_desert(condition) || !(dies || only_activation(face, ability)) {
        return;
    }
    let land = names::SUNSCORCHED_DESERT;
    let index = face.abilities.iter().position(|a| std::ptr::eq(a, ability));
    for (board, graveyard) in [(true, false), (false, true), (false, false)] {
        let mut opening = Opening::new(
            def,
            place,
            match (board, graveyard) {
                (true, _) => "control the only Desert",
                (_, true) => "have the only Desert in the graveyard",
                _ => "have no Desert",
            },
        );
        if board {
            opening.permanent(P0, land);
        }
        if graveyard {
            let mine = &mut opening.start.setup.players[P0.index()];
            mine.graveyard = Vec::leak([mine.graveyard, &[land]].concat());
        }
        if board || graveyard {
            opening.admit(def, land);
        }
        if dies {
            opening.cast(def, P0, names::GET_LOST);
            opening.aim(P0, source_name(def, place));
        } else if board || graveyard {
            let Some(index) = index.and_then(|i| u8::try_from(i).ok()) else {
                return;
            };
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                source_name(def, place),
                index,
            )));
        } else {
            opening.stimuli.push(Stimulus::Act(
                ME.can_activate(source_name(def, place), false),
            ));
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// "At the beginning of your next upkeep": the upkeep after that one passes in silence. The
/// hand starts empty so that a discard at random takes every card the source drew.
fn two_upkeeps(def: &'static CardDef) -> Opening {
    let mut opening = Opening::new(def, Place::Hand, "wait through two upkeeps");
    opening.start.setup.players[P0.index()].hand = &[];
    opening.cast(def, P0, def.name);
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN + 4, TurnStep::Upkeep),
        Stimulus::Keep,
    ]);
    opening
}

/// "Cast this spell only during the declare attackers step and only if you've been attacked
/// this step": the opponent's attack allows it, and an attack of your own does not.
fn cast_when_attacked(def: &'static CardDef, out: &mut Vec<Opening>) {
    if !def.front().cast_condition.is_some_and(|condition| {
        condition.any(&|c| matches!(c, Condition::BeenAttackedThisStep(Players::You)))
    }) {
        return;
    }
    let creature = props::GREEN_CREATURE.card;
    let mut theirs = Opening::new(def, Place::Hand, "cast while the opponent attacks");
    theirs.start = theirs.start.at(TURN - 1, P1, TurnStep::PrecombatMain);
    theirs.start.setup.players[P1.index()].permanents =
        const { &[Permanent::new(props::GREEN_CREATURE.card)] };
    theirs.stimuli = vec![
        Stimulus::PassUntil(TURN - 1, TurnStep::DeclareAttackers),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::cast(P0, def.name)),
        Stimulus::Aim(ME.targets(creature)),
        Stimulus::Keep,
    ];
    out.push(theirs);

    let mut mine = Opening::new(def, Place::Hand, "attack and be unable to cast");
    mine.permanent(P0, creature);
    mine.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Act(cast_unavailable(def.name)),
        Stimulus::Keep,
    ]);
    out.push(mine);
}

/// "If you control a Swamp, you may pay 2 life rather than pay this spell's mana cost": one
/// Swamp, which can't pay the mana cost, and no land at all.
fn cast_for_a_land(def: &'static CardDef, out: &mut Vec<Opening>) {
    for (index, option) in def.front().casting.iter().enumerate() {
        let CastingOption::Alternative {
            condition:
                Some(Condition::Compare(
                    Amount::Count(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(parts),
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
            ..
        } = option
        else {
            continue;
        };
        let (Some(land), Ok(index)) = (land_type(parts), u8::try_from(index)) else {
            continue;
        };
        // One land could pay a cost of one mana.
        if def.front().cost.mana_value() < 2 {
            continue;
        }
        for count in [1, 0] {
            let label = format!("cast for free controlling {count} matching lands");
            let mut opening = Opening::new(def, Place::Hand, label);
            opening.start.setup.players[P0.index()].permanents =
                Vec::leak(vec![Permanent::new(land); count]);
            opening.stimuli.push(if count == 0 {
                Stimulus::Act(cast_unavailable(def.name))
            } else {
                Stimulus::Try(Action::Cast {
                    player: P0,
                    card: def.name,
                    face: FaceIx::FRONT,
                    costs: Castings::only(index),
                })
            });
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

fn cast_unavailable(card: &'static str) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available: false,
    })
}

/// An ability of any attack, granted to the attached creature, also triggers on an attack
/// against the player with less life.
fn attack_lower_life_attached(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    if let Some(mut opening) = attached(def, place, face, "attack a player with less life") {
        opening.start.setup.players[P1.index()].life = 17;
        clear_opposing_permanents(&mut opening.start);
        stop_at(&mut opening, TurnStep::DeclareAttackers);
        out.push(opening);
    }
}

/// Leave player 1 no permanents, and drop from `interaction` each card only they held.
fn clear_opposing_permanents(start: &mut vellum_scenario::Scenario) {
    let removed = std::mem::take(&mut start.setup.players[P1.index()].permanents);
    let mine = &start.setup.players[0];
    let named = |card: &str| {
        mine.permanents.iter().any(|p| p.card == card)
            || [mine.hand, mine.graveyard, mine.library]
                .iter()
                .any(|zone| zone.contains(&card))
    };
    let kept: Vec<_> = (start.interaction.iter().copied())
        .filter(|&card| named(card) || removed.iter().all(|p| p.card != card))
        .collect();
    start.interaction = Vec::leak(kept);
}
