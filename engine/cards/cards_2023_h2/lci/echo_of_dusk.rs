// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo of Dusk {1}{B}
//! Creature — Vampire Spirit, 2/2
//!
//! Descend 4 — As long as there are four or more permanent cards in your graveyard, this creature
//! gets +1/+1 and has lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoOfDusk
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
