// Generated from the card store by `just card header`: notes go below the end marker.
//! Wylie Duke, Atiin Hero {1}{G}{W}
//! Legendary Creature — Human Ranger, 4/2
//!
//! Vigilance
//! Whenever Wylie Duke becomes tapped, you gain 1 life and draw a card.
// End of the generated card header.
// Provisional (unread d10c3664a4dc, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WylieDukeAtiinHero
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
