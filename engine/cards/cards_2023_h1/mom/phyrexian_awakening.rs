// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Awakening {2}{W}
//! Enchantment
//!
//! When this enchantment enters, incubate 4. (Create an Incubator token with four +1/+1 counters on
//! it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Phyrexians you control have vigilance.
// End of the generated card header.
// Provisional (unread 19a6cb6f1c70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianAwakening
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(4)))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
