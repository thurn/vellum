// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Incubator {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creature spells of the chosen type cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasIncubator
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ]),
            SpellCost::Less(2),
        )),
    ])
    .card();
