// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudcrest Lake
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W} or {U}. This land doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (unread 926de9460db6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudcrestLake
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0011,
                        amount: 1,
                    },
                ),
                skip_next_untap(this()),
            ]),
        ),
    ])
    .card();
