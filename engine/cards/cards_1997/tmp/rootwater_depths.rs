// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Depths
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {U} or {B}. This land doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (unread aca553689174, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterDepths
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(
                    you(),
                    ManaSet {
                        colors: 0b00_0110,
                        amount: 1,
                    },
                ),
                skip_next_untap(this()),
            ]),
        ),
    ])
    .card();
