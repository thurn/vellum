// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Intervention {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a card name.
//! Your opponents can't cast spells with the chosen name.
//! Prevent all damage that would be dealt to you and permanents you control by sources with the
//! chosen name.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Damage from a source with the chosen name, to you or a permanent you control.
const FROM_THE_CHOSEN_NAME: DamageMatch = DamageMatch {
    source: Filter::Chosen(ChosenKind::CardName),
    to: Some(Recipients::Both(
        Players::You,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::You),
        },
    )),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::GideonsIntervention
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
        Ability::replacing(&Replacement::prevents_damage_matching(
            &FROM_THE_CHOSEN_NAME,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
