// Generated from the card store by `just card header`: notes go below the end marker.
//! Terraformer {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! {1}: Choose a basic land type. Each land you control becomes that type until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terraformer
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&sequence(&[
            choose_value(you(), ChosenKind::BasicLandType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TERRAFORMER: &str = Card::Terraformer;
    const VOLCANIC: &str = Card::VolcanicIsland;
    const MOTHER: &str = Card::MotherOfRunes;

    pub const SCENARIOS: &[Scenario] = &[
        // Rulings: each land loses its land types and the mana abilities they gave, and gains
        // those of the chosen type. It keeps its name.
        Scenario::new("Terraformer turns each land you control into a Plains until end of turn")
            .interaction(&[VOLCANIC, MOTHER])
            .battlefield(P0, &[Card::Forest, VOLCANIC])
            .permanents(P0, &[Permanent::new(TERRAFORMER).tapped()])
            .battlefield(P1, &[Card::Swamp])
            .hand(P0, &[MOTHER])
            .actions(&[
                ME.activates(TERRAFORMER, 0),
                Resolve,
                ME.chooses_named("Plains"),
                ME.controls(VOLCANIC, 1),
                ME.has_subtype(VOLCANIC, Subtype::Plains, true),
                ME.has_subtype(VOLCANIC, Subtype::Island, false),
                ME.has_subtype(Card::Forest, Subtype::Forest, false),
                THEM.has_subtype(Card::Swamp, Subtype::Swamp, true),
                ME.casts(MOTHER),
                Resolve,
                ME.controls(MOTHER, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.has_subtype(VOLCANIC, Subtype::Plains, false),
                ME.has_subtype(VOLCANIC, Subtype::Island, true),
            ]),
    ];
}
