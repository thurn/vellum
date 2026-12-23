// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: G.F. Ifrit {2}{R}
//! Enchantment Creature — Saga Demon, 3/2
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II — You may discard a card. If you do, draw a card.
//! III, IV — Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonGFIfrit
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::chapters::<3, 4>().effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(1),
        )),
    ])
    .card();
