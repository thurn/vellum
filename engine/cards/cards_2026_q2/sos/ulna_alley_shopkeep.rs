// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulna Alley Shopkeep {2}{B}
//! Creature — Goblin Warlock, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Infusion — This creature gets +2/+0 as long as you gained life this turn.
// End of the generated card header.
// Provisional (unread 8de0df2686e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlnaAlleyShopkeep
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Infusion")])
    .card();
