// Generated from the card store by `just card header`: notes go below the end marker.
//! Verazol, the Split Current {X}{G}{U}
//! Legendary Creature — Serpent, 0/0
//!
//! Verazol enters with a +1/+1 counter on it for each mana spent to cast it.
//! Whenever you cast a kicked spell, you may remove two +1/+1 counters from Verazol. If you do,
//! copy that spell. You may choose new targets for the copy. (A copy of a permanent spell becomes a
//! token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerazolTheSplitCurrent
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::remove_n(CounterKind::PlusOne, 2)],
                ),
            ),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::Name)]),
        Wording::of(1).refers(&[(0, Reference::Name)]),
    ])
    .card();
