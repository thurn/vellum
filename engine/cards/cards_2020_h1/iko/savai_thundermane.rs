// Generated from the card store by `just card header`: notes go below the end marker.
//! Savai Thundermane {R}{W}
//! Creature — Elemental Cat, 3/2
//!
//! Whenever you cycle a card, you may pay {2}. When you do, this creature deals 2 damage to target
//! creature and you gain 2 life.
// End of the generated card header.
// Provisional (unread 48d9e2129031, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavaiThundermane
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop, Join::And]),
        Wording::of(1).joined(&[Join::Stop, Join::And]),
    ])
    .card();
