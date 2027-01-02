//! Generated openings whose initial position differs from a normal battlefield.
//! Append these after the ordinary openings so earlier scenario numbers stay stable.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AbilityKind, Amount, Behavior, CardDef, Comparison, Condition, CounterKind, Duration,
    Effect, FaceIx, Filter, Governed, LayerSpec, Modification, Node, Objects, Players, Replaced,
    Stat, StatValue, Subject, Subtype, Supertypes, TriggerEvent, TurnStep, Types, Zone,
};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use super::opening::{Opening, matches, source_name};
use crate::derive::play::Stimulus;
use crate::derive::position::partners::{matches as partner_matches, sides};
use crate::derive::position::{Place, TURN};
use crate::derive::{Generator, PREFIX};
use crate::{CARDS, names, props::Prop};

pub(in crate::derive) fn add(generator: &mut Generator<'_>) {
    let def = generator.def;
    let abilities = def.front().abilities;
    let turns_up = |this: bool| {
        abilities.iter().any(|a| {
            a.trigger().is_some_and(|t| {
                t.event == TriggerEvent::TurnedFaceUp && matches!(t.subject, Subject::This) == this
            })
        })
    };
    let self_trigger = turns_up(true);
    let as_turned_up = (abilities.iter())
        .filter_map(Ability::replacement)
        .any(|r| r.replaces == Replaced::ThisTurnedFaceUp);
    if self_trigger || as_turned_up {
        generator.play_recipe(&turn_up(def, true));
    }
    // Turn another permanent face up even when the source should trigger
    // only for itself. This distinguishes a broader trigger subject.
    if self_trigger || turns_up(false) {
        generator.play_recipe(&turn_up(def, false));
    }
    for layer in abilities.iter().filter_map(vellum_card::Ability::layer) {
        if let Some(threshold) = layer.station_threshold() {
            let source = Permanent::new(def.name).counters(CounterKind::Charge, threshold);
            let opening = Opening {
                label: format!("reach the station threshold of {threshold}"),
                start: Scenario::new("")
                    .permanents(P0, Vec::leak(vec![source]))
                    .hand(P0, &[names::PLAINS]),
                place: Place::Battlefield(FaceIx::FRONT),
                stimuli: vec![Stimulus::Try(ME.plays(names::PLAINS))],
            };
            generator.play_recipe(&opening);
            for opening in symbol_openings(def, layer, threshold) {
                generator.play_recipe(&opening);
            }
        }
        if let Objects::All { filter, .. } = layer.affected
            && needs_commander(filter)
        {
            commander(generator);
        }
    }
}

/// Activates each ability a station symbol grants with exactly its charge counters on the
/// source, and shows that it is not there with one fewer. A scenario names a granted ability
/// apart from the printed ones ([`Action::activate_granted`]). A mana ability is activated only
/// to pay for something, so the openings that spend mana show it.
fn symbol_openings(def: &'static CardDef, layer: &LayerSpec, threshold: u8) -> Vec<Opening> {
    let face = def.front();
    let grants = layer.modifications.iter().filter_map(|m| match m {
        Modification::Grant(ix) => Some(ix.index()),
        _ => None,
    });
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut out = Vec::new();
    // The kth ability granted to a permanent that nothing else grants one.
    for (k, ix) in grants.enumerate() {
        if face.grants[ix].kind() != AbilityKind::Activated {
            continue;
        }
        let Ok(k) = u8::try_from(k) else { continue };
        let charged = |opening: &mut Opening, counters| {
            let mine = &mut opening.start.setup.players[P0.index()];
            let mut board = mine.permanents.to_vec();
            for source in board.iter_mut().filter(|p| p.card == def.name) {
                *source = source.counters(CounterKind::Charge, counters);
            }
            mine.permanents = Vec::leak(board);
        };
        let mut opening = Opening::new(def, place, format!("activate a symbol's ability {k}"));
        charged(&mut opening, threshold);
        // A creature that is no artifact: a cost may sacrifice it, and an effect may change it.
        opening.permanent(P0, Prop::GreenCreature);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate_granted(P0, def.name, k)));
        let mut next_turn = Opening {
            label: format!("{} until the next turn", opening.label),
            start: opening.start,
            place,
            stimuli: opening.stimuli.clone(),
        };
        out.push(opening);
        // What lasts until end of turn has ended.
        if grants_until_end_of_turn(&face.grants[ix]) {
            next_turn.stimuli.extend([
                Stimulus::PassUntil(TURN + 1, TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            out.push(next_turn);
        }
        // With no untapped creature its station ability can't be activated either, so the
        // oracles can check that no nonmana ability can.
        let mut below = Opening::new(def, place, format!("one counter below ability {k}"));
        charged(&mut below, threshold - 1);
        below.permanent(P0, Prop::GreenCreature);
        let mine = &mut below.start.setup.players[P0.index()];
        mine.permanents = Vec::leak(
            mine.permanents
                .iter()
                .map(|&p| {
                    let creature = (CARDS.get(p.card))
                        .is_some_and(|c| c.front().types.contains(Types::CREATURE));
                    if creature { p.tapped() } else { p }
                })
                .collect(),
        );
        below.stimuli.extend([
            Stimulus::Act(ME.can_activate(def.name, false)),
            Stimulus::Keep,
        ]);
        out.push(below);
    }
    out
}

/// Whether an instruction of `ability` changes objects until end of turn.
fn grants_until_end_of_turn(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|instruction| {
        matches!(
            instruction,
            Effect::Modify {
                duration: Duration::EndOfTurn,
                ..
            }
        )
    }))
}

fn needs_commander(filter: Filter) -> bool {
    match filter {
        Filter::Commander => true,
        Filter::All(items) => items.iter().copied().any(needs_commander),
        _ => false,
    }
}

/// Commander games with three seats use Large. The live two-player generator
/// cannot start them. Casting the commander here takes no decisions of its own.
fn commander(generator: &mut Generator<'_>) {
    let cases = &mut generator.generated.scenarios;
    let name = format!(
        "{PREFIX} {}: cast a commander beside the source",
        cases.len() + 1
    );
    cases.push(
        Scenario::new(name.leak())
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[Prop::Vanilla])
            .command_zone(P1, &[Prop::Flier])
            .command_zone(P2, &[Prop::GreenCreature])
            .battlefield(
                P0,
                Vec::leak(vec![generator.def.name, names::ISLAND, names::ISLAND]),
            )
            .library(P0, &[names::ISLAND; 2])
            .library(P1, &[names::PLAINS; 2])
            .library(P2, &[names::FOREST; 2])
            .actions(const { &[ME.casts(Prop::Vanilla), Resolve] }),
    );
}

/// Turn up the source or a manifested creature while a sorcery targets
/// a creature with four power. Both the spell and its target are then
/// available to triggers that need them. A source whose ability works in its owner's graveyard
/// starts there. Leave the rest to the normal walk.
fn turn_up(def: &'static CardDef, this: bool) -> Opening {
    let in_graveyard = !this
        && def.front().abilities.iter().any(|a| {
            a.trigger()
                .is_some_and(|t| t.event == TriggerEvent::TurnedFaceUp)
                && a.zones().contains(Zone::Graveyard)
        });
    let (card, permanents, label) = if in_graveyard {
        (
            Prop::GreenCreature,
            vec![Permanent::new(Prop::GreenCreature).manifested()],
            "turn a creature face up with the source in the graveyard",
        )
    } else if this {
        (
            def.name,
            vec![Permanent::new(def.name).face_down()],
            "turn the source face up",
        )
    } else {
        (
            Prop::GreenCreature,
            vec![
                Permanent::new(def.name),
                Permanent::new(Prop::GreenCreature).manifested(),
            ],
            "turn another creature face up",
        )
    };
    let graveyard: &[&str] = if in_graveyard {
        Vec::leak(vec![def.name])
    } else {
        &[]
    };
    let start = Scenario::new("")
        .at(2, P1, TurnStep::PrecombatMain)
        .graveyard(P0, graveyard)
        .permanents(P0, Vec::leak(permanents))
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
            ],
        )
        .permanents(
            P1,
            const { &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2)] },
        )
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[Prop::Sorcery]);
    Opening {
        label: label.to_owned(),
        start,
        place: if in_graveyard {
            Place::Graveyard
        } else {
            Place::Battlefield(FaceIx::FRONT)
        },
        stimuli: vec![
            Stimulus::Keep,
            Stimulus::Act(THEM.casts(Prop::Sorcery)),
            Stimulus::Aim(THEM.targets(Prop::Vanilla)),
            Stimulus::Respond(Action::TurnFaceUp { player: P0, card }),
            // Drive automatic triggers to completion even if the turn-up
            // action and its target require no further choices.
            Stimulus::PassUntil(2, TurnStep::BeginningOfCombat),
        ],
    }
}

/// Keep the source on the battlefield, including it in the count unless the
/// ability says "other". One matching partner can make an attack legal.
///
/// "As long as you control eight or more permanents named [this card], this is a creature"
/// counts the card's own copies, which no other card can stand for. The copies start tapped,
/// so the source is the one that attacks once it is a creature.
pub(in crate::derive) fn counted_permanents(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: usize,
    out: &mut Vec<Opening>,
) {
    let Some(counted) = applied_condition(ability).and_then(controlled_count) else {
        return;
    };
    let filter = Filter::All(counted.parts);
    let step = ability.trigger().map(|t| t.event);
    let attacks = ability.rule().is_some_and(|r| {
        matches!(
            r.what,
            Governed::AttackOrBlock(Objects::This) | Governed::AttackDespiteDefender(Objects::This)
        )
    });
    let copies = counted.parts.contains(&Filter::Named(def.name))
        && ability.layer().is_some_and(|layer| {
            layer.affected == Objects::This
                && layer
                    .modifications
                    .iter()
                    .any(|m| matches!(m, Modification::AddTypes(t) if t.contains(Types::CREATURE)))
        });
    let attacks = attacks || copies;
    if !matches!(step, Some(TriggerEvent::Step(_)))
        && !attacks
        && ability.kind() != AbilityKind::Activated
    {
        return;
    }
    let partner = if copies {
        Some(Permanent::new(def.name).tapped())
    } else {
        matching_permanent(def, filter, counted.parts)
    };
    let Some(partner) = partner else {
        return;
    };
    let counts = |name| {
        CARDS
            .get(name)
            .is_some_and(|card| matches(filter, card, P0, Zone::Battlefield))
    };
    let source_count = u8::from(!counted.other && counts(def.name));
    let Place::Battlefield(ix) = place else {
        return;
    };
    let face = def.face(ix);
    let only_activation = face
        .abilities
        .iter()
        .filter(|a| a.kind() == AbilityKind::Activated && a.zones().contains(Zone::Battlefield))
        .count()
        == 1;
    let n = counted.threshold;
    for count in n.saturating_sub(1)..=n.saturating_add(1) {
        let Some(add) = count.checked_sub(source_count) else {
            continue;
        };
        let mut opening = Opening::new(def, place, format!("control {count} matching permanents"));
        let mine = &mut opening.start.setup.players[P0.index()];
        let mut board = mine.permanents.to_vec();
        board.retain(|p| p.card == def.name || !counts(p.card));
        // When only the source has enough power, dropping "other" would
        // make the condition true even with no other creatures.
        if counted.other
            && count == 0
            && let (Some(minimum), Some(power)) = (minimum_power(counted.parts), face.power)
            && minimum > power
            && let Some(source) = board.iter_mut().find(|p| p.card == def.name)
        {
            *source = source.counters(CounterKind::PlusOne, minimum.abs_diff(power));
        }
        board.extend(std::iter::repeat_n(partner, usize::from(add)));
        mine.permanents = Vec::leak(board);
        if add > 0 {
            opening.admit(def, partner.card);
        }
        if let Some(TriggerEvent::Step(step)) = step {
            opening.start = opening.start.at(TURN - 1, P1, TurnStep::PostcombatMain);
            opening.stimuli = vec![Stimulus::PassUntil(TURN, step), Stimulus::Keep];
        } else if attacks {
            opening.start.setup.players[P1.index()].permanents = &[];
            opening
                .stimuli
                .extend([Stimulus::AttackThrough(TURN), Stimulus::Keep]);
        } else if (count < n) != counted.negated {
            // Trying an illegal activation would discard this opening. Both
            // oracles can check the absence of a nonmana activation by name.
            if !only_activation {
                continue;
            }
            opening.stimuli.extend([
                Stimulus::Act(ME.can_activate(source_name(def, place), false)),
                Stimulus::Keep,
            ]);
        } else if let Ok(index) = u8::try_from(index) {
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                source_name(def, place),
                index,
            )));
        }
        out.push(opening);
    }
}

/// Play a card that counts permanents with its own name beside copies of itself.
/// A legendary permanent gets one copy at a time so the legend rule cannot remove
/// the copies before the spell resolves.
pub(in crate::derive) fn named_copies(def: &'static CardDef) -> Vec<Opening> {
    let mut counted = [false; 2];
    let named = Filter::Named(def.name);
    def.walk(&mut |node| {
        if let Node::Objects(
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::InZoneOf {
                zone: Zone::Battlefield,
                filter,
                ..
            },
        ) = node
            && (*filter == named || matches!(filter, Filter::All(parts) if parts.contains(&named)))
        {
            for seat in sides(*filter) {
                counted[seat.index()] |= partner_matches(*filter, seat, &|_| None) != Some(false);
            }
        }
    });
    let beside = |label: &str, copies: [usize; 2]| {
        let mut opening = Opening::new(def, Place::Hand, label);
        let copy = Permanent::new(def.name).tapped();
        for (seat, count) in [P0, P1].into_iter().zip(copies) {
            if counted[seat.index()] && count > 0 {
                let player = &mut opening.start.setup.players[seat.index()];
                let mut board = player.permanents.to_vec();
                board.extend(std::iter::repeat_n(copy, count));
                player.permanents = Vec::leak(board);
            }
        }
        opening.cast(def, P0, def.name);
        opening
    };
    if !counted.contains(&true) {
        return Vec::new();
    }
    if cast_forbids_own_name(def) {
        return [
            (P0, "blocked by a copy you control"),
            (P1, "blocked by a copy an opponent controls"),
        ]
        .into_iter()
        .filter(|(seat, _)| counted[seat.index()])
        .map(|(seat, label)| {
            let mut opening = Opening::new(def, Place::Hand, label);
            let player = &mut opening.start.setup.players[seat.index()];
            let mut board = player.permanents.to_vec();
            board.push(Permanent::new(def.name).tapped());
            player.permanents = Vec::leak(board);
            opening.stimuli.extend([
                Stimulus::Act(Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: def.name,
                    available: false,
                })),
                Stimulus::Keep,
            ]);
            opening
        })
        .collect();
    }
    if def.front().supertypes.contains(Supertypes::LEGENDARY) {
        let mut openings = Vec::new();
        if counted[P0.index()] {
            openings.push(beside("beside a copy you control", [1, 0]));
        }
        if counted[P1.index()] {
            openings.push(beside("beside a copy an opponent controls", [0, 1]));
        }
        openings
    } else {
        vec![beside("beside two copies of itself", [2, 1])]
    }
}

/// Whether `def`'s front face may be cast only while no permanent with its own name is on the
/// battlefield, such as "Cast this spell only if no permanents named <name> are on the
/// battlefield."
fn cast_forbids_own_name(def: &CardDef) -> bool {
    let named = Filter::Named(def.name);
    let matches_own = |filter: Filter| {
        filter == named || matches!(filter, Filter::All(parts) if parts.contains(&named))
    };
    matches!(
        def.front().cast_condition,
        Some(Condition::Not(Condition::Compare(
            Amount::Count(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))) if matches_own(*filter)
    )
}

/// The ability's condition. A static ability with layer effects keeps it with those effects.
fn applied_condition(ability: &Ability) -> Option<&'static Condition> {
    ability
        .condition()
        .or_else(|| ability.layer()?.condition.as_ref())
}

struct ControlledCount {
    parts: &'static [Filter],
    threshold: u8,
    other: bool,
    negated: bool,
}

fn controlled_count(condition: &Condition) -> Option<ControlledCount> {
    let (condition, negated) = match condition {
        Condition::Not(inner) => (*inner, true),
        _ => (condition, false),
    };
    let Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(threshold)) =
        *condition
    else {
        return None;
    };
    let (objects, other) = match objects {
        Objects::Other(inner) => (*inner, true),
        _ => (objects, false),
    };
    let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = *objects
    else {
        return None;
    };
    parts
        .iter()
        .any(|part| {
            matches!(
                part,
                Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))
            )
        })
        .then_some(ControlledCount {
            parts,
            threshold,
            other,
            negated,
        })
}

fn minimum_power(parts: &[Filter]) -> Option<i8> {
    let &[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: StatValue::Number(power),
        },
    ] = parts
    else {
        return None;
    };
    Some(power)
}

fn matching_permanent(def: &CardDef, filter: Filter, parts: &[Filter]) -> Option<Permanent> {
    // Choose a noncreature artifact so a creature-count test gets a different result.
    let simple = [names::PLAINS, names::SNOW_COVERED_ISLAND, Prop::Equipment];
    if let Some(power) = minimum_power(parts)
        && power > 2
    {
        return Some(
            Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, (power - 2) as u8),
        );
    }
    simple
        .into_iter()
        .chain(super::plain_cards())
        .find(|&name| {
            name != def.name
                && CARDS
                    .get(name)
                    .is_some_and(|card| matches(filter, card, P0, Zone::Battlefield))
        })
        .map(Permanent::new)
}

/// With two seats, taking the maximum over each player's opponents just
/// swaps the two counts. With three, the third player's opponents cast two
/// spells between them, though no player cast more than one.
pub(in crate::derive) fn split_casts(generator: &mut Generator<'_>) {
    let def = generator.def;
    for ix in def.face_ixs() {
        let face = def.face(ix);
        if !face.abilities.iter().any(|a| {
            a.trigger()
                .is_some_and(|t| !t.delayed && t.event == TriggerEvent::Step(TurnStep::Upkeep))
                && a.condition() == Some(&vellum_card::phrases::a_player_cast_at_least_last_turn(2))
        }) {
            continue;
        }
        let cases = &mut generator.generated.scenarios;
        let name = format!(
            "{PREFIX} {}: two players each cast one spell before upkeep",
            cases.len() + 1
        );
        let mut start = Scenario::new(name.leak())
            .seats(3)
            .format(GameFormat::Commander)
            .command_zone(P0, &[Prop::Vanilla])
            .command_zone(P1, &[Prop::Flier])
            .command_zone(P2, &[Prop::GreenCreature])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P1, &[names::SWAMP; 3])
            .hand(P1, &[Prop::FlashCreature]);
        let spell = if face.subtypes.read(&Words::NONE).contains(Subtype::Aura) {
            start = start.battlefield(
                P0,
                &[Prop::GreenWhiteCreature, names::MOUNTAIN, names::MOUNTAIN],
            );
            def.name
        } else {
            let mut source = Permanent::new(def.name);
            if ix == FaceIx::BACK {
                source = source.transformed();
            }
            start = start.permanents(P0, Vec::leak(vec![source]));
            Prop::ColorlessCreature
        };
        cases.push(
            start
                .hand(P0, Vec::leak(vec![spell]))
                .actions(Vec::leak(vec![
                    ME.casts(spell),
                    THEM.casts(Prop::FlashCreature),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::Upkeep,
                    },
                ])),
        );
    }
}
