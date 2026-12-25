// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinecrest Ridge
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {R} or {G}. This land doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (unread c02db19c06ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinecrestRidge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b01_1000,
                        amount: 1,
                    },
                ),
                skip_next_untap(this()),
            ]),
        ),
    ])
    .card();
