// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Earth {1}{R}
//! Sorcery
//!
//! Boiling Earth deals 1 damage to each creature your opponents control.
//! Awaken 4—{6}{R} (If you cast this spell for {6}{R}, also put four +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingEarth
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        )
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                amount: Amount::Fixed(1),
            },
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(target(), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{6}{R}"),
        counters: 4,
    }])
    .card();
