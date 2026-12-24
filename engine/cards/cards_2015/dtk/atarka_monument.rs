// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka Monument {3}
//! Artifact
//!
//! {T}: Add {R} or {G}.
//! {4}{R}{G}: This artifact becomes a 4/4 red and green Dragon artifact creature with flying until
//! end of turn.
// End of the generated card header.
// Provisional (unread fb2f2efb5260, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtarkaMonument
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{4}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::RED.union(Colors::GREEN)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
