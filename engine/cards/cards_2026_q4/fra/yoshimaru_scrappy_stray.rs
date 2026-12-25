// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoshimaru, Scrappy Stray {1}{G}
//! Legendary Creature — Dog, 1/1
//!
//! When Yoshimaru enters, another target creature you control fights up to one target creature an
//! opponent controls. (Each deals damage equal to its power to the other.)
//! {6}: Put a +1/+1 counter on target nonlegendary creature.
// End of the generated card header.
// Provisional (unread aed77f8ff210, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YoshimaruScrappyStray
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
        Ability::activated(Cost::mana(mana("{6}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
