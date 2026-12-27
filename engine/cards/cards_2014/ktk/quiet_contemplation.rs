// Generated from the card store by `just card header`: notes go below the end marker.
//! Quiet Contemplation {2}{U}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, you may pay {1}. If you do, tap target creature an
//! opponent controls and it doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuietContemplation
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(
                    Condition::Did,
                    &sequence(&[Effect::Tap(target()), skip_next_untap(target())]),
                ),
            ])),
    ])
    .card();
