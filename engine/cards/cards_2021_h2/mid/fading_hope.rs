// Generated from the card store by `just card header`: notes go below the end marker.
//! Fading Hope {U}
//! Instant
//!
//! Return target creature to its owner's hand. If its mana value was 3 or less, scry 1. (Look at
//! the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FadingHope
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(3),
                ),
                &scry(you(), 1),
            ),
        ]))])
    .card();
