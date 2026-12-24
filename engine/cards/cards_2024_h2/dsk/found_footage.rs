// Generated from the card store by `just card header`: notes go below the end marker.
//! Found Footage {1}
//! Artifact — Clue
//!
//! You may look at face-down creatures your opponents control any time.
//! {2}, Sacrifice this artifact: Surveil 2, then draw a card. (To surveil 2, look at the top two
//! cards of your library, then put any number of them into your graveyard and the rest on top of
//! your library in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundFootage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .effect(&sequence(&[surveil(you(), 2), draw(you(), 1)])),
    ])
    .card();
