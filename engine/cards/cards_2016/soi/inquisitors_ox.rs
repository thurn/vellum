// Generated from the card store by `just card header`: notes go below the end marker.
//! Inquisitor's Ox {3}{W}
//! Creature — Ox, 2/5
//!
//! Delirium — This creature gets +1/+0 and has vigilance as long as there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread b1395c254748, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InquisitorsOx
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
