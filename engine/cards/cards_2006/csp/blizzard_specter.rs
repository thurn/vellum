// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard Specter {2}{U}{B}
//! Snow Creature — Specter, 2/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, choose one —
//! • That player returns a permanent they control to its owner's hand.
//! • That player discards a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlizzardSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).choosing(&Modal::choose_one(
            &[
                Mode::new(
                    &sequence(&[
                        choose(
                            that_player(),
                            cards_in(Zone::Battlefield, &Players::ThatPlayer, Filter::Any),
                            Prompt::new(Purpose::ReturnToHandCost)
                                .most(1)
                                .places(Place::Hand, Place::None),
                        ),
                        return_to_hand(those()),
                    ]),
                    &[],
                ),
                Mode::new(&discard(that_player(), 1), &[]),
            ],
        )),
    ])
    .card();
