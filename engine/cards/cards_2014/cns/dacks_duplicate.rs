// Generated from the card store by `just card header`: notes go below the end marker.
//! Dack's Duplicate {2}{U}{R}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! haste and dethrone. (Whenever it attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DacksDuplicate
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::DETHRONE])
    .card();
