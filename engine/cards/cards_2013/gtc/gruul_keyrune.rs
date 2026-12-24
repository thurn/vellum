// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Keyrune {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
//! {R}{G}: This artifact becomes a 3/2 red and green Beast artifact creature with trample until end
//! of turn.
// End of the generated card header.
// Provisional (unread 9b77e34f1d28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                Modification::SetColors(Colors::RED.union(Colors::GREEN)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Beast),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
