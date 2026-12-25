// Generated from the card store by `just card header`: notes go below the end marker.
//! Copycrook {2}{U}{U}
//! Creature — Shapeshifter Rogue, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! "Whenever this creature attacks, it connives." (Draw a card, then discard a card. If you
//! discarded a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Copycrook
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &creature(),
        Some(ExceptIx::new(0)),
    ))])
    .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&connives(Objects::This))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
