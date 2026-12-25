// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangled Skyline {4}{G}
//! Enchantment
//!
//! When this enchantment enters, you gain 5 life and incubate 5. (Create an Incubator token with
//! five +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
//! Phyrexians you control have reach.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangledSkyline
    .abilities(&[
        when_enters(&sequence(&[
            gain_life(you(), 5),
            Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(5))),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
