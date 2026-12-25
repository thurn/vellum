// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Marsh
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {B} or {R}. This land doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (unread 7b2a20c3d25d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderMarsh
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_1100,
                        amount: 1,
                    },
                ),
                skip_next_untap(this()),
            ]),
        ),
    ])
    .card();
