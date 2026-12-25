// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorched Geyser
//! Land — Island Mountain
//!
//! ({T}: Add {U} or {R}.)
//! This land enters tapped unless you control two or more basic lands.
// End of the generated card header.
// Provisional (unread e0d015b49529, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchedGeyser
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            2,
            &Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )),
    ])
    .card();
