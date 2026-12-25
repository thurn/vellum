//! A card put onto the battlefield as a creature in addition to its other types, with X counters
//! ([CR 205.1b]): "all the object’s prior card types, supertypes, and subtypes are retained".
//!
//! [CR 205.1b]: https://yawgatog.com/resources/magic-rules/#R2051b

use vellum_card::{CounterKind, Subtype};
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const AWAKENING: &str = names::ABUELOS_AWAKENING;
const SCIMITAR: &str = props::EQUIPMENT.card;
const COPTER: &str = names::SMUGGLERS_COPTER;
const TREMORS: &str = names::IMPACT_TREMORS;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const TRISKELION: &str = names::TRISKELION;
const PACIFISM: &str = names::PACIFISM;
const BEAR: &str = props::GREEN_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

const PLUS: CounterKind = CounterKind::PlusOne;

/// "Return target artifact or non-Aura enchantment card from your graveyard to the battlefield
/// with X additional +1/+1 counters on it. It's a 1/1 Spirit creature with flying in addition to
/// its other types."
const AS_A_SPIRIT: &[Scenario] = &[
    // CR 301.5c: "An Equipment that's also a creature can't equip a creature unless that
    // Equipment has reconfigure".
    Scenario::new("With X of 0 an Equipment returns as a 1/1 that can't be attached")
        .battlefield(P0, &[BEAR, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[SCIMITAR])
        .hand(P0, &[AWAKENING])
        .actions(&[
            ME.casts(AWAKENING),
            ME.x(0),
            Resolve,
            ME.pt(SCIMITAR, 1, 1),
            ME.counters(SCIMITAR, PLUS, 0),
            ME.has_subtype(SCIMITAR, Subtype::Spirit, true),
            ME.has_subtype(SCIMITAR, Subtype::Equipment, true),
            ME.activates(SCIMITAR, 1),
            ME.targets(BEAR),
            Resolve,
            ME.pt(BEAR, 2, 2),
        ]),
    Scenario::new("An enchantment returned as a creature is a creature entering")
        .interaction(&[TREMORS, ANTHEM, PACIFISM])
        .battlefield(
            P0,
            &[TREMORS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .graveyard(P0, &[ANTHEM, PACIFISM])
        .hand(P0, &[AWAKENING])
        .actions(&[
            ME.casts(AWAKENING),
            ME.x(2),
            Resolve,
            Resolve,
            THEM.life(19),
            ME.counters(ANTHEM, PLUS, 2),
            ME.pt(ANTHEM, 4, 4),
        ]),
    Scenario::new("A Vehicle returned as a creature needs no crew until it leaves")
        .interaction(&[COPTER, names::UNSUMMON])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[COPTER])
        .hand(P0, &[AWAKENING, names::UNSUMMON])
        .actions(&[
            ME.casts(AWAKENING),
            ME.x(1),
            Resolve,
            ME.creature(COPTER, true),
            ME.pt(COPTER, 2, 2),
            ME.has_subtype(COPTER, Subtype::Vehicle, true),
            ME.casts(names::UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, COPTER, 1),
            ME.casts(COPTER),
            Resolve,
            ME.creature(COPTER, false),
            ME.has_subtype(COPTER, Subtype::Spirit, false),
        ]),
    Scenario::new("X counters are added to those the card enters with")
        .interaction(&[TRISKELION])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[TRISKELION])
        .hand(P0, &[AWAKENING])
        .actions(&[
            ME.casts(AWAKENING),
            ME.x(1),
            Resolve,
            ME.counters(TRISKELION, PLUS, 4),
            ME.pt(TRISKELION, 5, 5),
        ]),
];

/// This module's scenarios by the card that returns the other, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(AWAKENING, AS_A_SPIRIT)];
