// Generated from the card store by `just card header`: notes go below the end marker.
//! Maga, Traitor to Mortals {X}{B}{B}{B}
//! Legendary Creature — Human Wizard, 0/0
//!
//! Maga enters with X +1/+1 counters on it.
//! When Maga enters, target player loses life equal to the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 5baf0a678af3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagaTraitorToMortals
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Counters(Objects::This, CounterKind::PlusOne),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
