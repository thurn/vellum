// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimraiser Paladin {4}{B}
//! Creature — Phyrexian Knight, 4/4
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
//! When this creature enters, return target creature card with mana value 3 or less from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimraiserPaladin
    .abilities(&[
        Ability::toxic(2),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
