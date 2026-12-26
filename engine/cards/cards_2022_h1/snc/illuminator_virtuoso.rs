// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminator Virtuoso {1}{W}
//! Creature — Human Rogue, 1/1
//!
//! Double strike
//! Whenever this creature becomes the target of a spell you control, it connives. (Draw a card,
//! then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IlluminatorVirtuoso
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL.whose(Players::You))
            .effect(&connives(this())),
    ])
    .card();
