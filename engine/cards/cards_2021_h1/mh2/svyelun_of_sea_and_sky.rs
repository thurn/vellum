// Generated from the card store by `just card header`: notes go below the end marker.
//! Svyelun of Sea and Sky {1}{U}{U}
//! Legendary Creature — Merfolk God, 3/4
//!
//! Svyelun has indestructible as long as you control at least two other Merfolk.
//! Whenever Svyelun attacks, draw a card.
//! Other Merfolk you control have ward {1}. (Whenever another Merfolk you control becomes the
//! target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SvyelunOfSeaAndSky
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        whenever_attacks(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Merfolk),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
