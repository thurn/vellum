// Generated from the card store by `just card header`: notes go below the end marker.
//! Personal Sanctuary {2}{W}
//! Enchantment
//!
//! During your turn, prevent all damage that would be dealt to you.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PersonalSanctuary
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_to(Players::You))
            .only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
