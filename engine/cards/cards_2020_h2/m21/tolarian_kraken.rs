// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Kraken {4}{U}{U}
//! Creature — Kraken, 4/6
//!
//! Whenever you draw a card, you may pay {1}. When you do, you may tap or untap target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianKraken
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
    ])
    .card();
