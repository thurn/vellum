// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus-Eye Mystics {3}{W}
//! Creature — Human Monk, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, return target enchantment card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 75fbcef14f83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusEyeMystics
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
