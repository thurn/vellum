// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythos of Nethroi {2}{B}
//! Instant
//!
//! Destroy target nonland permanent if it's a creature or if {G}{W} was spent to cast this spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythosOfNethroi
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&if_then(
            Condition::Any(&[
                Condition::Is(target(), creature()),
                Condition::SpentMana(mana("{G}{W}")),
            ]),
            &destroy(target()),
        ))])
    .card();
