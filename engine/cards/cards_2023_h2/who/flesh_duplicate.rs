// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh Duplicate {U}{U}
//! Creature — Shapeshifter Rebel, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it has
//! vanishing 3 if that creature doesn't have vanishing. (A permanent with vanishing 3 enters with
//! three time counters on it. At the beginning of your upkeep, remove a time counter from it. When
//! the last is removed, sacrifice it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshDuplicate
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy_gaining(
        &Filter::Types(Types::CREATURE),
        ExceptIx::new(0),
        CounterKeyword::Vanishing,
    ))])
    .excepts(&[CopyException(&[
        CopyChange::Has(GrantIx::new(0)),
        CopyChange::Has(GrantIx::new(1)),
        CopyChange::Has(GrantIx::new(2)),
    ])])
    .grants(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
    ])
    .card();
