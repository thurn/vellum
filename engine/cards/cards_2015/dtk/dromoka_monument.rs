// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromoka Monument {3}
//! Artifact
//!
//! {T}: Add {G} or {W}.
//! {4}{G}{W}: This artifact becomes a 4/4 green and white Dragon artifact creature with flying
//! until end of turn.
// End of the generated card header.
// Provisional (unread 036ac88a95bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromokaMonument
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{4}{G}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
