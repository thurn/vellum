// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Judgment {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! If an instant or sorcery spell of the chosen color would deal damage to you, it deals that
//! damage to its controller instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery spell of the chosen color would deal damage to you."
static TO_YOU: DamageMatch = DamageMatch {
    source: Filter::All(&[
        instant_or_sorcery(),
        Filter::InZone(Zone::Stack),
        Filter::Chosen(ChosenKind::Color),
    ]),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::HarshJudgment
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::replacing(&Replacement::redirects_damage_to_source_controller(&TO_YOU)),
    ])
    .card();
