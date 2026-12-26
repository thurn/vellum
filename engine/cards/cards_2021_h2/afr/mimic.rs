// Generated from the card store by `just card header`: notes go below the end marker.
//! Mimic {2}
//! Artifact — Treasure
//!
//! {T}, Sacrifice this artifact: Add one mana of any color.
//! {2}: This artifact becomes a Shapeshifter artifact creature with base power and toughness 3/3
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mimic
    .abilities(&[
        Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Shapeshifter),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
