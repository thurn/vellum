// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Borderguard {1}{W}{W}
//! Creature — Kithkin Soldier, 1/1
//!
//! This creature enters with a +1/+1 counter on it for each other Kithkin you control.
//! When this creature dies, create a 1/1 white Kithkin Soldier creature token for each counter on
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KITHKIN: CardDef = Token::KithkinSoldierToken.card();
pub static CARD: CardDef = Printed::KinsbaileBorderguard
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kithkin),
                Filter::Whose(&Players::You),
            ])))),
        )),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens_arriving(
            you(),
            &KITHKIN,
            Amount::AllCounters(&Objects::This),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&KITHKIN]);
