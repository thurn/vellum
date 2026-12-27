// Generated from the card store by `just card header`: notes go below the end marker.
//! Nevermore {1}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a nonland card name.
//! Spells with the chosen name can't be cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nevermore
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
    ])
    .card();
