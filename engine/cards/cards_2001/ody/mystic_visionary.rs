// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Visionary {1}{W}
//! Creature — Human Nomad Mystic, 2/1
//!
//! Threshold — This creature has flying as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 84eb86ec8284, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticVisionary
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
