// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Keyrune {3}
//! Artifact
//!
//! {T}: Add {B} or {G}.
//! {B}{G}: This artifact becomes a 2/2 black and green Insect artifact creature with deathtouch
//! until end of turn.
// End of the generated card header.
// Provisional (unread f69c6683e89f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{B}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::BLACK.union(Colors::GREEN)),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Insect),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
