// Generated from the card store by `just card header`: notes go below the end marker.
//! Zodiac Dragon {7}{R}{R}
//! Creature — Dragon, 8/8
//!
//! When this creature is put into your graveyard from the battlefield, you may return it to your
//! hand.
// End of the generated card header.
// Provisional (unread 0e595004c3fe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZodiacDragon
    .abilities(&[Ability::triggered(
        &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
    )
    .effect(&may(you(), &return_to_hand(that_card())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
