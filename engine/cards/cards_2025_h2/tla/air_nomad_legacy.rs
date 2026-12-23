// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Nomad Legacy {W}{U}
//! Enchantment
//!
//! When this enchantment enters, create a Clue token.
//! Creatures you control with flying get +1/+1.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::AirNomadLegacy
    .abilities(&[
        when_enters(&create_tokens(you(), &CLUE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Keywords(Keywords::FLYING),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&CLUE]);
