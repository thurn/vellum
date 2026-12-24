// Generated from the card store by `just card header`: notes go below the end marker.
//! Fountain of Ichor {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {3}: This artifact becomes a 3/3 Dinosaur artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread a01b07ab28f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FountainOfIchor
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dinosaur),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
