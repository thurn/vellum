// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojutai Monument {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
//! {4}{W}{U}: This artifact becomes a 4/4 white and blue Dragon artifact creature with flying until
//! end of turn.
// End of the generated card header.
// Provisional (unread c80ef1c8bace, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OjutaiMonument
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{4}{W}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
