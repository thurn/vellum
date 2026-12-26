// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumena's Speaker {G}
//! Creature — Merfolk Shaman, 1/1
//!
//! This creature gets +1/+1 as long as you control another Merfolk or an Island.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KumenasSpeaker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Any(&[
            Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    yours(),
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
