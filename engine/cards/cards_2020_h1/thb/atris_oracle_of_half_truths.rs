// Generated from the card store by `just card header`: notes go below the end marker.
//! Atris, Oracle of Half-Truths {2}{U}{B}
//! Legendary Creature — Human Advisor, 3/2
//!
//! Menace
//! When Atris enters, target opponent looks at the top three cards of your library and separates
//! them into a face-down pile and a face-up pile. Put one pile into your hand and the other into
//! your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPLIT: Effect = Effect::Dig {
    player: you(),
    library: None,
    look: Amount::Fixed(3),
    take: Taken::SeparatedBy {
        separator: &target_player(),
    },
    top: 0,
    top_optional: false,
    rest: LibraryRest::Graveyard,
};

pub static CARD: CardDef = Printed::AtrisOracleOfHalfTruths
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&SPLIT).target(&const { TargetSpec::opponent() })])
    .card();
