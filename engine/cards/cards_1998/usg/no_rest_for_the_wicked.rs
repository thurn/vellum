// Generated from the card store by `just card header`: notes go below the end marker.
//! No Rest for the Wicked {1}{B}
//! Enchantment
//!
//! Sacrifice this enchantment: Return to your hand all creature cards in your graveyard that were
//! put there from the battlefield this turn.
// End of the generated card header.
// Provisional (unread 1024e523953f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoRestForTheWicked
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&return_to_hand(
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            ),
        )),
    ])
    .card();
