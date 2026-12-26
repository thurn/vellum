// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclaim the Wastes {G}
//! Sorcery
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle. If
//! this spell was kicked, search your library for two basic land cards instead of one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn find_basic_lands(count: u8) -> Effect {
    Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(count),
        found: Found::RevealToHand,
    }
}

pub static CARD: CardDef = Printed::ReclaimTheWastes
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &find_basic_lands(2),
        &find_basic_lands(1),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
