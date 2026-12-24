// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Heartstopper {B}
//! Creature — Insect, 1/2
//!
//! {B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread fd7182489949, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringHeartstopper
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
