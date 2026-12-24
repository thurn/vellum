// Generated from the card store by `just card header`: notes go below the end marker.
//! Urabrask the Hidden {3}{R}{R}
//! Legendary Creature — Phyrexian Praetor, 4/4
//!
//! Creatures you control have haste.
//! Creatures your opponents control enter tapped.
// End of the generated card header.
// Provisional (unread e08f355376fd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrabraskTheHidden
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();
