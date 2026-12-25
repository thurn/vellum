// Generated from the card store by `just card header`: notes go below the end marker.
//! Didact Echo {4}{U}
//! Creature — Spirit Cleric, 3/2
//!
//! When this creature enters, draw a card.
//! Descend 4 — This creature has flying as long as there are four or more permanent cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread f5ab4fe5e831, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DidactEcho
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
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
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Descend 4")])
    .card();
