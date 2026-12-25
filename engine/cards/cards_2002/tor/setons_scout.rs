// Generated from the card store by `just card header`: notes go below the end marker.
//! Seton's Scout {1}{G}
//! Creature — Centaur Druid Scout Archer, 2/1
//!
//! Reach (This creature can block creatures with flying.)
//! Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 2e2d0f686b39, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetonsScout
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
