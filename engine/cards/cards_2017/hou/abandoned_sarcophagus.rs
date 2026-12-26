// Generated from the card store by `just card header`: notes go below the end marker.
//! Abandoned Sarcophagus {3}
//! Artifact
//!
//! You may cast spells that have a cycling ability from your graveyard.
//! If a card that has a cycling ability would be put into your graveyard from anywhere and it
//! wasn't cycled, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card that has a cycling ability would be put into your graveyard": a token is not a card, so
/// it still goes there.
static YOUR_CARDS_WITH_CYCLING: Filter = Filter::All(&[
    Filter::Owned(&Players::You),
    Filter::Not(&Filter::Token),
    Filter::HasCycling,
]);

pub static CARD: CardDef = Printed::AbandonedSarcophagus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::HasCycling,
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::put_into_not_cycled(
            &YOUR_CARDS_WITH_CYCLING,
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();
