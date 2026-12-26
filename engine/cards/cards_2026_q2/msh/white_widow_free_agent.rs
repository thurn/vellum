// Generated from the card store by `just card header`: notes go below the end marker.
//! White Widow, Free Agent {3}{W}
//! Legendary Creature — Human Hero Villain, 2/3
//!
//! When White Widow enters, choose one —
//! • Put a +1/+1 counter on each of up to two target creatures.
//! • Return target artifact or enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread eb0ea82e1fa9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteWidowFreeAgent
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::ENCHANTMENT),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )],
            ),
        ])),
    ])
    .card();
