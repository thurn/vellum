// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Augmenter {2}{G}
//! Creature — Troll Wizard, 2/2
//!
//! Flash
//! Commander creatures you control get +2/+2.
//! Commanders you control have hexproof.
// End of the generated card header.
// Provisional (unread 9434aa448539, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianAugmenter
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
