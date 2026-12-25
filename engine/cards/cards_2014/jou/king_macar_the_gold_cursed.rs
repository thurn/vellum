// Generated from the card store by `just card header`: notes go below the end marker.
//! King Macar, the Gold-Cursed {2}{B}{B}
//! Legendary Creature — Human Noble, 2/3
//!
//! Inspired — Whenever King Macar becomes untapped, you may exile target creature. If you do,
//! create a Gold token. (It's an artifact with "Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 7d7d1b2c907f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GOLD;

pub static CARD: CardDef = Printed::KingMacarTheGoldCursed
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &sequence(&[
                exile(target()),
                if_then(Condition::Did, &create_tokens(you(), &GOLD, 1)),
            ]),
        ))])
    .card()
    .creating(&[&GOLD]);
