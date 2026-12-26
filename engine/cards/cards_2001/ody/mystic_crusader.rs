// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Crusader {1}{W}{W}
//! Creature — Human Nomad Mystic, 2/1
//!
//! Protection from black and from red
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has flying.
// End of the generated card header.
// Provisional (unread f0b324b414c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticCrusader
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK.union(Colors::RED),
            ))],
        }),
        Ability::static_ability(&LayerSpec {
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
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
