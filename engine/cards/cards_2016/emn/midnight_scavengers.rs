// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Scavengers {4}{B}
//! Creature — Human Rogue, 3/3
//!
//! When this creature enters, you may return target creature card with mana value 3 or less from
//! your graveyard to your hand.
//! (Melds with Graf Rats.)
// End of the generated card header.
// Provisional (unread 6b83117117d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MidnightScavengers,
    PrintedShape::MidnightScavengers,
    &[
        Printed::MidnightScavengers.abilities(&[Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target())))]),
    ],
);
