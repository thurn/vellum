// Generated from the card store by `just card header`: notes go below the end marker.
//! Gingerbread Cabin
//! Land — Forest
//!
//! ({T}: Add {G}.)
//! This land enters tapped unless you control three or more other Forests.
//! When this land enters untapped, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 3744f6e8bc85, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::GingerbreadCabin
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            3,
            &Filter::Subtype(Subtype::Forest),
        )),
        Ability::triggered(&Trigger::ENTERS_UNTAPPED).effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
