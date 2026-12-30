// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Terrain {U}{U}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! As this enchantment enters, choose two basic land types.
//! Basic lands of the first chosen type are the second chosen type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryTerrain
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::SecondBasicLandType,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Chosen(ChosenKind::BasicLandType),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::SecondBasicLandType,
                set: true,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TERRAIN: &str = Card::IllusionaryTerrain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("every basic land of the first type becomes the second, and no other land")
            .interaction(&[Card::Taiga])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Forest])
            .battlefield(P1, &[Card::Forest, Card::Taiga, Card::Plains])
            .hand(P0, &[TERRAIN])
            .actions(&[
                ME.casts(TERRAIN),
                Resolve,
                ME.chooses_named("Forest"),
                // The second type is another one.
                ME.deciding(DecisionKind::ChooseObject, 4),
                ME.chooses_named("Swamp"),
                ME.has_subtype(Card::Forest, Subtype::Swamp, true),
                ME.has_subtype(Card::Forest, Subtype::Forest, false),
                THEM.has_subtype(Card::Forest, Subtype::Swamp, true),
                THEM.has_subtype(Card::Taiga, Subtype::Forest, true),
                THEM.has_subtype(Card::Taiga, Subtype::Swamp, false),
                THEM.has_subtype(Card::Plains, Subtype::Plains, true),
            ]),
        // The Forest has lost "{T}: Add {G}" and has "{T}: Add {B}" (see CR 305.7).
        Scenario::new("a land makes the mana of its new type")
            .interaction(&[Card::DarkRitual])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Forest])
            .hand(P0, &[TERRAIN, Card::DarkRitual])
            .actions(&[
                ME.casts(TERRAIN),
                Resolve,
                ME.chooses_named("Forest"),
                ME.chooses_named("Swamp"),
                ME.casts(Card::DarkRitual),
                Resolve,
                ME.mana(ManaColor::Black, 3),
            ]),
        // Ruling: "Will not add or remove the supertype snow to or from a land."
        Scenario::new("a snow land stays snow")
            .interaction(&[Card::Avalanche])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::SnowCoveredForest])
            .hand(P0, &[TERRAIN, Card::Avalanche])
            .actions(&[
                ME.casts(TERRAIN),
                Resolve,
                ME.chooses_named("Forest"),
                ME.chooses_named("Island"),
                THEM.has_subtype(Card::SnowCoveredForest, Subtype::Island, true),
                ME.casts(Card::Avalanche),
                ME.x(1),
                Resolve,
                THEM.has(Zone::Graveyard, Card::SnowCoveredForest, 1),
            ]),
        Scenario::new("a second one applies to the lands that the first one changed")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Forest,
                ],
            )
            .hand(P0, &[TERRAIN, TERRAIN])
            .actions(&[
                ME.casts(TERRAIN),
                Resolve,
                ME.chooses_named("Forest"),
                ME.chooses_named("Swamp"),
                ME.casts(TERRAIN),
                Resolve,
                ME.chooses_named("Swamp"),
                ME.chooses_named("Plains"),
                ME.has_subtype(Card::Forest, Subtype::Plains, true),
            ]),
    ];
}
