// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeoneer's Pack {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {2}, {T}, Sacrifice this artifact: You take the initiative, gain 3 life, draw a card, and create
//! a Treasure token. Activate only as a sorcery. (A Treasure token is an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DungeoneersPack
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&sequence(&[
                take_initiative(you()),
                gain_life(you(), 3),
                draw(you(), 1),
                create_tokens(you(), &TREASURE, 1),
            ])),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
        &TREASURE,
    ]);
