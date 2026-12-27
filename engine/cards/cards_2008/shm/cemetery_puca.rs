// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Puca {1}{U/B}{U/B}
//! Creature — Shapeshifter, 1/2
//!
//! Whenever a creature dies, you may pay {1}. If you do, this creature becomes a copy of that
//! creature, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BECOME: Ability = Ability::triggered(
    &const {
        Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
        )
    },
)
.effect(&sequence(&[
    may_pay(you(), mana("{1}")),
    if_then(
        if_you_do(),
        &become_copy_except(this(), Objects::TriggeredOn, ExceptIx::new(0)),
    ),
]));

pub static CARD: CardDef = Printed::CemeteryPuca
    .abilities(&[BECOME])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[BECOME])
    .card();
