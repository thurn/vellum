// Generated from the card store by `just card header`: notes go below the end marker.
//! Auramancer {2}{W}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may return target enchantment card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft c49ed9416fbc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Auramancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
