// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Emergence {1}{R}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Enchanted land is a 3/3 red Spirit creature with haste. It's still a land.
//! If enchanted land would be destroyed, instead sacrifice this Aura and that land gains
//! indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CracklingEmergence
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::RED),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::replacing(&Replacement::if_destroyed(Objects::AttachedTo)).effect(&sequence(&[
            sacrifice(this()),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EMERGENCE: &str = Card::CracklingEmergence;
    const HARMONIOUS: &str = Card::HarmoniousEmergence;
    const BOLT: &str = Card::LightningBolt;
    const RAIN: &str = Card::StoneRain;
    const LAND: &str = Card::Island;
    const SOURCES: &[&str] = &[
        LAND,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Crackling Emergence is sacrificed for its land, indestructible for the turn",
        )
        .interaction(&[BOLT, RAIN])
        .battlefield(P0, SOURCES)
        .hand(P0, &[EMERGENCE, BOLT, RAIN, RAIN])
        .library(P0, &[Card::Mountain; 2])
        .library(P1, &[Card::Mountain; 2])
        .actions(&[
            ME.casts(EMERGENCE),
            ME.targets(LAND),
            Resolve,
            ME.pt(LAND, 3, 3),
            ME.casts(BOLT),
            ME.targets(LAND),
            Resolve,
            ME.controls(LAND, 1),
            ME.creature(LAND, false),
            ME.has(Zone::Graveyard, EMERGENCE, 1),
            ME.casts(RAIN),
            ME.targets(LAND),
            Resolve,
            ME.controls(LAND, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(RAIN),
            ME.targets(LAND),
            Resolve,
            ME.controls(LAND, 0),
        ]),
        Scenario::new("Its controller chooses which of two Emergences saves a land")
            .interaction(&[RAIN, HARMONIOUS])
            .battlefield(P0, SOURCES)
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[EMERGENCE, HARMONIOUS])
            .hand(P1, &[RAIN])
            .library(P0, &[Card::Mountain; 2])
            .library(P1, &[Card::Mountain; 2])
            .actions(&[
                ME.casts(EMERGENCE),
                ME.targets(LAND),
                Resolve,
                ME.casts(HARMONIOUS),
                ME.targets(LAND),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(RAIN),
                THEM.targets(LAND),
                Resolve,
                ME.picks(EMERGENCE),
                ME.has(Zone::Graveyard, EMERGENCE, 1),
                ME.controls(HARMONIOUS, 1),
                ME.pt(LAND, 4, 5),
            ]),
    ];
}
