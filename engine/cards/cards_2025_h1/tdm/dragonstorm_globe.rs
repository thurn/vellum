// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonstorm Globe {3}
//! Artifact
//!
//! Each Dragon you control enters with an additional +1/+1 counter on it.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonstormGlobe
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
