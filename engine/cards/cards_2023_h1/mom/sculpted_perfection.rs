// Generated from the card store by `just card header`: notes go below the end marker.
//! Sculpted Perfection {2}{W}{B}
//! Enchantment
//!
//! When this enchantment enters, incubate 2. (Create an Incubator token with two +1/+1 counters on
//! it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Phyrexians you control get +1/+1.
// End of the generated card header.
// Provisional (unread 1f1dff6ca8bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SculptedPerfection
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Phyrexian),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
