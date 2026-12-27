// Generated from the card store by `just card header`: notes go below the end marker.
//! Council of the Absolute {2}{W}{U}
//! Creature — Human Advisor, 2/4
//!
//! As this creature enters, choose a noncreature, nonland card name.
//! Your opponents can't cast spells with the chosen name.
//! Spells with the chosen name you cast cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilOfTheAbsolute
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&Filter::All(&[
            noncreature(),
            nonland(),
        ]))),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CardName),
            SpellCost::Less(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
