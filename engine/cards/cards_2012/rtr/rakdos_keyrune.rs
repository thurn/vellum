// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Keyrune {3}
//! Artifact
//!
//! {T}: Add {B} or {R}.
//! {B}{R}: This artifact becomes a 3/1 black and red Devil artifact creature with first strike
//! until end of turn.
// End of the generated card header.
// Provisional (unread b4d2bfdc2039, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLACK.union(Colors::RED)),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Devil),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
