// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Ashes {2}{B}{B}
//! Instant
//!
//! Exile target creature. If it had mana value 3 or less, surveil 2. (Look at the top two cards of
//! your library, then put any number of them into your graveyard and the rest on top of your
//! library in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumingAshes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(3),
                ),
                &surveil(you(), 2),
            ),
        ]))])
    .card();
