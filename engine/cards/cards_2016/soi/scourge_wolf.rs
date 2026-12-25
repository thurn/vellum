// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge Wolf {R}{R}
//! Creature — Wolf Horror, 2/2
//!
//! First strike
//! Delirium — This creature has double strike as long as there are four or more card types among
//! cards in your graveyard.
// End of the generated card header.
// Provisional (unread fcbe64f9835a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeWolf
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
