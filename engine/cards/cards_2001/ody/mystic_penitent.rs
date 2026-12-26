// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Penitent {W}
//! Creature — Human Nomad Mystic, 1/1
//!
//! Vigilance
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has flying.
// End of the generated card header.
// Provisional (unread 10913b94cd2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticPenitent
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
