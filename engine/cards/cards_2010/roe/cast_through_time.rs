// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Through Time {4}{U}{U}{U}
//! Enchantment
//!
//! Instant and sorcery spells you control have rebound. (Exile the spell as it resolves if you cast
//! it from your hand. At the beginning of your next upkeep, you may cast that card from exile
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastThroughTime
    .abilities(&[Ability::rule_change(&RuleChange::spells_have_rebound(
        instant_or_sorcery(),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A Shock given rebound is cast again from exile and then goes to the graveyard",
    )
    .interaction(&[Card::Shock])
    .hand(P0, &[Card::Shock])
    .battlefield(P0, &[Card::CastThroughTime, Card::Mountain])
    .library(P0, &[Card::Island; 6])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        ME.casts(Card::Shock),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
        ME.has(Zone::Exile, Card::Shock, 1),
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, Card::Shock),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(16),
        ME.has(Zone::Graveyard, Card::Shock, 1),
        ME.has(Zone::Exile, Card::Shock, 0),
    ])];
}
