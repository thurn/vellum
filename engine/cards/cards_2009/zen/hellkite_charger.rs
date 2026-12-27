// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Charger {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying, haste
//! Whenever this creature attacks, you may pay {5}{R}{R}. If you do, untap all attacking creatures
//! and after this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteCharger
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may_pay(you(), mana("{5}{R}{R}")),
        if_then(
            if_you_do(),
            &sequence(&[
                Effect::Untap(permanents(Filter::All(&[
                    creature(),
                    Filter::Attacking,
                ]))),
                Effect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                },
            ]),
        ),
    ]))])
    .card();
