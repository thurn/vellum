// Generated from the card store by `just card header`: notes go below the end marker.
//! Timeless Lotus {5}
//! Legendary Artifact
//!
//! Timeless Lotus enters tapped.
//! {T}: Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (unread 27853f5a2918, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimelessLotus
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::TAP,
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        ),
    ])
    .card();
