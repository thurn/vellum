// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of the Grey Host {3}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You and target opponent each create a Food token.
//! II — Each opponent loses 3 life. Create a Treasure token.
//! III — Create three tapped 1/1 white Spirit creature tokens with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oath of the Grey Host
use crate::tokens::{FOOD, TREASURE};
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::OathOfTheGreyHost
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                create_tokens(you(), &FOOD, 1),
                create_tokens(target_player(), &FOOD, 1),
            ])),
        Ability::chapter(2).effect(&sequence(&[
            lose_life(each_opponent(), 3),
            create_tokens(you(), &TREASURE, 1),
        ])),
        Ability::chapter(3).effect(&create_tapped_tokens(you(), &SPIRIT, 3)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[&FOOD, &TREASURE, &SPIRIT]);
