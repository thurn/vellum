// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Suitcase {1}
//! Artifact
//!
//! When this artifact enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {3}: This artifact becomes a 3/3 Construct artifact creature with flying until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronSuitcase
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::AddSubtype(Subtype::Construct),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
