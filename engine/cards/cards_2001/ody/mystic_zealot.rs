// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Zealot {3}{W}
//! Creature — Human Nomad Mystic, 2/4
//!
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has flying.
// End of the generated card header.
// Provisional (unread 26f81dacc8ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticZealot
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
