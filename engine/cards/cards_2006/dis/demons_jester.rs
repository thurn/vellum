// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Jester {3}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! Hellbent — This creature gets +2/+1 as long as you have no cards in hand.
// End of the generated card header.
// Provisional (unread 806d7875da07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsJester
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(2, 1)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
