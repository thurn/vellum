// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonework Packbeast {2}
//! Artifact Creature — Beast, 2/1
//!
//! Stonework Packbeast is also a Cleric, Rogue, Warrior, and Wizard.
//! {2}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneworkPackbeast
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Cleric),
                Modification::AddSubtype(Subtype::Rogue),
                Modification::AddSubtype(Subtype::Warrior),
                Modification::AddSubtype(Subtype::Wizard),
            ],
        })
        .everywhere(),
        Ability::mana(Cost::mana(mana("{2}")), ManaSet::any_color(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PACKBEAST: &str = Card::StoneworkPackbeast;

    pub const SCENARIOS: &[Scenario] = &[
        // Destroying a Cleric finds it on the battlefield.
        Scenario::new("Stonework Packbeast is a Cleric on the battlefield")
            .interaction(&[Card::MiseryCharm])
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[Card::MiseryCharm])
            .battlefield(P1, &[PACKBEAST])
            .actions(&[
                THEM.has_subtype(PACKBEAST, Subtype::Wizard, true),
                ME.casts(Card::MiseryCharm),
                ME.chooses_form(0),
                Resolve,
                THEM.has(Zone::Graveyard, PACKBEAST, 1),
            ]),
        // It is a Cleric card in a graveyard too.
        Scenario::new("Stonework Packbeast is a Cleric card in a graveyard")
            .interaction(&[Card::MiseryCharm])
            .battlefield(P0, &[Card::Swamp])
            .hand(P0, &[Card::MiseryCharm])
            .graveyard(P0, &[PACKBEAST])
            .actions(&[
                ME.casts(Card::MiseryCharm),
                ME.chooses_form(1),
                Resolve,
                ME.has(Zone::Hand, PACKBEAST, 1),
            ]),
        // Cast from a hand it is a Rogue spell, which Frogtosser Banneret makes cost {1}: one
        // Swamp pays for it.
        Scenario::new("Stonework Packbeast is a Rogue card in a hand")
            .interaction(&[Card::FrogtosserBanneret])
            .battlefield(P0, &[Card::FrogtosserBanneret, Card::Swamp])
            .hand(P0, &[PACKBEAST])
            .actions(&[ME.casts(PACKBEAST), Resolve, ME.controls(PACKBEAST, 1)]),
    ];
}
