// Generated from the card store by `just card header`: notes go below the end marker.
//! Outpost Siege {3}{R}
//! Enchantment
//!
//! As this enchantment enters, choose Khans or Dragons.
//! • Khans — At the beginning of your upkeep, exile the top card of your library. Until end of
//! turn, you may play that card.
//! • Dragons — Whenever a creature you control leaves the battlefield, this enchantment deals 1
//! damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::OutpostSiege
    .anchors(&["Khans", "Dragons"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]))
            .anchored(0),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Leaves,
            Subject::A(creature_you_control()),
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))
        .anchored(1),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::OutpostSiege;
    const CREATURE: &str = Prop::Vanilla;
    const FODDER: &str = Card::DragonFodder;
    const GOBLIN: &str = "Goblin Token";
    const ROD: &str = Card::RodOfRuin;
    const DISENCHANT: &str = Card::Disenchant;
    const MOUNTAIN: &str = Card::Mountain;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;
    const ISLAND: &str = Card::Island;
    const UNSUMMON: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The exiled card may be played after Outpost Siege has left")
            .interaction(&[DISENCHANT])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
            .hand(P0, &[SIEGE, DISENCHANT])
            .library(P0, &[SWAMP, PLAINS])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Khans"),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Exile, SWAMP, 1),
                ME.casts(DISENCHANT),
                Resolve,
                ME.has(Zone::Graveyard, SIEGE, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(SWAMP),
                ME.controls(SWAMP, 1),
            ]),
        Scenario::new("Each creature of yours that leaves, token or card, deals 1 damage")
            .interaction(&[FODDER, ROD, UNSUMMON])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                    MOUNTAIN, ROD, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, CREATURE,
                ],
            )
            .battlefield(P1, &[CREATURE])
            .hand(P0, &[SIEGE, FODDER, UNSUMMON])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                ME.casts(FODDER),
                Resolve,
                ME.activates(ROD, 0),
                ME.targets(GOBLIN),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                ME.casts(UNSUMMON),
                ME.targets(CREATURE),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                THEM.controls(CREATURE, 1),
            ]),
    ];
}
