// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika's Mender {3}{B}{G}
//! Creature — Gorgon, 4/3
//!
//! When this creature enters, you may return target creature or enchantment card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 9ee0dce89a81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharikasMender
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
