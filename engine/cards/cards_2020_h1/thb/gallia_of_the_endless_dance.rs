// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallia of the Endless Dance {R}{G}
//! Legendary Creature — Satyr, 2/2
//!
//! Haste
//! Other Satyrs you control get +1/+1 and have haste.
//! Whenever you attack with three or more creatures, you may discard a card at random. If you do,
//! draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalliaOfTheEndlessDance
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Satyr),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(3),
        ))
        .effect(&sequence(&[
            may(you(), &discard_at_random(you(), Amount::Fixed(1))),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
    ])
    .card();
