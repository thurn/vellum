// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowstorm Vizier {U}{B}
//! Creature — Human Cleric, 1/3
//!
//! Flying
//! Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 1bfd43118520, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowstormVizier
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
