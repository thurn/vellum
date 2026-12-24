// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Cover-Up {3}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may collect evidence 6.
//! Destroy all creatures. If evidence was collected, exile a card from an opponent's graveyard.
//! Then search its owner's graveyard, hand, and library for any number of cards with that name and
//! exile them. That player shuffles, then draws a card for each card exiled from their hand this
//! way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Search its owner's graveyard, hand, and library for any number of cards with that name and
/// exile them. That player shuffles, then draws a card for each card exiled from their hand
/// this way."
static IF_EVIDENCE: Effect = sequence(&[
    choose(
        you(),
        graveyard_of(&Players::EachOpponent),
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile(those()),
    search_zones(
        you(),
        &Players::OwnerOf(those()),
        &[Zone::Graveyard, Zone::Hand, Zone::Library],
        Filter::SameNameAs(&those()),
        Found::ExileCounting { from: Zone::Hand },
    ),
    Effect::Draw {
        player: Players::OwnerOf(those()),
        count: Amount::ThatMany,
    },
]);

pub static CARD: CardDef = Printed::DeadlyCoverUp
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        Effect::If {
            condition: Condition::Paid(CastingKind::Evidence),
            then: &IF_EVIDENCE,
            otherwise: None,
        },
    ]))])
    .casting(&[CastingOption::Evidence(6)])
    .card();
