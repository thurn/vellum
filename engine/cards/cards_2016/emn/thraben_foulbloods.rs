// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Foulbloods {2}{B}
//! Creature — Zombie Dog, 3/2
//!
//! Delirium — This creature gets +1/+1 and has menace as long as there are four or more card types
//! among cards in your graveyard. (A creature with menace can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 77859b4bbc7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrabenFoulbloods
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::MENACE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
