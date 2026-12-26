// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Enforcer {2}{G}{W}
//! Creature — Human Nomad Mystic, 3/3
//!
//! Protection from black
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3
//! and has flying.
// End of the generated card header.
// Provisional (unread cb90955b6d28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticEnforcer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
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
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
