// Generated from the card store by `just card header`: notes go below the end marker.
//! Rem Karolus, Stalwart Slayer {1}{R}{W}
//! Legendary Creature — Human Knight, 2/3
//!
//! Flying, haste
//! If a spell would deal damage to you or another permanent you control, prevent that damage.
//! If a spell would deal damage to an opponent or a permanent an opponent controls, it deals that
//! much damage plus 1 instead.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{DamageMatch, Replaced, Rewrite};
const A_SPELL: Filter = Filter::InZone(Zone::Stack);
static TO_YOURS: DamageMatch = DamageMatch {
    source: A_SPELL,
    to: Some(Recipients::Both(
        Players::You,
        Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::You),
        }),
    )),
    combat: None,
};
static TO_THEIRS: DamageMatch = DamageMatch {
    source: A_SPELL,
    to: Some(Recipients::Both(
        Players::EachOpponent,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::EachOpponent),
        },
    )),
    combat: None,
};
pub static CARD: CardDef = Printed::RemKarolusStalwartSlayer
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&TO_YOURS),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&damage_plus(&TO_THEIRS, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
