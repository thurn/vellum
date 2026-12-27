// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Keyrune {3}
//! Artifact
//!
//! {T}: Add {R} or {W}.
//! {R}{W}: This artifact becomes a 1/1 red and white Soldier artifact creature with double strike
//! until end of turn. (It deals both first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (unread e92846bf7f9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{R}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetColors(Colors::RED.union(Colors::WHITE)),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Soldier),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
