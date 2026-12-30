// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of the Guildpact {5}
//! Artifact
//!
//! As this artifact enters, choose two colors.
//! Each spell you cast costs {1} less to cast for each of the chosen colors it is.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfTheGuildpact
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoColors)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerChosenColor,
        )),
    ])
    .card();
