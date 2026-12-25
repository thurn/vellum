// Generated from the card store by `just card header`: notes go below the end marker.
//! Master's Guidance {2}{G}
//! Enchantment
//!
//! Whenever you attack with two or more legendary creatures, put a +1/+1 counter on each of up to
//! two target attacking creatures.
//! At the beginning of your end step, if you control a creature with power 4 or greater, draw a
//! card.
// End of the generated card header.
// Provisional (unread 38e1361e6750, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MastersGuidance
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
            Declared::at_least(2),
        ))
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
