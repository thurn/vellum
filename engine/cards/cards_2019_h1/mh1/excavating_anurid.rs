// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavating Anurid {4}{G}
//! Creature — Frog Beast, 4/4
//!
//! When this creature enters, you may sacrifice a land. If you do, draw a card.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has vigilance.
// End of the generated card header.
// Provisional (unread 7e7034211a0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcavatingAnurid
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
