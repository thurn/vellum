// Generated from the card store by `just card header`: notes go below the end marker.
//! Ana Battlemage {2}{G}
//! Creature — Human Wizard, 2/2
//!
//! Kicker {2}{U} and/or {1}{B} (You may pay an additional {2}{U} and/or {1}{B} as you cast this
//! spell.)
//! When this creature enters, if it was kicked with its {2}{U} kicker, target player discards three
//! cards.
//! When this creature enters, if it was kicked with its {1}{B} kicker, tap target untapped creature
//! and that creature deals damage equal to its power to its controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnaBattlemage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 3)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::SecondKicker))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                untapped(),
            ])))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Players(controller_of(target())),
                    amount: Amount::Power(target()),
                }),
            ])),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{2}{U}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{1}{B}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
