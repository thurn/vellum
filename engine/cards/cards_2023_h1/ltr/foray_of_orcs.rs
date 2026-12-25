// Generated from the card store by `just card header`: notes go below the end marker.
//! Foray of Orcs {3}{R}
//! Sorcery
//!
//! Amass Orcs 2. When you do, Foray of Orcs deals X damage to target creature an opponent controls,
//! where X is the amassed Army's power. (To amass Orcs 2, put two +1/+1 counters on an Army you
//! control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature
//! token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForayOfOrcs
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            amass(crate::tokens::ORCS, 2),
            reflexive_carrying_objects(if_you_do(), 1, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::Carried),
            }),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
