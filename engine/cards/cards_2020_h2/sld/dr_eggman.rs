// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Eggman {2}{U}{B}{R}
//! Legendary Creature — Human Scientist, 3/6
//!
//! Flying
//! At the beginning of your end step, draw a card. Then each opponent faces a villainous choice —
//! That player discards a card, or you may put a Construct, Robot, or Vehicle card from your hand
//! onto the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Construct, Robot, or Vehicle card."
static MACHINE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Construct),
    Filter::Subtype(Subtype::Robot),
    Filter::Subtype(Subtype::Vehicle),
]);

pub static CARD: CardDef = Printed::DrEggman
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            for_each_player(
                each_opponent(),
                &villainous_choice(
                    that_player(),
                    &[
                        discard(that_player(), 1),
                        sequence(&[
                            may_choose_hidden(
                                you(),
                                cards_in(Zone::Hand, &Players::You, MACHINE),
                                Prompt::new(Purpose::Look)
                                    .most(1)
                                    .places(Place::Battlefield, Place::None),
                            ),
                            put_onto_battlefield(&PutOnto {
                                objects: those(),
                                under: None,
                                tapped: false,
                                linked: false,
                                attacking: None,
                                counters: &[],
                                changed: &[],
                                attacking_if: None,
                                counters_if: None,
                            }),
                        ]),
                    ],
                ),
            ),
        ])),
    ])
    .card();
