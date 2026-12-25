// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusty Retriever {3}{W}
//! Creature — Dog, 2/3
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Return target artifact or enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 58ded1c6b51f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustyRetriever
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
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
