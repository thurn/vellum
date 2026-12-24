// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Keyrune {3}
//! Artifact
//!
//! {T}: Add {W} or {B}.
//! {W}{B}: This artifact becomes a 1/4 white and black Thrull artifact creature with lifelink until
//! end of turn.
// End of the generated card header.
// Provisional (unread a43ec4d381dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{W}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(4)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLACK)),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Thrull),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
