// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Totem {3}
//! Artifact
//!
//! {T}: Add {W}.
//! {1}{W}{W}: This artifact becomes a 2/2 white Spirit artifact creature with flying and first
//! strike until end of turn.
// End of the generated card header.
// Provisional (unread b777eb083cf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::mana(mana("{1}{W}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::WHITE),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Spirit),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
