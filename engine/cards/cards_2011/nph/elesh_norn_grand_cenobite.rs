// Generated from the card store by `just card header`: notes go below the end marker.
//! Elesh Norn, Grand Cenobite {5}{W}{W}
//! Legendary Creature — Phyrexian Praetor, 4/7
//!
//! Vigilance
//! Other creatures you control get +2/+2.
//! Creatures your opponents control get -2/-2.
// End of the generated card header.
// Provisional (unread e7e569d30698, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EleshNornGrandCenobite
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();
