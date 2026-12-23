// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Drill Assailant {2}{U/B}{U/B}
//! Creature — Rat Warlock, 2/5
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets
//! +3/+0.
//! {2}{U/B}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::MindDrillAssailant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(THRESHOLD),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::activated(Cost::mana(mana("{2}{U/B}"))).effect(&surveil(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
