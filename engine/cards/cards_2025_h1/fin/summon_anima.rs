// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Anima {4}{B}{B}
//! Enchantment Creature — Saga Horror, 4/4
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Pain — You draw a card and you lose 1 life.
//! IV — Oblivion — Each opponent sacrifices a creature of their choice and loses 3 life.
//! Menace
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonAnima
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::chapter(4).effect(&sequence(&[
            sacrifice_chosen(each_opponent(), creature(), 1),
            lose_life(each_opponent(), 3),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Pain"), FlavorWord::new(1, "Oblivion")])
    .card();
