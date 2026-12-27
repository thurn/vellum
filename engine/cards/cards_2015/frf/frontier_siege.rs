// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Siege {3}{G}
//! Enchantment
//!
//! As this enchantment enters, choose Khans or Dragons.
//! • Khans — At the beginning of each of your main phases, add {G}{G}.
//! • Dragons — Whenever a creature you control with flying enters, you may have it fight target
//! creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::FrontierSiege
    .anchors(&["Khans", "Dragons"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::main_phase(Players::You))
            .effect(&add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(2)))
            .anchored(0),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                creature(),
                yours(),
                Filter::Keywords(Keywords::FLYING),
            ])),
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ])))
        .effect(&may(you(), &fight(Objects::TriggeredOn, target())))
        .anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::FrontierSiege;
    const FLIER: &str = Prop::Flier;
    const CREATURE: &str = Prop::Vanilla;
    const ASSAULT: &str = Card::RelentlessAssault;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;

    const FIGHT: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, PLAINS, PLAINS, PLAINS],
        )
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[SIEGE, FLIER]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Frontier Siege with Khans adds mana in each of your main phases")
            .interaction(&[ASSAULT])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[SIEGE, ASSAULT])
            .library(P0, &[FOREST; 3])
            .library(P1, &[FOREST; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Khans"),
                advance_to(1, TurnStep::PostcombatMain),
                Resolve,
                ME.mana(ManaColor::Green, 2),
                advance_to(2, TurnStep::PostcombatMain),
                stack(0),
                ME.mana(ManaColor::Green, 0),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.mana(ManaColor::Green, 2),
                ME.casts(ASSAULT),
                Resolve,
                advance_to(3, TurnStep::PostcombatMain),
                Resolve,
                ME.mana(ManaColor::Green, 2),
            ]),
        FIGHT
            .titled("Frontier Siege with Dragons has a flier fight and adds no mana")
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                ME.casts(FLIER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, FLIER, 1),
                THEM.has(Zone::Graveyard, CREATURE, 1),
            ]),
        FIGHT
            .titled("Declining the Frontier Siege fight leaves both creatures")
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                ME.casts(FLIER),
                Resolve,
                Resolve,
                ME.no(),
                ME.controls(FLIER, 1),
                THEM.controls(CREATURE, 1),
                advance_to(1, TurnStep::PostcombatMain),
                stack(0),
                ME.mana(ManaColor::Green, 0),
            ]),
    ];
}
