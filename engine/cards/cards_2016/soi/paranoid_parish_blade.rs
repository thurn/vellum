// Generated from the card store by `just card header`: notes go below the end marker.
//! Paranoid Parish-Blade {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Delirium — This creature gets +1/+0 and has first strike as long as there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 3d7f96830b4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParanoidParishBlade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
