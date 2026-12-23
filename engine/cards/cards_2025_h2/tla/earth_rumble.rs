// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Rumble {3}{G}
//! Sorcery
//!
//! Earthbend 2. When you do, up to one target creature you control fights target creature an
//! opponent controls. (To earthbend 2, target land you control becomes a 0/0 creature with haste
//! that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the
//! battlefield tapped. Creatures that fight each deal damage equal to their power to the other.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthRumble
    .abilities(&[
        Ability::spell()
            .target(&earthbend_target())
            .effect(&sequence(&[
                earthbend(target(), Amount::Fixed(2)),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
