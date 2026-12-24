// Generated from the card store by `just card header`: notes go below the end marker.
//! The Key to the Vault {1}{U}
//! Legendary Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, look at that many cards from the top
//! of your library. You may exile a nonland card from among them. Put the rest on the bottom of
//! your library in a random order. You may cast the exiled card without paying its mana cost.
//! Equip {2}{U}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const EXILE_A_NONLAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: nonland(),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::TheKeyToTheVault
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: None,
                look: carried(),
                take: Taken::Choose(&EXILE_A_NONLAND),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Random),
            },
            may_cast_free(you(), those()),
        ])),
        Ability::equip(mana("{2}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
