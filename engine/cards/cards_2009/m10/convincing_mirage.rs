// Generated from the card store by `just card header`: notes go below the end marker.
//! Convincing Mirage {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! As this Aura enters, choose a basic land type.
//! Enchanted land is the chosen type.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConvincingMirage
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::BasicLandType,
                set: true,
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIRAGE: &str = Card::ConvincingMirage;
    const VOLCANIC: &str = Card::VolcanicIsland;
    const MOTHER: &str = Card::MotherOfRunes;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: the enchanted land loses its existing land types and printed abilities and
        // gains the mana ability of the chosen basic land type.
        Scenario::new("Convincing Mirage turns Volcanic Island into a Plains")
            .interaction(&[VOLCANIC, MOTHER])
            .battlefield(P0, &[Card::Island, Card::Island, VOLCANIC])
            .hand(P0, &[MIRAGE, MOTHER])
            .actions(&[
                ME.casts(MIRAGE),
                ME.targets(VOLCANIC),
                Resolve,
                ME.chooses_named("Plains"),
                ME.casts(MOTHER),
                Resolve,
                ME.controls(MOTHER, 1),
            ]),
    ];
}
