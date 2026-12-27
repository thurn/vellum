// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Keyrune {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
//! {G}{W}: This artifact becomes a 3/3 green and white Wolf artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread 7dd5817fbba3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{G}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Wolf),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
