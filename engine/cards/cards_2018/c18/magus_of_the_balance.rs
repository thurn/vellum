// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Balance {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! {4}{W}, {T}, Sacrifice this creature: Each player chooses a number of lands they control equal
//! to the number of lands controlled by the player who controls the fewest, then sacrifices the
//! rest. Players discard cards and sacrifice creatures the same way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheBalance
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&balance_discarding_first())])
    .card();
