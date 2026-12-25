//! Permanents that become Treasures for as long as what changed them remains ([CR 205.1a],
//! [CR 611.2b]): they lose their other types and abilities and have the one they are given.
//!
//! [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b

use vellum_card::Subtype;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

/// "For each player, choose up to one other target artifact or creature that player controls."
const LARCENIST: &str = names::KITESAIL_LARCENIST;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
/// "Return target creature to its owner's hand."
const BOUNCE: &str = names::UNSUMMON;
const BLADE: &str = props::EQUIPMENT.card;
const RELIC: &str = props::ARTIFACT.card;
const ELVES: &str = names::LLANOWAR_ELVES;
const ISLAND: &str = names::ISLAND;

const TREASURES: &[Scenario] = &[
    Scenario::new("an opponent's creature becomes a Treasure and is no creature")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, RELIC])
        .battlefield(P1, &[SPIRIT])
        .hand(P0, &[LARCENIST])
        .actions(&[
            ME.casts(LARCENIST),
            Resolve,
            ME.target_count(2),
            ME.targets(RELIC),
            Resolve,
            THEM.creature(SPIRIT, false),
            THEM.has_subtype(SPIRIT, Subtype::Treasure, true),
            THEM.has_subtype(SPIRIT, Subtype::Spirit, false),
        ]),
    // The Island and the one green mana pay for the Bears. An Equipment is none any more
    // (CR 205.1a: the new subtypes replace those of the set they are from).
    Scenario::new("one of your own becomes a Treasure that adds any color and is sacrificed")
        .interaction(&[ELVES])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BLADE])
        .battlefield(P1, &[ELVES])
        .hand(P0, &[LARCENIST, BEARS])
        .actions(&[
            ME.casts(LARCENIST),
            Resolve,
            ME.target_count(2),
            ME.targets(BLADE),
            Resolve,
            THEM.creature(ELVES, false),
            ME.has_subtype(BLADE, Subtype::Treasure, true),
            ME.has_subtype(BLADE, Subtype::Equipment, false),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, BLADE, 1),
        ]),
    Scenario::new("the permanent is itself again once what changed it has left")
        .interaction(&[BOUNCE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, RELIC])
        .battlefield(P1, &[SPIRIT])
        .hand(P0, &[LARCENIST, BOUNCE])
        .actions(&[
            ME.casts(LARCENIST),
            Resolve,
            ME.target_count(2),
            ME.targets(RELIC),
            Resolve,
            THEM.creature(SPIRIT, false),
            // The one creature left is the only target.
            ME.casts(BOUNCE),
            Resolve,
            THEM.creature(SPIRIT, true),
            THEM.pt(SPIRIT, 3, 1),
            THEM.has_subtype(SPIRIT, Subtype::Treasure, false),
        ]),
    // See CR 611.2b: "If the 'for as long as' duration never starts ... the effect does nothing."
    Scenario::new("nothing becomes a Treasure if what would change it has left first")
        .interaction(&[BOUNCE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, RELIC])
        .battlefield(P1, &[SPIRIT])
        .hand(P0, &[LARCENIST, BOUNCE])
        .actions(&[
            ME.casts(LARCENIST),
            Resolve,
            ME.target_count(2),
            ME.targets(RELIC),
            ME.casts(BOUNCE),
            ME.targets(LARCENIST),
            Resolve,
            stack(1),
            Resolve,
            THEM.creature(SPIRIT, true),
            THEM.has_subtype(SPIRIT, Subtype::Treasure, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LARCENIST, TREASURES)];
