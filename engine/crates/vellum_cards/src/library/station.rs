//! Station beyond a Spacecraft's own symbol ([CR 702.184a], [CR 702.184c], [CR 722.2a]): the
//! mana ability a Planet's symbol gives, creatures that station with their toughness, and
//! whether a player attacked with a Spacecraft this turn.
//!
//! [CR 702.184a]: https://yawgatog.com/resources/magic-rules/#R702184a
//! [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
//! [CR 722.2a]: https://yawgatog.com/resources/magic-rules/#R7222a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::{names, props};

const UTHROS: &str = names::UTHROS_TITANIC_GODCORE;
const EVENDO: &str = names::EVENDO_WAKING_HAVEN;
const ADAGIA: &str = names::ADAGIA_WINDSWEPT_BASTION;
const WARDEN: &str = names::TAPESTRY_WARDEN;
const TORPEDO: &str = names::THAUMATON_TORPEDO;
const GUNSHIP: &str = names::WARMAKER_GUNSHIP;
const BOLT: &str = names::LIGHTNING_BOLT;
/// An artifact creature that is 0/2.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
/// A creature that is 3/1.
const FLIER: &str = props::FLIER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A creature that is 1/4 and no artifact.
const TURTLE: &str = names::HORNED_TURTLE;
const EQUIPMENT: &str = props::EQUIPMENT.card;

const fn charged(card: &'static str, n: u8) -> Permanent {
    Permanent::new(card).counters(CounterKind::Charge, n)
}

/// "12+ | {G}, {T}: Add {G} for each creature you control.": a mana ability with a mana price
/// that a continuous effect gives pays for a spell, and only at the threshold.
const GRANTED_PRICED_MANA: &[Scenario] = &[
    Scenario::new("Evendo, Waking Haven at 12 counters turns one Forest into four mana")
        .interaction(&[names::JUGGERNAUT])
        .permanents(P0, &[charged(EVENDO, 12)])
        .battlefield(P0, &[names::FOREST, BEARS, BEARS, BEARS, THOPTER])
        .hand(P0, &[names::JUGGERNAUT])
        .actions(&[
            ME.casts(names::JUGGERNAUT),
            ME.tapped(EVENDO, 1),
            ME.tapped(names::FOREST, 1),
            Resolve,
            ME.controls(names::JUGGERNAUT, 1),
        ]),
    Scenario::new("Evendo, Waking Haven at 11 counters makes one green mana")
        .permanents(P0, &[charged(EVENDO, 11)])
        .battlefield(P0, &[names::FOREST, THOPTER, THOPTER, THOPTER, THOPTER])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            ME.tapped(EVENDO, 1),
            ME.tapped(names::FOREST, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// "12+ | {U}, {T}: Add {U} for each artifact you control.": artifacts that are no creatures
/// count, and other players' artifacts and creatures that are no artifacts do not.
const COUNTS_ARTIFACTS: &[Scenario] = &[
    Scenario::new("Uthros, Titanic Godcore at 12 counters adds blue mana for each artifact")
        .interaction(&[names::JUGGERNAUT])
        .permanents(P0, &[charged(UTHROS, 12)])
        .battlefield(P0, &[names::ISLAND, EQUIPMENT, EQUIPMENT, THOPTER, THOPTER])
        .hand(P0, &[names::JUGGERNAUT])
        .actions(&[
            ME.casts(names::JUGGERNAUT),
            ME.tapped(UTHROS, 1),
            Resolve,
            ME.controls(names::JUGGERNAUT, 1),
        ]),
    Scenario::new("Uthros, Titanic Godcore at 11 counters makes one blue mana")
        .interaction(&[names::JUGGERNAUT])
        .permanents(
            P0,
            &[
                charged(UTHROS, 11),
                Permanent::new(THOPTER).tapped(),
                Permanent::new(THOPTER).tapped(),
                Permanent::new(THOPTER).tapped(),
                Permanent::new(THOPTER).tapped(),
            ],
        )
        .battlefield(P0, &[names::ISLAND])
        .hand(P0, &[names::JUGGERNAUT, THOPTER])
        // Pass or the spell that costs {0}: two mana can't cast one for {4}.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// "Except it's legendary" ([CR 707.9b]): the token and what it copies have one name, and the
/// legend rule counts only the tokens.
///
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
const LEGENDARY_COPY: &[Scenario] = &[
    Scenario::new("Adagia, Windswept Bastion's legendary token stays beside the original")
        .permanents(P0, &[charged(ADAGIA, 12)])
        .battlefield(
            P0,
            &[
                EQUIPMENT,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.activates_granted(ADAGIA, 0),
            ME.tapped(names::PLAINS, 4),
            Resolve,
            ME.controls(EQUIPMENT, 2),
        ]),
    Scenario::new("A second token of Adagia, Windswept Bastion is put away by the legend rule")
        .permanents(P0, &[charged(ADAGIA, 12)])
        .battlefield(
            P0,
            &[
                EQUIPMENT,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.activates_granted(ADAGIA, 0),
            Resolve,
            ME.controls(EQUIPMENT, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates_granted(ADAGIA, 0),
            ME.targets(EQUIPMENT),
            Resolve,
            // One of the two legendary tokens to keep.
            ME.picks(EQUIPMENT),
            ME.controls(EQUIPMENT, 2),
        ]),
];

/// "Each creature you control with toughness greater than its power stations permanents using its
/// toughness rather than its power." It is asked as the ability resolves, of the creature as it
/// is or last was ([CR 608.2h]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const STATIONS_WITH_TOUGHNESS: &[Scenario] = &[
    Scenario::new("With Tapestry Warden a 0/2 stations with its toughness")
        .interaction(&[GUNSHIP])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, THOPTER])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            Resolve,
            ME.tapped(THOPTER, 1),
            ME.counters(GUNSHIP, CounterKind::Charge, 2),
            ME.pt(THOPTER, 0, 2),
        ]),
    // Two creatures can be tapped, so the player is asked which.
    Scenario::new("With Tapestry Warden the creature picked of two stations with its toughness")
        .interaction(&[TURTLE, GUNSHIP])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, TURTLE, BEARS])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            ME.picks(TURTLE),
            Resolve,
            ME.tapped(TURTLE, 1),
            ME.counters(GUNSHIP, CounterKind::Charge, 4),
        ]),
    Scenario::new("With Tapestry Warden a creature that is no artifact uses its toughness too")
        .interaction(&[GUNSHIP, TURTLE])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, TURTLE])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            Resolve,
            ME.counters(GUNSHIP, CounterKind::Charge, 4),
        ]),
    Scenario::new("With Tapestry Warden a 1/4 that is no artifact deals 4 combat damage")
        .interaction(&[TURTLE])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[TURTLE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TURTLE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("With Tapestry Warden a 3/1 still stations with its power")
        .interaction(&[GUNSHIP])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, FLIER])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            Resolve,
            ME.counters(GUNSHIP, CounterKind::Charge, 3),
        ]),
    Scenario::new("With Tapestry Warden a creature with equal stats stations with its power")
        .interaction(&[GUNSHIP])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, BEARS])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            Resolve,
            ME.counters(GUNSHIP, CounterKind::Charge, 2),
        ]),
    Scenario::new("A creature that died in response stations with its last known toughness")
        .interaction(&[GUNSHIP, BOLT])
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[GUNSHIP, THOPTER])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            THEM.casts(BOLT),
            THEM.targets(THOPTER),
            ME.has(Zone::Graveyard, THOPTER, 1),
            Resolve,
            ME.counters(GUNSHIP, CounterKind::Charge, 2),
        ]),
    Scenario::new("A creature stations with its power once Tapestry Warden has left")
        .interaction(&[GUNSHIP, BOLT])
        .permanents(
            P0,
            &[Permanent::new(WARDEN)
                .tapped()
                .counters(CounterKind::MinusOne, 1)],
        )
        .battlefield(P0, &[GUNSHIP, THOPTER])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(GUNSHIP, 1),
            THEM.casts(BOLT),
            THEM.targets(WARDEN),
            ME.has(Zone::Graveyard, WARDEN, 1),
            Resolve,
            ME.counters(GUNSHIP, CounterKind::Charge, 0),
        ]),
    Scenario::new("An opponent's creature stations with its power despite Tapestry Warden")
        .interaction(&[GUNSHIP])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WARDEN])
        .battlefield(P1, &[GUNSHIP, THOPTER])
        .actions(&[
            THEM.activates(GUNSHIP, 1),
            Resolve,
            THEM.counters(GUNSHIP, CounterKind::Charge, 0),
        ]),
    Scenario::new("With Tapestry Warden a 0/2 deals combat damage equal to its toughness")
        .permanents(P0, &[Permanent::new(WARDEN).tapped()])
        .battlefield(P0, &[THOPTER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THOPTER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
];

/// Attack with a Warmaker Gunship that is a creature, up to the second main phase.
const GUNSHIP_ATTACKS: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(GUNSHIP),
    advance_to(1, TurnStep::PostcombatMain),
];

/// "This ability costs {3} less to activate if you attacked with a Spacecraft this turn."
const ATTACKED_WITH: &[Scenario] = &[
    Scenario::new("Thaumaton Torpedo costs {3} less after attacking with a Spacecraft")
        .interaction(&[GUNSHIP])
        .permanents(P0, &[charged(GUNSHIP, 6)])
        .battlefield(
            P0,
            &[
                TORPEDO,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[EQUIPMENT])
        .actions(&[
            GUNSHIP_ATTACKS[0],
            GUNSHIP_ATTACKS[1],
            GUNSHIP_ATTACKS[2],
            GUNSHIP_ATTACKS[3],
            ME.activates(TORPEDO, 0),
            ME.targets(EQUIPMENT),
            ME.tapped(names::MOUNTAIN, 3),
            Resolve,
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
        ]),
    Scenario::new("Thaumaton Torpedo costs {6} with a Spacecraft that stayed home")
        .interaction(&[GUNSHIP])
        .permanents(P0, &[charged(GUNSHIP, 6)])
        .battlefield(
            P0,
            &[
                TORPEDO,
                FLIER,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[EQUIPMENT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(TORPEDO, 0),
            ME.targets(EQUIPMENT),
            ME.tapped(names::MOUNTAIN, 6),
            Resolve,
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
        ]),
    Scenario::new("A Spacecraft that attacked and then died still makes Thaumaton Torpedo cheaper")
        .interaction(&[GUNSHIP, BOLT])
        .permanents(P0, &[charged(GUNSHIP, 6)])
        .battlefield(
            P0,
            &[TORPEDO, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[EQUIPMENT, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            GUNSHIP_ATTACKS[0],
            GUNSHIP_ATTACKS[1],
            THEM.passes(),
            GUNSHIP_ATTACKS[2],
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(GUNSHIP),
            Resolve,
            ME.has(Zone::Graveyard, GUNSHIP, 1),
            GUNSHIP_ATTACKS[3],
            ME.activates(TORPEDO, 0),
            ME.targets(EQUIPMENT),
            ME.tapped(names::MOUNTAIN, 3),
            Resolve,
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
        ]),
    Scenario::new("An opponent's attack with a Spacecraft does not make Thaumaton Torpedo cheaper")
        .interaction(&[GUNSHIP])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                TORPEDO,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .permanents(P1, &[charged(GUNSHIP, 6)])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(GUNSHIP),
            ME.activates(TORPEDO, 0),
            ME.targets(GUNSHIP),
            advance_to(2, TurnStep::PostcombatMain),
            ME.tapped(names::MOUNTAIN, 6),
            THEM.has(Zone::Graveyard, GUNSHIP, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EVENDO, GRANTED_PRICED_MANA),
    (UTHROS, COUNTS_ARTIFACTS),
    (ADAGIA, LEGENDARY_COPY),
    (WARDEN, STATIONS_WITH_TOUGHNESS),
    (TORPEDO, ATTACKED_WITH),
];
