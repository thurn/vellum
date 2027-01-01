// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Flare {3}{W}
//! Instant
//!
//! Tap target untapped creature you control. If you do, it deals damage equal to its power to
//! target attacking or blocking creature an opponent controls.
//! Flashback—{1}{W}, Pay 3 life. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritFlare
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Tapped),
            ])),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ])),
        ])
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Did,
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}"),
        parts: &[CostPart::Life(3)],
    }])
    .card();
