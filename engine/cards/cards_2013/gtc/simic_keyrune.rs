// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Keyrune {3}
//! Artifact
//!
//! {T}: Add {G} or {U}.
//! {G}{U}: This artifact becomes a 2/3 green and blue Crab artifact creature with hexproof until
//! end of turn. (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread fd5b42c5e336, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{G}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::HEXPROOF),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Crab),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
