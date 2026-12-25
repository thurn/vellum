// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkcaster {2}{R}{G}
//! Creature — Kavu, 5/3
//!
//! When this creature enters, return a red or green creature you control to its owner's hand.
//! When this creature enters, it deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 866f66f4df35, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sparkcaster
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::GREEN),
                        ]),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
