// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Sacrament {B}{B}{B}
//! Sorcery
//!
//! Kicker {7} (You may pay an additional {7} as you cast this spell.)
//! Search target player's library for up to three cards, exile them, then that player shuffles. If
//! this spell was kicked, instead search that player's library for up to fifteen cards, exile them,
//! then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// Every card. A search for "up to" a number of cards may find fewer, which a search for
/// [`Filter::Any`] may not.
const ANY_CARD: Filter = Filter::All(&[]);

static UP_TO_THREE: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Library],
    filter: ANY_CARD,
    count: Amount::Fixed(3),
    found: Found::Exile,
    either: false,
};

static UP_TO_FIFTEEN: Effect = Effect::SearchZones {
    searcher: Players::You,
    owner: &target_player(),
    zones: &[Zone::Library],
    filter: ANY_CARD,
    count: Amount::Fixed(15),
    found: Found::Exile,
    either: false,
};

pub static CARD: CardDef = Printed::SadisticSacrament
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &UP_TO_FIFTEEN,
            &UP_TO_THREE,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{7}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
