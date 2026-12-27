// Generated from the card store by `just card header`: notes go below the end marker.
//! Palace Siege {3}{B}{B}
//! Enchantment
//!
//! As this enchantment enters, choose Khans or Dragons.
//! • Khans — At the beginning of your upkeep, return target creature card from your graveyard to
//! your hand.
//! • Dragons — At the beginning of your upkeep, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PalaceSiege
    .anchors(&["Khans", "Dragons"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ])))
            .effect(&return_to_hand(target()))
            .anchored(0),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
            ]))
            .anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::PalaceSiege;
    const CREATURE: &str = Prop::Vanilla;
    const CONFISCATE: &str = Card::Confiscate;
    const SWAMP: &str = Card::Swamp;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Palace Siege with Khans returns your creature card only")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[SIEGE])
            .graveyard(P0, &[CREATURE])
            .graveyard(P1, &[CREATURE])
            .library(P0, &[SWAMP; 3])
            .library(P1, &[SWAMP; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Khans"),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Hand, CREATURE, 1),
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.life(20),
            ]),
        Scenario::new("Palace Siege with Dragons drains two from each opponent once")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[SIEGE])
            .library(P0, &[SWAMP; 3])
            .library(P1, &[SWAMP; 3])
            .library(P2, &[SWAMP; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(3, TurnStep::PrecombatMain),
                ME.life(20),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                THEM.life(18),
                Player(P2).life(18),
                ME.life(22),
            ]),
        Scenario::new("A stolen Palace Siege drains its old controller")
            .interaction(&[CONFISCATE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SIEGE])
            .hand(P1, &[CONFISCATE])
            .library(P0, &[SWAMP; 3])
            .library(P1, &[SWAMP; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CONFISCATE),
                THEM.targets(SIEGE),
                Resolve,
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.life(18),
                THEM.life(22),
            ]),
    ];
}
