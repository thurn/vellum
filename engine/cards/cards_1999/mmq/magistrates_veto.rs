// Generated from the card store by `just card header`: notes go below the end marker.
//! Magistrate's Veto {2}{R}
//! Enchantment
//!
//! White creatures and blue creatures can't block.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagistratesVeto
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[
                Filter::Colors(Colors::WHITE),
                Filter::Colors(Colors::BLUE),
            ]),
        ]))),
        when: When::Never,
    })])
    .card();
