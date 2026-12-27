// Generated from the card store by `just card header`: notes go below the end marker.
//! Earwig Squad {3}{B}{B}
//! Creature — Goblin Rogue, 5/3
//!
//! Prowl {2}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Goblin or Rogue.)
//! When this creature enters, if its prowl cost was paid, search target opponent's library for
//! three cards and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CostKeyword;

pub static CARD: CardDef = Printed::EarwigSquad
    .abilities(&[when_enters(&Effect::SearchZones {
        searcher: Players::You,
        owner: &target_player(),
        zones: &[Zone::Library],
        filter: Filter::Any,
        count: Amount::Fixed(3),
        found: Found::Exile,
        either: false,
    })
    .target(&TargetSpec::opponent())
    .only_if(&Condition::Paid(CastingKind::Prowl))])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{2}{B}"))])
    .card();
